//! Fleet workspace: every registry peer with its live state, and a page per peer.
//!
//! Probing runs on a background thread every few seconds, never on the UI thread. State is
//! always shown as a word plus a colour, so the colour never carries the meaning alone.

use crate::RobotCraftGui;
use databasecraft_store::DatabaseStore;
use eframe::egui::{self, Color32, RichText};
use robotcraft_core::{dispatch, Command};
use robotcraft_hal::registry::{self, PeerKind, PeerState, PeerStatus};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const PROBE_INTERVAL: Duration = Duration::from_secs(5);

pub struct FleetState {
    pub rows: Arc<Mutex<Vec<PeerStatus>>>,
    pub probing: Arc<AtomicBool>,
    pub last_probe: Option<Instant>,
    pub selected: Option<String>,
    pub read_result: Option<(String, Value)>,
    pub detail: Option<Value>,
    pub auto_probe: bool,
    pub sim_confirm: bool,
    pub sim_seconds: f32,
}

impl Default for FleetState {
    fn default() -> Self {
        Self {
            rows: Arc::new(Mutex::new(Vec::new())),
            probing: Arc::new(AtomicBool::new(false)),
            last_probe: None,
            selected: None,
            read_result: None,
            detail: None,
            auto_probe: true,
            sim_confirm: false,
            sim_seconds: 2.0,
        }
    }
}

impl FleetState {
    /// Start a background probe unless one is running or the last one is recent.
    pub fn tick(&mut self, ctx: &egui::Context, store: &Arc<DatabaseStore>, force: bool) {
        let due = self
            .last_probe
            .is_none_or(|t| t.elapsed() >= PROBE_INTERVAL);
        if !(force || (self.auto_probe && due)) {
            return;
        }
        if self.probing.swap(true, Ordering::SeqCst) {
            return;
        }
        self.last_probe = Some(Instant::now());
        let rows = Arc::clone(&self.rows);
        let probing = Arc::clone(&self.probing);
        let store = Arc::clone(store);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let fresh = registry::probe_all(registry::global());
            let states: Vec<(String, String)> = fresh
                .iter()
                .map(|r| (r.id.clone(), r.state.as_str().to_string()))
                .collect();
            let _ = robotcraft_core::audit::record_peer_states(&store, &states);
            if let Ok(mut guard) = rows.lock() {
                *guard = fresh;
            }
            probing.store(false, Ordering::SeqCst);
            ctx.request_repaint();
        });
    }

    pub fn snapshot(&self) -> Vec<PeerStatus> {
        self.rows.lock().map(|g| g.clone()).unwrap_or_default()
    }
}

/// Text colour for a state, picked per theme so it stays readable on the panel background.
pub fn state_color(state: PeerState, dark_mode: bool) -> Color32 {
    match (state, dark_mode) {
        (PeerState::Live, true) => Color32::from_rgb(52, 211, 153),
        (PeerState::Live, false) => Color32::from_rgb(4, 108, 78),
        (PeerState::Simulated, true) => Color32::from_rgb(125, 180, 255),
        (PeerState::Simulated, false) => Color32::from_rgb(29, 78, 216),
        (PeerState::Up, true) => Color32::from_rgb(226, 232, 240),
        (PeerState::Up, false) => Color32::from_rgb(30, 41, 59),
        (PeerState::Degraded, true) => Color32::from_rgb(251, 191, 36),
        (PeerState::Degraded, false) => Color32::from_rgb(133, 77, 14),
        (PeerState::Offline, true) => Color32::from_rgb(252, 129, 129),
        (PeerState::Offline, false) => Color32::from_rgb(153, 27, 27),
        (PeerState::Disabled, true) => Color32::from_rgb(170, 182, 199),
        (PeerState::Disabled, false) => Color32::from_rgb(51, 65, 85),
    }
}

fn kind_label(kind: PeerKind) -> &'static str {
    match kind {
        PeerKind::Robot => "robot",
        PeerKind::Simulator => "simulator",
        PeerKind::Policy => "policy",
        PeerKind::Tool => "tool",
        PeerKind::Sensor => "sensor",
    }
}

