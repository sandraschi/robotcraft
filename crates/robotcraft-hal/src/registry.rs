//! Data-driven peer registry.
//!
//! The bundled `peers.toml` lists every robotics fleet server RobotCraft knows. A user file can
//! replace, add or hide entries, and `ROBOTCRAFT_<ID>_URL` overrides one base URL (`off` or
//! empty disables it). Probing reads health (and an optional status body) and turns it into
//! one [`PeerState`] through the entry's JSON-pointer rules. Nothing is `Live` unless the
//! entry's `live_when` rule passes against what the server actually returned.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub const BUNDLED_PEERS_TOML: &str = include_str!("../peers.toml");
pub const PEERS_FILE_ENV: &str = "ROBOTCRAFT_PEERS_FILE";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PeerKind {
    Robot,
    Simulator,
    Policy,
    Tool,
    Sensor,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Condition {
    pub path: String,
    /// Compare with this value. Without it the condition is "present and truthy".
    #[serde(default)]
    pub equals: Option<Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    #[serde(default)]
    pub all: Vec<Condition>,
    #[serde(default)]
    pub any: Vec<Condition>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PeerSpec {
    pub id: String,
    pub server: String,
    pub kind: PeerKind,
    pub base_url: String,
    pub health_path: String,
    #[serde(default)]
    pub status_path: Option<String>,
    #[serde(default)]
    pub robots: Vec<String>,
    #[serde(default)]
    pub capabilities: Vec<String>,
    /// present | absent | none | unknown
    #[serde(default = "unknown")]
    pub hardware: String,
    #[serde(default)]
    pub estop_path: Option<String>,
    /// JSON body for the stop call. Without it the stop is an empty POST.
    #[serde(default)]
    pub estop_body: Option<Value>,
    /// What the stop does to this robot, in words an operator can act on.
    #[serde(default)]
    pub estop_effect: Option<String>,
    /// Name of the typed adapter in RobotCraft that may post to this peer, if any.
    #[serde(default)]
    pub adapter: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub read_paths: BTreeMap<String, String>,
    #[serde(default)]
    pub live_when: Option<Rule>,
    #[serde(default)]
    pub simulated_when: Option<Rule>,
    #[serde(default)]
    pub degraded_when: Option<Rule>,
    #[serde(default = "enabled_default")]
    pub enabled: bool,
}

fn unknown() -> String {
    "unknown".to_string()
}

fn enabled_default() -> bool {
    true
}

#[derive(Debug, Clone, Default, Deserialize)]
struct RegistryFile {
    #[serde(default)]
    peer: Vec<PeerSpec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PeerState {
    /// `ROBOTCRAFT_<ID>_URL=off`.
    Disabled,
    /// No answer.
    Offline,
    /// The server answers; nothing says a robot, engine or link is attached.
    Up,
    /// The server answers but its backend is missing (engine not installed, ROS absent).
    Degraded,
    /// The server answers with mock, dry-run or simulated data.
    Simulated,
    /// The entry's live rule passed: hardware link up, or simulator engine ready.
    Live,
}

impl PeerState {
    pub fn as_str(self) -> &'static str {
        match self {
            PeerState::Disabled => "disabled",
            PeerState::Offline => "offline",
            PeerState::Up => "up",
            PeerState::Degraded => "degraded",
            PeerState::Simulated => "simulated",
            PeerState::Live => "live",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Registry {
    peers: Vec<PeerSpec>,
}

impl Registry {
    pub fn parse(text: &str) -> Result<Self, String> {
        let file: RegistryFile =
            toml::from_str(text).map_err(|err| format!("peers toml: {err}"))?;
        let mut seen = std::collections::BTreeSet::new();
        for peer in &file.peer {
            if !seen.insert(peer.id.clone()) {
                return Err(format!("duplicate peer id {}", peer.id));
            }
        }
        Ok(Self { peers: file.peer })
    }

    /// The registry compiled into the binary.
    pub fn bundled() -> Self {
        Self::parse(BUNDLED_PEERS_TOML).unwrap_or(Self { peers: Vec::new() })
    }

    /// An override entry with a known id replaces it; a new id is appended.
    pub fn merge(&mut self, overrides: Registry) {
        for peer in overrides.peers {
            match self.peers.iter_mut().find(|p| p.id == peer.id) {
                Some(slot) => *slot = peer,
                None => self.peers.push(peer),
            }
        }
    }

    /// Bundled entries, then the user file if it exists and parses. A broken user file is
    /// reported, never silently half-applied.
    pub fn load() -> (Self, Option<String>) {
        let mut registry = Self::bundled();
        let Some(path) = user_peers_path() else {
            return (registry, None);
        };
        match load_override(&path) {
            Ok(Some(overrides)) => {
                registry.merge(overrides);
                (registry, None)
            }
            Ok(None) => (registry, None),
            Err(err) => (registry, Some(err)),
        }
    }

    pub fn peers(&self) -> impl Iterator<Item = &PeerSpec> {
        self.peers.iter().filter(|p| p.enabled)
    }

    pub fn get(&self, id: &str) -> Option<&PeerSpec> {
        let id = id.trim().to_ascii_lowercase().replace('-', "_");
        self.peers()
            .find(|p| p.id == id || p.server == id.replace('_', "-"))
    }

    /// The peer that owns a robot id or alias.
    pub fn for_robot(&self, robot_id: &str) -> Option<&PeerSpec> {
        let id = robot_id.trim().to_ascii_lowercase();
        self.peers().find(|p| p.robots.contains(&id))
    }

    pub fn len(&self) -> usize {
        self.peers().count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

fn load_override(path: &Path) -> Result<Option<Registry>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Registry::parse(&text)
            .map(Some)
            .map_err(|err| format!("{}: {err}", path.display())),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("read {}: {err}", path.display())),
    }
}

/// `ROBOTCRAFT_PEERS_FILE`, else `peers.toml` in the platform config dir.
pub fn user_peers_path() -> Option<PathBuf> {
    if let Ok(value) = std::env::var(PEERS_FILE_ENV) {
        if !value.trim().is_empty() {
            return Some(PathBuf::from(value.trim()));
        }
    }
    directories::ProjectDirs::from("", "", "robotcraft")
        .map(|dirs| dirs.config_dir().join("peers.toml"))
}

pub fn env_var_for(id: &str) -> String {
    format!(
        "ROBOTCRAFT_{}_URL",
        id.to_ascii_uppercase().replace('-', "_")
    )
}

/// Base URL after the env override. `None` means disabled.
pub fn effective_base(spec: &PeerSpec, env_value: Option<&str>) -> Option<String> {
    crate::peers::normalize_base(env_value, spec.base_url.trim_end_matches('/'))
}

pub fn base_for(spec: &PeerSpec) -> Option<String> {
    effective_base(spec, std::env::var(env_var_for(&spec.id)).ok().as_deref())
}

fn condition_holds(doc: &Value, cond: &Condition) -> bool {
    let Some(found) = doc.pointer(&cond.path) else {
        return false;
    };
    match &cond.equals {
        Some(expected) => found == expected,
        None => match found {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::String(s) => !s.is_empty(),
            Value::Array(a) => !a.is_empty(),
            Value::Object(o) => !o.is_empty(),
            Value::Number(_) => true,
        },
    }
}

/// `all` must all hold (when present) and at least one of `any` must hold (when present).
/// An empty rule never matches.
pub fn rule_matches(doc: &Value, rule: &Rule) -> bool {
    if rule.all.is_empty() && rule.any.is_empty() {
        return false;
    }
    let all_ok = rule.all.iter().all(|c| condition_holds(doc, c));
    let any_ok = rule.any.is_empty() || rule.any.iter().any(|c| condition_holds(doc, c));
    all_ok && any_ok
}

/// State of a peer that answered, from its health and status bodies.
pub fn classify(spec: &PeerSpec, health: &Value, status: Option<&Value>) -> PeerState {
    let doc = json!({ "health": health, "status": status.cloned().unwrap_or(Value::Null) });
    let check = |rule: &Option<Rule>| rule.as_ref().is_some_and(|r| rule_matches(&doc, r));
    if check(&spec.degraded_when) {
        PeerState::Degraded
    } else if check(&spec.simulated_when) {
        PeerState::Simulated
    } else if check(&spec.live_when) {
        PeerState::Live
    } else {
        PeerState::Up
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PeerStatus {
    pub id: String,
    pub server: String,
    pub kind: PeerKind,
    pub state: PeerState,
    pub base_url: Option<String>,
    pub hardware: String,
    pub capabilities: Vec<String>,
    pub robots: Vec<String>,
    pub reads: Vec<String>,
    pub can_estop: bool,
    pub adapter: Option<String>,
    pub note: Option<String>,
    pub latency_ms: Option<u64>,
    pub health: Option<Value>,
    pub status: Option<Value>,
    pub error: Option<String>,
    /// Seconds since the Unix epoch.
    pub probed_at_unix: u64,
}

/// Probe one peer: health, then the status body if the entry names one.
pub fn probe(spec: &PeerSpec) -> PeerStatus {
    let base = base_for(spec);
    let mut out = PeerStatus {
        id: spec.id.clone(),
        server: spec.server.clone(),
        kind: spec.kind,
        state: PeerState::Disabled,
        base_url: base.clone(),
        hardware: spec.hardware.clone(),
        capabilities: spec.capabilities.clone(),
        robots: spec.robots.clone(),
        reads: spec.read_paths.keys().cloned().collect(),
        can_estop: spec.estop_path.is_some(),
        adapter: spec.adapter.clone(),
        note: spec.note.clone(),
        latency_ms: None,
        health: None,
        status: None,
        error: None,
        probed_at_unix: now_unix(),
    };
    let Some(base) = base else {
        out.error = Some(format!("disabled via {}=off", env_var_for(&spec.id)));
        return out;
    };
    let started = Instant::now();
    match crate::peers::get_json(&format!("{base}{}", spec.health_path)) {
        Ok(health) => {
            out.latency_ms = Some(started.elapsed().as_millis() as u64);
            let status = spec
                .status_path
                .as_ref()
                .and_then(|path| crate::peers::get_json(&format!("{base}{path}")).ok());
            out.state = if health.get("http_status").is_some() {
                PeerState::Degraded
            } else {
                classify(spec, &health, status.as_ref())
            };
            out.health = Some(health);
            out.status = status;
        }
        Err(err) => {
            out.state = PeerState::Offline;
            out.error = Some(err);
        }
    }
    out
}

/// Probe every enabled peer in parallel.
pub fn probe_all(registry: &Registry) -> Vec<PeerStatus> {
    let specs: Vec<&PeerSpec> = registry.peers().collect();
    std::thread::scope(|scope| {
        let handles: Vec<_> = specs
            .iter()
            .map(|spec| scope.spawn(move || probe(spec)))
            .collect();
        handles
            .into_iter()
            .zip(specs.iter())
            .map(|(handle, spec)| {
                handle.join().unwrap_or_else(|_| {
                    let mut failed = probe_disabled_shape(spec);
                    failed.state = PeerState::Offline;
                    failed.error = Some("probe thread panicked".to_string());
                    failed
                })
            })
            .collect()
    })
}

fn probe_disabled_shape(spec: &PeerSpec) -> PeerStatus {
    PeerStatus {
        id: spec.id.clone(),
        server: spec.server.clone(),
        kind: spec.kind,
        state: PeerState::Disabled,
        base_url: None,
        hardware: spec.hardware.clone(),
        capabilities: spec.capabilities.clone(),
        robots: spec.robots.clone(),
        reads: spec.read_paths.keys().cloned().collect(),
        can_estop: spec.estop_path.is_some(),
        adapter: spec.adapter.clone(),
        note: spec.note.clone(),
        latency_ms: None,
        health: None,
        status: None,
        error: None,
        probed_at_unix: now_unix(),
    }
}

/// GET a path the registry lists under `read_paths`. Anything else is refused.
pub fn read(spec: &PeerSpec, read_name: &str) -> Result<Value, String> {
    let path = spec.read_paths.get(read_name).ok_or_else(|| {
        format!(
            "not_implemented: {} has no read named '{read_name}' (known: {})",
            spec.id,
            spec.read_paths
                .keys()
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        )
    })?;
    let base = base_for(spec).ok_or_else(|| format!("{} disabled", spec.id))?;
    crate::peers::get_json(&format!("{base}{path}"))
}

/// POST the entry's stop. No confirm: stopping is always allowed. A flying robot's entry must ask
/// for a hover, never a motor cut: this call goes out with every global stop.
pub fn estop(spec: &PeerSpec) -> Result<Value, String> {
    let path = spec
        .estop_path
        .as_ref()
        .ok_or_else(|| format!("{} has no e-stop path", spec.id))?;
    let base = base_for(spec).ok_or_else(|| format!("{} disabled", spec.id))?;
    let url = format!("{base}{path}");
    match &spec.estop_body {
        Some(body) => crate::peers::post_json(&url, body, &[]),
        None => crate::peers::post_empty(&url),
    }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

static REGISTRY: std::sync::OnceLock<(Registry, Option<String>)> = std::sync::OnceLock::new();

/// The process-wide registry (bundled plus user file), loaded once.
pub fn global() -> &'static Registry {
    &REGISTRY.get_or_init(Registry::load).0
}

/// Error from the user peers file, if it failed to parse.
pub fn global_load_error() -> Option<&'static str> {
    REGISTRY.get_or_init(Registry::load).1.as_deref()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bundled() -> Registry {
        let parsed = Registry::parse(BUNDLED_PEERS_TOML);
        assert!(parsed.is_ok(), "{:?}", parsed.err());
        parsed.unwrap_or(Registry { peers: Vec::new() })
    }

    #[test]
    fn bundled_registry_lists_the_fleet() {
        let reg = bundled();
        for id in [
            "yahboom",
            "vla",
            "isaac",
            "loona",
            "open_drone",
            "robotics",
            "ros",
            "gazebo",
            "mujoco",
            "unitree",
            "bumi",
            "nori",
            "limx",
            "teleoperator",
            "lidar",
        ] {
            assert!(reg.get(id).is_some(), "missing {id}");
        }
        assert_eq!(reg.len(), 15);
        assert!(reg.get("universal_actuator").is_none());
    }

    #[test]
    fn existing_env_names_still_map() {
        let reg = bundled();
        for (id, env) in [
            ("yahboom", "ROBOTCRAFT_YAHBOOM_URL"),
            ("vla", "ROBOTCRAFT_VLA_URL"),
            ("isaac", "ROBOTCRAFT_ISAAC_URL"),
            ("loona", "ROBOTCRAFT_LOONA_URL"),
            ("open_drone", "ROBOTCRAFT_OPEN_DRONE_URL"),
        ] {
            assert!(reg.get(id).is_some());
            assert_eq!(env_var_for(id), env);
        }
        assert_eq!(
            reg.get("yahboom").map(|s| s.base_url.as_str()),
            Some(crate::peers::DEFAULT_YAHBOOM_URL)
        );
        assert_eq!(
            reg.get("open_drone").map(|s| s.base_url.as_str()),
            Some(crate::peers::DEFAULT_OPEN_DRONE_URL)
        );
    }

    #[test]
    fn off_disables_and_url_overrides() {
        let reg = bundled();
        let Some(spec) = reg.get("mujoco") else {
            return;
        };
        assert_eq!(effective_base(spec, Some("off")), None);
        assert_eq!(
            effective_base(spec, Some("http://10.0.0.5:11046/")).as_deref(),
            Some("http://10.0.0.5:11046")
        );
        assert_eq!(
            effective_base(spec, None).as_deref(),
            Some("http://127.0.0.1:11046")
        );
    }

    #[test]
    fn lookup_by_server_name_and_robot_alias() {
        let reg = bundled();
        assert_eq!(
            reg.get("open-drone-mcp").map(|s| s.id.as_str()),
            Some("open_drone")
        );
        assert_eq!(
            reg.for_robot("Boomy").map(|s| s.id.as_str()),
            Some("yahboom")
        );
        assert_eq!(
            reg.for_robot("nori_a3").map(|s| s.id.as_str()),
            Some("nori")
        );
        assert!(reg.for_robot("craftarm_6dof").is_none());
    }

    #[test]
    fn override_replaces_adds_and_hides() {
        let mut reg = bundled();
        let overrides = Registry::parse(
            r#"
            [[peer]]
            id = "mujoco"
            server = "mujoco-mcp"
            kind = "simulator"
            base_url = "http://192.168.1.20:11046"
            health_path = "/api/health"

            [[peer]]
            id = "lab_arm"
            server = "lab-arm-mcp"
            kind = "robot"
            base_url = "http://127.0.0.1:12000"
            health_path = "/health"

            [[peer]]
            id = "limx"
            server = "limx-robotics-mcp"
            kind = "simulator"
            base_url = "http://127.0.0.1:11044"
            health_path = "/api/health"
            enabled = false
            "#,
        );
        assert!(overrides.is_ok(), "{:?}", overrides.err());
        if let Ok(overrides) = overrides {
            reg.merge(overrides);
        }
        assert_eq!(
            reg.get("mujoco").map(|s| s.base_url.as_str()),
            Some("http://192.168.1.20:11046")
        );
        assert!(reg.get("lab_arm").is_some());
        assert!(reg.get("limx").is_none());
        assert_eq!(reg.len(), 15);
    }

    #[test]
    fn duplicate_ids_and_bad_toml_are_errors() {
        let dup = "[[peer]]\nid='a'\nserver='a'\nkind='tool'\nbase_url='x'\nhealth_path='/h'\n\
                   [[peer]]\nid='a'\nserver='b'\nkind='tool'\nbase_url='y'\nhealth_path='/h'\n";
        assert!(Registry::parse(dup).is_err());
        assert!(Registry::parse("[[peer]]\nid = 1").is_err());
    }

    #[test]
    fn yahboom_today_is_simulated_not_live() {
        // Bodies captured from Goliath 2026-12-07 12:32 (robot bridge down).
        let reg = bundled();
        let Some(spec) = reg.get("yahboom") else {
            return;
        };
        let health = json!({"status": "online", "robot_connection": {"ros": "disconnected"}});
        let telemetry = json!({"status": "offline", "source": "simulated", "message": "Robot bridge disconnected"});
        assert_eq!(
            classify(spec, &health, Some(&telemetry)),
            PeerState::Simulated
        );
        let live = json!({"status": "live", "source": "ros"});
        assert_eq!(classify(spec, &health, Some(&live)), PeerState::Live);
        assert_eq!(classify(spec, &health, None), PeerState::Up);
    }

    #[test]
    fn open_drone_dry_run_is_simulated() {
        // Body captured from Goliath 2026-12-07 12:32.
        let reg = bundled();
        let Some(spec) = reg.get("open_drone") else {
            return;
        };
        let dry =
            json!({"status": "ok", "backend": "dryrun", "connected": false, "simulated": true});
        assert_eq!(classify(spec, &dry, None), PeerState::Simulated);
        let real =
            json!({"status": "ok", "backend": "tello", "connected": true, "simulated": false});
        assert_eq!(classify(spec, &real, None), PeerState::Live);
        let idle =
            json!({"status": "ok", "backend": "tello", "connected": false, "simulated": false});
        assert_eq!(classify(spec, &idle, None), PeerState::Up);
    }

    #[test]
    fn simulators_without_engine_are_degraded() {
        let reg = bundled();
        for (id, key) in [("mujoco", "mujoco_available"), ("gazebo", "gz_available")] {
            let Some(spec) = reg.get(id) else {
                continue;
            };
            assert_eq!(
                classify(spec, &json!({"status": "degraded", key: false}), None),
                PeerState::Degraded,
                "{id}"
            );
            assert_eq!(
                classify(spec, &json!({"status": "ok", key: true}), None),
                PeerState::Live,
                "{id}"
            );
        }
        let Some(isaac) = reg.get("isaac") else {
            return;
        };
        assert_eq!(
            classify(
                isaac,
                &json!({"success": true, "data": {"isaac_available": false}}),
                None
            ),
            PeerState::Degraded
        );
    }

    #[test]
    fn mock_robots_are_simulated_and_plain_ok_is_only_up() {
        let reg = bundled();
        if let Some(bumi) = reg.get("bumi") {
            let mock = json!({"status": "online", "connected": true, "mock": true});
            assert_eq!(classify(bumi, &mock, None), PeerState::Simulated);
        }
        if let Some(nori) = reg.get("nori") {
            let status = json!({"session_connected": false, "mock": false});
            assert_eq!(
                classify(nori, &json!({"status": "ok"}), Some(&status)),
                PeerState::Up
            );
        }
        for id in [
            "unitree",
            "limx",
            "robotics",
            "loona",
            "lidar",
            "vla",
            "teleoperator",
        ] {
            if let Some(spec) = reg.get(id) {
                assert_eq!(
                    classify(spec, &json!({"status": "ok"}), None),
                    PeerState::Up,
                    "{id}"
                );
            }
        }
    }

    #[test]
    fn no_entry_can_be_live_from_an_empty_body() {
        for spec in bundled().peers() {
            assert_ne!(
                classify(spec, &json!({}), None),
                PeerState::Live,
                "{}",
                spec.id
            );
        }
    }

    #[test]
    fn reads_are_whitelisted() {
        let reg = bundled();
        let Some(ros) = reg.get("ros") else {
            return;
        };
        let refused = read(ros, "publish");
        assert!(refused.is_err());
        assert!(refused
            .err()
            .unwrap_or_default()
            .starts_with("not_implemented"));
    }

    /// A local HTTP listener that answers every request with `reply` and records what it got.
    fn recording_server(
        reply: &'static str,
    ) -> std::io::Result<(String, std::sync::mpsc::Receiver<String>)> {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        let base = format!("http://{}", listener.local_addr()?);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(300)));
                let mut request = Vec::new();
                let mut buf = [0u8; 2048];
                while let Ok(n) = stream.read(&mut buf) {
                    if n == 0 {
                        break;
                    }
                    request.extend_from_slice(&buf[..n]);
                }
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                    reply.len()
                );
                if tx
                    .send(String::from_utf8_lossy(&request).to_string())
                    .is_err()
                {
                    break;
                }
            }
        });
        Ok((base, rx))
    }

    /// open-drone-mcp's own `/api/emergency-stop` force-disarms: an airborne drone falls.
    #[test]
    fn stopping_a_drone_asks_it_to_hover_and_never_cuts_the_motors() -> Result<(), String> {
        let (base, requests) =
            recording_server(r#"{"success":true,"message":"Holding position."}"#)
                .map_err(|e| e.to_string())?;
        let mut spec = bundled()
            .get("open_drone")
            .cloned()
            .ok_or("open_drone missing")?;
        spec.base_url = base;

        let body = estop(&spec)?;

        let sent = requests
            .recv_timeout(std::time::Duration::from_secs(5))
            .map_err(|e| e.to_string())?;
        assert!(sent.starts_with("POST /api/flight "), "{sent}");
        assert!(sent.contains(r#""operation":"hover""#), "{sent}");
        assert!(!sent.contains("emergency"), "{sent}");
        assert_eq!(body["success"], true);
        Ok(())
    }

    #[test]
    fn a_refused_hover_is_reported_and_not_followed_by_a_motor_cut() -> Result<(), String> {
        let (base, requests) =
            recording_server(r#"{"success":false,"error":"The vehicle is in RTL"}"#)
                .map_err(|e| e.to_string())?;
        let mut spec = bundled()
            .get("open_drone")
            .cloned()
            .ok_or("open_drone missing")?;
        spec.base_url = base;

        let body = estop(&spec)?;

        let wait = std::time::Duration::from_millis(1500);
        let first = requests.recv_timeout(wait).map_err(|e| e.to_string())?;
        assert!(first.contains(r#""operation":"hover""#), "{first}");
        assert!(
            requests.recv_timeout(wait).is_err(),
            "no second request may follow"
        );
        assert_eq!(body["success"], false);
        Ok(())
    }

    #[test]
    fn hardware_absent_robots_are_marked() {
        let reg = bundled();
        for id in ["bumi", "nori", "unitree", "limx"] {
            assert_eq!(
                reg.get(id).map(|s| s.hardware.as_str()),
                Some("absent"),
                "{id}"
            );
        }
    }
}
