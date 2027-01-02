//! Persistent record of what the cockpit told robots and simulators to do.
//!
//! Every command that can move something, start something or stop something is written to
//! `audit_log`, including the ones a gate held back. Peer status changes go to
//! `peer_status_history` (one row per change, 30 days kept). The store is databasecraft-store:
//! a file in the platform data dir for the app and CLI, in memory for tests.

use crate::Command;
use databasecraft_store::DatabaseStore;
use serde_json::{json, Value};
use std::path::PathBuf;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS audit_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ts TEXT NOT NULL,
    surface TEXT NOT NULL,
    command TEXT NOT NULL,
    target TEXT,
    confirm INTEGER NOT NULL,
    outcome TEXT NOT NULL,
    args TEXT,
    detail TEXT
);
CREATE INDEX IF NOT EXISTS audit_log_ts ON audit_log(ts);
CREATE TABLE IF NOT EXISTS peer_status_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ts TEXT NOT NULL,
    peer TEXT NOT NULL,
    state TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS peer_status_history_peer ON peer_status_history(peer, id);
";

const DETAIL_LIMIT: usize = 2000;

static SURFACE: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();

/// Name the process surface once at startup: `studio`, `cli` or `mcp`.
pub fn set_surface(surface: &'static str) {
    let _ = SURFACE.set(surface);
}

pub fn surface() -> &'static str {
    SURFACE.get().copied().unwrap_or("unknown")
}

/// `robotcraft.db` in the platform data dir (`%APPDATA%\robotcraft\data` on Windows).
pub fn default_db_path() -> Option<PathBuf> {
    if let Ok(value) = std::env::var("ROBOTCRAFT_DB") {
        if !value.trim().is_empty() {
            return Some(PathBuf::from(value.trim()));
        }
    }
    directories::ProjectDirs::from("", "", "robotcraft").map(|d| d.data_dir().join("robotcraft.db"))
}

/// Open the on-disk store, creating the folder and schema. Falls back to memory with the
/// reason, so the caller can tell the user that nothing will be kept.
pub fn open_store() -> (DatabaseStore, Option<String>) {
    let attempt = default_db_path()
        .ok_or_else(|| "no data directory on this system".to_string())
        .and_then(|path| {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|err| format!("create {}: {err}", parent.display()))?;
            }
            DatabaseStore::open(&path).map_err(|err| format!("open {}: {err}", path.display()))
        });
    match attempt {
        Ok(store) => match ensure_schema(&store) {
            Ok(()) => (store, None),
            Err(err) => (memory_store(), Some(err)),
        },
        Err(err) => (memory_store(), Some(err)),
    }
}

fn memory_store() -> DatabaseStore {
    match DatabaseStore::open_in_memory() {
        Ok(store) => {
            let _ = ensure_schema(&store);
            store
        }
        Err(err) => {
            eprintln!("[robotcraft] in-memory store failed: {err}");
            std::process::exit(1)
        }
    }
}

pub fn ensure_schema(store: &DatabaseStore) -> Result<(), String> {
    store
        .execute(SCHEMA)
        .map(|_| ())
        .map_err(|err| err.to_string())
}

/// SQLite string literal. Single quotes doubled, NUL removed; SQLite has no backslash escapes.
fn lit(text: &str) -> String {
    format!("'{}'", text.replace('\0', "").replace('\'', "''"))
}

fn clip(text: String) -> String {
    if text.len() <= DETAIL_LIMIT {
        return text;
    }
    let mut cut = DETAIL_LIMIT;
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    format!("{}...", &text[..cut])
}

