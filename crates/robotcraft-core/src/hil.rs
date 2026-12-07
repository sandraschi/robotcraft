//! Boomy hardware-in-the-loop check: the pure parts (limits, preflight, report).
//!
//! The interactive run lives in `robotcraft-cli hil-boomy`: it refuses unless yahboom-mcp
//! reports the robot live, asks the operator to type the robot's name, drives slowly for a
//! short time, stops, and prints telemetry before and after. It never runs in CI.

use serde_json::{json, Value};

pub const MAX_SPEED_MPS: f32 = 0.15;
pub const MIN_SPEED_MPS: f32 = 0.05;
pub const MAX_SECONDS: f32 = 2.0;
pub const MIN_SECONDS: f32 = 0.3;
pub const CONFIRM_WORD: &str = "BOOMY";

pub fn clamp_speed(v: f32) -> f32 {
    if v.is_finite() {
        v.abs().clamp(MIN_SPEED_MPS, MAX_SPEED_MPS)
    } else {
        MIN_SPEED_MPS
    }
}

pub fn clamp_seconds(s: f32) -> f32 {
    if s.is_finite() {
        s.clamp(MIN_SECONDS, MAX_SECONDS)
    } else {
        MIN_SECONDS
    }
}

/// The check may only move a robot that yahboom-mcp reports live.
pub fn preflight(telemetry: &Value) -> Result<(), String> {
    if telemetry["source"] != json!("yahboom-mcp") {
        return Err(format!(
            "telemetry source is {}, not yahboom-mcp",
            telemetry["source"]
        ));
    }
    if telemetry["live"] != json!(true) {
        let note = telemetry["note"].as_str().unwrap_or("no note");
        return Err(format!("Boomy is not live: {note}"));
    }
    Ok(())
}

pub fn confirmed(typed: &str) -> bool {
    typed.trim().eq_ignore_ascii_case(CONFIRM_WORD)
}

fn field(t: &Value, pointer: &str) -> String {
    match t.pointer(pointer) {
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => "-".to_string(),
        Some(other) => other.to_string(),
    }
}

/// Rows of (field, before, after) from two telemetry responses.
pub fn compare(before: &Value, after: &Value) -> Vec<(String, String, String)> {
    [
        ("live", "/live"),
        ("battery %", "/telemetry/battery_percentage"),
        ("voltage V", "/telemetry/voltage"),
        ("linear m/s", "/telemetry/current_velocity/linear_x"),
        ("angular rad/s", "/telemetry/current_velocity/angular_z"),
        ("heading", "/telemetry/imu/heading"),
        ("nearest obstacle m", "/telemetry/scan/nearest_m"),
        ("position x", "/peer/position/x"),
        ("position y", "/peer/position/y"),
    ]
    .iter()
    .map(|(name, ptr)| (name.to_string(), field(before, ptr), field(after, ptr)))
    .collect()
}

pub fn render_table(rows: &[(String, String, String)]) -> String {
    let mut out = format!("{:<20} {:>16} {:>16}\n", "field", "before", "after");
    for (name, before, after) in rows {
        out.push_str(&format!("{name:<20} {before:>16} {after:>16}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_hold_whatever_is_asked() {
        assert_eq!(clamp_speed(5.0), MAX_SPEED_MPS);
        assert_eq!(clamp_speed(-5.0), MAX_SPEED_MPS);
        assert_eq!(clamp_speed(0.0), MIN_SPEED_MPS);
        assert_eq!(clamp_speed(f32::NAN), MIN_SPEED_MPS);
        assert_eq!(clamp_seconds(60.0), MAX_SECONDS);
        assert_eq!(clamp_seconds(f32::INFINITY), MIN_SECONDS);
    }

    #[test]
    fn preflight_refuses_anything_but_live_yahboom() {
        // Today's Goliath shape: server up, robot bridge down.
        let simulated = json!({ "live": false, "source": "studio-fixture", "note": "Robot bridge disconnected" });
        assert!(preflight(&simulated).is_err());
        let fixture = json!({ "live": true, "source": "studio-fixture" });
        assert!(preflight(&fixture).is_err());
        let live = json!({ "live": true, "source": "yahboom-mcp" });
        assert!(preflight(&live).is_ok());
    }

    #[test]
    fn only_the_robot_name_confirms() {
        assert!(confirmed(" boomy\n"));
        assert!(!confirmed("y"));
        assert!(!confirmed(""));
    }

    #[test]
    fn table_shows_missing_values_as_dashes() {
        let before = json!({ "live": true, "telemetry": { "battery_percentage": 81.5 } });
        let after = json!({ "live": true, "telemetry": {} });
        let rows = compare(&before, &after);
        let battery = rows.iter().find(|r| r.0 == "battery %");
        assert_eq!(
            battery.map(|r| (r.1.as_str(), r.2.as_str())),
            Some(("81.5", "-"))
        );
        assert!(render_table(&rows).contains("before"));
    }
}