fn state_meaning(state: PeerState, kind: PeerKind) -> &'static str {
    match (state, kind) {
        (PeerState::Live, PeerKind::Robot) => "live: the server reports a real robot link",
        (PeerState::Live, PeerKind::Simulator) => {
            "live: the simulator engine is installed and ready"
        }
        (PeerState::Live, _) => "live: the server's live rule passed",
        (PeerState::Simulated, _) => {
            "simulated: the server answers with mock, dry-run or simulated data"
        }
        (PeerState::Up, _) => "up: the server answers; nothing says a robot or engine is attached",
        (PeerState::Degraded, _) => "degraded: the server answers but its backend is missing",
        (PeerState::Offline, _) => "offline: no answer",
        (PeerState::Disabled, _) => "disabled by ROBOTCRAFT_<ID>_URL=off",
    }
}

pub fn render(app: &mut RobotCraftGui, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let store = Arc::clone(&app.store);
    app.fleet.tick(&ctx, &store, false);
    ctx.request_repaint_after(PROBE_INTERVAL);

    let rows = app.fleet.snapshot();
    let dark = ui.visuals().dark_mode;

    ui.heading("Fleet");
    ui.label("Every robotics server in the peer registry. Probes are read-only. A state is live only when the server's own answer passes its registry rule.");
    ui.horizontal(|ui| {
        if ui.button("Probe now").clicked() {
            app.fleet.tick(&ctx, &store, true);
        }
        ui.checkbox(&mut app.fleet.auto_probe, "Probe every 5 s");
        if app.fleet.probing.load(Ordering::SeqCst) {
            ui.spinner();
            ui.label("probing");
        }
        if let Some(err) = registry::global_load_error() {
            ui.colored_label(
                state_color(PeerState::Offline, dark),
                format!("peers.toml override ignored: {err}"),
            );
        }
    });

    if rows.is_empty() {
        ui.label("No probe yet.");
    } else {
        let mut counts: Vec<(PeerState, usize)> = Vec::new();
        for row in &rows {
            match counts.iter_mut().find(|(s, _)| *s == row.state) {
                Some((_, n)) => *n += 1,
                None => counts.push((row.state, 1)),
            }
        }
        ui.horizontal_wrapped(|ui| {
            for (state, n) in counts {
                ui.label(
                    RichText::new(format!("{n} {}", state.as_str()))
                        .color(state_color(state, dark))
                        .strong(),
                );
            }
        });
    }
    ui.separator();

    egui::Grid::new("fleet_grid")
        .striped(true)
        .num_columns(6)
        .show(ui, |ui| {
            for head in ["Server", "Kind", "State", "Hardware", "Latency", "Robots"] {
                ui.strong(head);
            }
            ui.end_row();
            for row in &rows {
                let selected = app.fleet.selected.as_deref() == Some(row.id.as_str());
                if ui.selectable_label(selected, &row.server).clicked() {
                    app.fleet.selected = Some(row.id.clone());
                    app.fleet.read_result = None;
                    app.fleet.detail = None;
                }
                ui.label(kind_label(row.kind));
                ui.label(
                    RichText::new(row.state.as_str())
                        .color(state_color(row.state, dark))
                        .strong(),
                )
                .on_hover_text(state_meaning(row.state, row.kind));
                ui.label(&row.hardware);
                ui.label(
                    row.latency_ms
                        .map(|ms| format!("{ms} ms"))
                        .unwrap_or_else(|| "-".to_string()),
                );
                ui.label(if row.robots.is_empty() {
                    "-".to_string()
                } else {
                    row.robots[0].clone()
                });
                ui.end_row();
            }
        });

    let Some(selected) = app.fleet.selected.clone() else {
        ui.add_space(6.0);
        ui.label("Select a server for its page.");
        return;
    };
    let Some(row) = rows.iter().find(|r| r.id == selected).cloned() else {
        return;
    };
    ui.add_space(8.0);
    ui.separator();
    render_peer_page(app, ui, &row, dark);
}