/// Which commands are audited, with their target and confirm flag.
pub fn audit_meta(cmd: &Command) -> Option<(&'static str, String, bool)> {
    match cmd {
        Command::TeleopTwist {
            robot_id, confirm, ..
        } => Some(("teleop_twist", robot_id.clone(), *confirm)),
        Command::YahboomCall {
            operation, confirm, ..
        } => Some(("yahboom_call", format!("yahboom:{operation}"), *confirm)),
        Command::LoonaCall {
            tool,
            operation,
            confirm,
            ..
        } => Some(("loona_call", format!("loona:{tool}.{operation}"), *confirm)),
        Command::VlaCall {
            tool,
            operation,
            confirm,
            ..
        } => Some(("vla_call", format!("vla:{tool}.{operation}"), *confirm)),
        Command::IsaacStart {
            scene_name,
            confirm,
        } => Some(("isaac_start", format!("isaac:{scene_name}"), *confirm)),
        Command::EmergencyStop { .. } => Some(("emergency_stop", "all".to_string(), false)),
        Command::SimStep { robot, confirm, .. } => {
            let robot = if robot.is_empty() {
                crate::sim::DEFAULT_ROBOT
            } else {
                robot
            };
            Some(("sim_step", format!("mujoco:{robot}"), *confirm))
        }
        Command::ScadRender {
            source, confirm, ..
        } => Some(("scad_render", source.clone(), *confirm)),
        Command::Intent { action } => match action {
            crate::intent::model::IntentAction::Commit { robot_id, .. } => {
                Some(("intent_commit", robot_id.clone(), false))
            }
            crate::intent::model::IntentAction::Revise { intent_id, .. } => {
                Some(("intent_revise", intent_id.clone(), false))
            }
            crate::intent::model::IntentAction::Step {
                intent_id, confirm, ..
            } => Some(("intent_step", intent_id.clone(), *confirm)),
            crate::intent::model::IntentAction::Suspend { intent_id, .. } => {
                Some(("intent_suspend", intent_id.clone(), false))
            }
            crate::intent::model::IntentAction::Abandon { intent_id, .. } => {
                Some(("intent_abandon", intent_id.clone(), false))
            }
            _ => None,
        },
        _ => None,
    }
}

/// One word for what happened, read from the dispatch result.
pub fn outcome_of(result: &Value) -> &'static str {
    if result.get("confirm_required").and_then(|v| v.as_bool()) == Some(true) {
        "held_confirm_required"
    } else if result.get("refused").is_some() {
        "refused"
    } else if result.get("rejected").and_then(|v| v.as_bool()) == Some(true) {
        "rejected"
    } else if result.get("success").and_then(|v| v.as_bool()) == Some(true) {
        "ok"
    } else if result.get("dispatched").and_then(|v| v.as_bool()) == Some(true) {
        "sent_peer_reported_failure"
    } else {
        "failed"
    }
}

pub fn record(store: &DatabaseStore, cmd: &Command, result: &Value) -> Result<(), String> {
    let Some((name, target, confirm)) = audit_meta(cmd) else {
        return Ok(());
    };
    ensure_schema(store)?;
    let args = serde_json::to_string(cmd).unwrap_or_default();
    let detail = clip(serde_json::to_string(result).unwrap_or_default());
    let sql = format!(
        "INSERT INTO audit_log (ts, surface, command, target, confirm, outcome, args, detail) \
         VALUES ({}, {}, {}, {}, {}, {}, {}, {});",
        lit(&chrono::Utc::now().to_rfc3339()),
        lit(surface()),
        lit(name),
        lit(&target),
        i32::from(confirm),
        lit(outcome_of(result)),
        lit(&clip(args)),
        lit(&detail),
    );
    store
        .execute(&sql)
        .map(|_| ())
        .map_err(|err| err.to_string())
}

fn rows_as_objects(columns: &[String], rows: &[Vec<Value>]) -> Vec<Value> {
    rows.iter()
        .map(|row| {
            let mut obj = serde_json::Map::new();
            for (col, value) in columns.iter().zip(row.iter()) {
                obj.insert(col.clone(), value.clone());
            }
            Value::Object(obj)
        })
        .collect()
}

/// Newest first.
pub fn recent(store: &DatabaseStore, limit: usize) -> Result<Vec<Value>, String> {
    ensure_schema(store)?;
    let limit = limit.clamp(1, 500);
    let result = store
        .query(&format!(
            "SELECT id, ts, surface, command, target, confirm, outcome, args FROM audit_log \
             ORDER BY id DESC LIMIT {limit};"
        ))
        .map_err(|err| err.to_string())?;
    Ok(rows_as_objects(&result.columns, &result.rows))
}