fn render_peer_page(app: &mut RobotCraftGui, ui: &mut egui::Ui, row: &PeerStatus, dark: bool) {
    ui.heading(format!("{} ({})", row.server, kind_label(row.kind)));
    ui.label(
        RichText::new(state_meaning(row.state, row.kind))
            .color(state_color(row.state, dark))
            .strong(),
    );
    if let Some(note) = &row.note {
        ui.label(note);
    }
    ui.label(format!(
        "Base URL: {}   Override: {}",
        row.base_url.as_deref().unwrap_or("disabled"),
        registry::env_var_for(&row.id)
    ));
    ui.label(format!(
        "Hardware: {}   Capabilities: {}",
        row.hardware,
        row.capabilities.join(", ")
    ));
    if !row.robots.is_empty() {
        ui.label(format!("Robot ids: {}", row.robots.join(", ")));
    }
    if let Some(err) = &row.error {
        ui.colored_label(state_color(PeerState::Offline, dark), err);
    }

    ui.add_space(6.0);
    ui.strong("Reads (GET only)");
    ui.horizontal_wrapped(|ui| {
        if row.reads.is_empty() {
            ui.label("none declared");
        }
        for read in &row.reads {
            if ui.button(read).clicked() {
                let res = app.runtime.block_on(dispatch(
                    Command::PeerGet {
                        id: row.id.clone(),
                        read: read.clone(),
                    },
                    &app.store,
                ));
                app.fleet.read_result = Some((read.clone(), res));
            }
        }
        if ui.button("State history").clicked() {
            let res = app.runtime.block_on(dispatch(
                Command::PeerDetail { id: row.id.clone() },
                &app.store,
            ));
            app.fleet.detail = Some(res);
        }
    });

    ui.add_space(6.0);
    ui.strong("Commands");
    match row.adapter.as_deref() {
        Some("yahboom") => {
            ui.label("Motion, tools and stop for Boomy are on the Yahboom deck (confirm-gated; refused while teleoperator-mcp holds a claim).");
            if ui.button("Open Yahboom deck").clicked() {
                app.active_workspace = crate::ActiveWorkspace::YahboomDeck;
            }
        }
        Some("vla") => {
            ui.label(
                "Whitelisted prepare and download calls are in VLA studio. Training is rejected.",
            );
            if ui.button("Open VLA studio").clicked() {
                app.active_workspace = crate::ActiveWorkspace::VlaStudio;
            }
        }
        Some("isaac") => {
            ui.label("Isaac job start is below on this page and needs confirm.");
        }
        _ if row.id == "mujoco" => {
            ui.label("Run a bundled model here for a few seconds, read the pose, stop the job. Saschibot stands; the Go2-class dog walks a fixed trot. mujoco-mcp must run on this machine.");
            ui.horizontal(|ui| {
                ui.add(egui::Slider::new(&mut app.fleet.sim_seconds, 0.5..=10.0).text("s"));
                ui.checkbox(&mut app.fleet.sim_confirm, "Confirm start");
                let saschibot = ui.button("Run Saschibot in MuJoCo").clicked();
                let dog = ui.button("Walk the robot dog in MuJoCo").clicked();
                if saschibot || dog {
                    let robot = if dog { "unitree_go2" } else { "saschibot" };
                    let res = app.runtime.block_on(dispatch(
                        Command::SimStep {
                            robot: robot.to_string(),
                            seconds: app.fleet.sim_seconds,
                            confirm: app.fleet.sim_confirm,
                        },
                        &app.store,
                    ));
                    app.fleet.read_result = Some(("sim_step".to_string(), res));
                    app.fleet.sim_confirm = false;
                }
            });
        }
        Some("loona") => {
            ui.label(
                "Loona tool calls run through loona_call (CLI or MCP); active TX needs confirm.",
            );
        }
        _ => {
            ui.label(
                "Read-only in RobotCraft: no command is wired for this server (not_implemented).",
            );
        }
    }
    if row.can_estop {
        ui.label("This server receives the e-stop (no confirm).");
    }

    if let Some((name, res)) = &app.fleet.read_result {
        ui.add_space(6.0);
        ui.strong(format!("Read: {name}"));
        egui::ScrollArea::vertical()
            .id_salt("fleet_read")
            .max_height(220.0)
            .show(ui, |ui| {
                ui.monospace(serde_json::to_string_pretty(res).unwrap_or_default());
            });
    }
    if let Some(detail) = &app.fleet.detail {
        ui.add_space(6.0);
        ui.strong("State history (changes only, newest first)");
        if let Some(rows) = detail["history"].as_array() {
            if rows.is_empty() {
                ui.label("none recorded yet");
            }
            for h in rows {
                ui.label(format!(
                    "{}  {}",
                    h["ts"].as_str().unwrap_or(""),
                    h["state"].as_str().unwrap_or("")
                ));
            }
        }
    }
    if let Some(health) = &row.health {
        egui::CollapsingHeader::new("Last health body")
            .id_salt("fleet_health")
            .show(ui, |ui| {
                ui.monospace(serde_json::to_string_pretty(health).unwrap_or_default());
            });
    }
    if let Some(status) = &row.status {
        egui::CollapsingHeader::new("Last status body")
            .id_salt("fleet_status")
            .show(ui, |ui| {
                ui.monospace(serde_json::to_string_pretty(status).unwrap_or_default());
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel(c: u8) -> f64 {
        let c = f64::from(c) / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    fn luminance(c: Color32) -> f64 {
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f64 {
        let (la, lb) = (luminance(a), luminance(b));
        let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    /// WCAG AA for normal text (4.5:1) against each theme's opaque fills. `faint_bg_color`
    /// (striped rows) is a translucent overlay, so it is checked blended over the panel.
    #[test]
    fn state_colours_are_readable_in_both_themes() {
        let all = [
            PeerState::Live,
            PeerState::Simulated,
            PeerState::Up,
            PeerState::Degraded,
            PeerState::Offline,
            PeerState::Disabled,
        ];
        fn fills(v: &egui::Visuals) -> Vec<Color32> {
            let mut out = vec![v.panel_fill, v.window_fill, v.extreme_bg_color];
            out.retain(|c| c.a() == 255);
            // Premultiplied overlay over the panel fill.
            let f = v.faint_bg_color;
            let p = v.panel_fill;
            let inv = 255 - u16::from(f.a());
            let blend =
                |o: u8, b: u8| -> u8 { (u16::from(o) + u16::from(b) * inv / 255).min(255) as u8 };
            out.push(Color32::from_rgb(
                blend(f.r(), p.r()),
                blend(f.g(), p.g()),
                blend(f.b(), p.b()),
            ));
            out
        }
        // egui defaults plus the studio's own themes, which are what users see.
        let mut dark_bg = fills(&egui::Visuals::dark());
        dark_bg.extend(fills(&crate::harsh_visuals()));
        let mut light_bg = fills(&egui::Visuals::light());
        light_bg.extend(fills(&crate::crisp_light_visuals()));
        assert!(dark_bg.len() >= 2 && light_bg.len() >= 2);
        for state in all {
            for bg in &dark_bg {
                let ratio = contrast(state_color(state, true), *bg);
                assert!(ratio >= 4.5, "{state:?} dark on {bg:?}: {ratio:.2}");
            }
            for bg in &light_bg {
                let ratio = contrast(state_color(state, false), *bg);
                assert!(ratio >= 4.5, "{state:?} light on {bg:?}: {ratio:.2}");
            }
        }
    }

    #[test]
    fn every_state_has_a_word() {
        for state in [PeerState::Live, PeerState::Offline, PeerState::Disabled] {
            assert!(!state.as_str().is_empty());
            assert!(!state_meaning(state, PeerKind::Robot).is_empty());
        }
    }
}