/// Write one row per peer whose state differs from its last recorded state; prune rows older
/// than 30 days. Returns how many changes were written.
pub fn record_peer_states(
    store: &DatabaseStore,
    states: &[(String, String)],
) -> Result<usize, String> {
    ensure_schema(store)?;
    let mut written = 0;
    let now = chrono::Utc::now();
    for (peer, state) in states {
        let last = store
            .query(&format!(
                "SELECT state FROM peer_status_history WHERE peer = {} ORDER BY id DESC LIMIT 1;",
                lit(peer)
            ))
            .map_err(|err| err.to_string())?;
        let previous = last
            .rows
            .first()
            .and_then(|row| row.first())
            .and_then(|v| v.as_str().map(str::to_string));
        if previous.as_deref() != Some(state.as_str()) {
            store
                .execute(&format!(
                    "INSERT INTO peer_status_history (ts, peer, state) VALUES ({}, {}, {});",
                    lit(&now.to_rfc3339()),
                    lit(peer),
                    lit(state)
                ))
                .map_err(|err| err.to_string())?;
            written += 1;
        }
    }
    let cutoff = now - chrono::Duration::days(30);
    store
        .execute(&format!(
            "DELETE FROM peer_status_history WHERE ts < {};",
            lit(&cutoff.to_rfc3339())
        ))
        .map_err(|err| err.to_string())?;
    Ok(written)
}

pub fn peer_history(store: &DatabaseStore, peer: &str, limit: usize) -> Result<Vec<Value>, String> {
    ensure_schema(store)?;
    let result = store
        .query(&format!(
            "SELECT ts, state FROM peer_status_history WHERE peer = {} ORDER BY id DESC LIMIT {};",
            lit(peer),
            limit.clamp(1, 200)
        ))
        .map_err(|err| err.to_string())?;
    Ok(rows_as_objects(&result.columns, &result.rows))
}

pub fn summary(rows: &[Value]) -> Value {
    json!({ "count": rows.len(), "entries": rows })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> DatabaseStore {
        memory_store()
    }

    #[test]
    fn quoting_survives_hostile_text() {
        assert_eq!(lit("it's"), "'it''s'");
        let store = store();
        let cmd = Command::IsaacStart {
            scene_name: "lab'); DROP TABLE audit_log; --".to_string(),
            confirm: false,
        };
        let result = json!({ "confirm_required": true, "success": false });
        assert!(record(&store, &cmd, &result).is_ok());
        let rows = recent(&store, 10).unwrap_or_default();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["target"], "isaac:lab'); DROP TABLE audit_log; --");
        assert_eq!(rows[0]["outcome"], "held_confirm_required");
    }

    #[test]
    fn only_gated_and_stop_commands_are_recorded() {
        let store = store();
        assert!(record(&store, &Command::Status, &json!({"success": true})).is_ok());
        assert!(recent(&store, 10).unwrap_or_default().is_empty());
        let estop = Command::EmergencyStop {
            reason: "test".to_string(),
        };
        assert!(record(&store, &estop, &json!({"success": false})).is_ok());
        let rows = recent(&store, 10).unwrap_or_default();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["command"], "emergency_stop");
        assert_eq!(rows[0]["outcome"], "failed");
    }

    #[test]
    fn outcomes_are_read_from_the_result() {
        assert_eq!(
            outcome_of(&json!({"confirm_required": true})),
            "held_confirm_required"
        );
        assert_eq!(outcome_of(&json!({"refused": "claimed"})), "refused");
        assert_eq!(outcome_of(&json!({"success": true})), "ok");
        assert_eq!(
            outcome_of(&json!({"success": false, "dispatched": true})),
            "sent_peer_reported_failure"
        );
        assert_eq!(outcome_of(&json!({})), "failed");
    }

    #[test]
    fn peer_history_keeps_changes_only() {
        let store = store();
        let up = vec![("yahboom".to_string(), "simulated".to_string())];
        assert_eq!(record_peer_states(&store, &up).unwrap_or(99), 1);
        assert_eq!(record_peer_states(&store, &up).unwrap_or(99), 0);
        let live = vec![("yahboom".to_string(), "live".to_string())];
        assert_eq!(record_peer_states(&store, &live).unwrap_or(99), 1);
        let rows = peer_history(&store, "yahboom", 10).unwrap_or_default();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["state"], "live");
    }

    #[test]
    fn long_details_are_clipped_on_a_char_boundary() {
        let text = "\u{00e9}".repeat(DETAIL_LIMIT);
        let clipped = clip(text);
        assert!(clipped.ends_with("..."));
        assert!(clipped.len() <= DETAIL_LIMIT + 3);
    }
}
