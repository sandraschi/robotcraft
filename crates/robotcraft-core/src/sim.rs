//! Saschibot in MuJoCo through mujoco-mcp: load, run for a moment, read the pose, stop.
//!
//! RobotCraft does not link MuJoCo. It writes the bundled Saschibot MJCF to the temp dir,
//! asks mujoco-mcp (registry peer `mujoco`) to load and start it, reads
//! `simulations/{job}/state`, and always stops the job. mujoco-mcp loads models by file path,
//! so this works when mujoco-mcp runs on the same machine; otherwise the load step reports
//! that honestly. Starting a simulation is confirm-gated like any other start.

use robotcraft_hal::{peers, registry};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

/// `simulation/saschibot/mujoco/saschirob.xml`, compiled in.
pub const SASCHIBOT_MJCF: &str = include_str!("../../../simulation/saschibot/mujoco/saschirob.xml");
pub const MODEL_NAME: &str = "robotcraft_saschibot";

fn fail(stage: &str, err: impl Into<Value>, extra: Value) -> Value {
    let mut out = json!({
        "success": false,
        "engine": "mujoco-mcp",
        "stage": stage,
        "error": err.into()
    });
    if let (Some(o), Some(e)) = (out.as_object_mut(), extra.as_object()) {
        for (k, v) in e {
            o.insert(k.clone(), v.clone());
        }
    }
    out
}

/// Pull the base pose and a few readings out of a mujoco-mcp state body.
pub fn summarize_state(state: &Value) -> Value {
    let qpos: Vec<f64> = state["qpos"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_f64()).collect())
        .unwrap_or_default();
    let base = if qpos.len() >= 7 {
        json!({
            "position_m": [qpos[0], qpos[1], qpos[2]],
            "orientation_wxyz": [qpos[3], qpos[4], qpos[5], qpos[6]]
        })
    } else {
        Value::Null
    };
    json!({
        "sim_time_s": state["time"],
        "steps": state["step"],
        "base_pose": base,
        "qpos_len": qpos.len(),
        "body_count": state["body_positions"].as_array().map(|a| a.len()),
        "lift_stage3_m": state["sensor_readings"]["lift_stage3_pos"].get(0).cloned().unwrap_or(Value::Null)
    })
}

pub fn mujoco_step(seconds: f32, confirm: bool) -> Value {
    let seconds = seconds.clamp(0.2, 10.0);
    if !confirm {
        return json!({
            "success": false,
            "dispatched": false,
            "confirm_required": true,
            "engine": "mujoco-mcp",
            "model": MODEL_NAME,
            "seconds": seconds,
            "message": "Starting a MuJoCo job needs confirm=true. Nothing was sent."
        });
    }
    let Some(spec) = registry::global().get("mujoco") else {
        return fail("registry", "mujoco is not in the peer registry", json!({}));
    };
    let Some(base) = registry::base_for(spec) else {
        return fail(
            "registry",
            "mujoco-mcp disabled (ROBOTCRAFT_MUJOCO_URL=off)",
            json!({}),
        );
    };

    let health = match peers::get_json(&format!("{base}/api/health")) {
        Ok(h) => h,
        Err(err) => {
            return fail(
                "health",
                format!("mujoco-mcp not reachable at {base}: {err}"),
                json!({}),
            )
        }
    };
    if health["mujoco_available"] != json!(true) {
        return fail(
            "health",
            "mujoco-mcp answers but MuJoCo is not installed there (degraded)",
            json!({ "health": health }),
        );
    }

    let path = std::env::temp_dir().join(format!("{MODEL_NAME}.xml"));
    if let Err(err) = std::fs::write(&path, SASCHIBOT_MJCF) {
        return fail(
            "write_mjcf",
            format!("write {}: {err}", path.display()),
            json!({}),
        );
    }
    let load = peers::post_json(
        &format!("{base}/api/models/load"),
        &json!({ "name": MODEL_NAME, "uri": path.to_string_lossy() }),
        &[],
    );
    match &load {
        Ok(body) if body["success"] == json!(true) => {}
        Ok(body) => {
            return fail(
                "load",
                body["error"].clone(),
                json!({ "note": "mujoco-mcp loads by file path; it must run on this machine", "peer": body }),
            )
        }
        Err(err) => return fail("load", err.clone(), json!({})),
    }

    let start = match peers::post_json(
        &format!("{base}/api/simulations/start"),
        &json!({ "model_name": MODEL_NAME, "headless": true }),
        &[],
    ) {
        Ok(body) => body,
        Err(err) => return fail("start", err, json!({})),
    };
    let Some(job_id) = start["job_id"].as_str().map(str::to_string) else {
        return fail("start", start["error"].clone(), json!({ "peer": start }));
    };

    // Poll until the requested sim time has passed in wall time, keep the last good state.
    let started = Instant::now();
    let deadline = Duration::from_secs_f32(seconds + 4.0);
    let mut last_good: Option<Value> = None;
    let mut last_error = Value::Null;
    loop {
        std::thread::sleep(Duration::from_millis(250));
        match peers::get_json(&format!("{base}/api/simulations/{job_id}/state")) {
            Ok(state) if state["success"] == json!(true) => last_good = Some(state),
            Ok(state) => last_error = state["error"].clone(),
            Err(err) => last_error = json!(err),
        }
        let waited = started.elapsed();
        if last_good.is_some() && waited >= Duration::from_secs_f32(seconds) {
            break;
        }
        if waited >= deadline {
            break;
        }
    }

    // Always stop, whatever happened above.
    let stop = peers::post_json(
        &format!("{base}/api/simulations/stop"),
        &json!({ "job_id": job_id }),
        &[],
    );
    let stopped = matches!(&stop, Ok(b) if b["success"] == json!(true));

    match last_good {
        Some(state) => json!({
            "success": true,
            "dispatched": true,
            "engine": "mujoco-mcp",
            "mujoco_version": health["mujoco_version"],
            "model": MODEL_NAME,
            "job_id": job_id,
            "requested_seconds": seconds,
            "result": summarize_state(&state),
            "job_stopped": stopped,
            "note": "Simulated Saschibot in MuJoCo, not hardware."
        }),
        None => fail(
            "state",
            "the job never reported a state (runner crashed or too slow)",
            json!({ "job_id": job_id, "last_error": last_error, "job_stopped": stopped }),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unconfirmed_step_sends_nothing() {
        let res = mujoco_step(1.0, false);
        assert_eq!(res["confirm_required"], true);
        assert_eq!(res["dispatched"], false);
    }

    #[test]
    fn bundled_mjcf_is_the_saschibot_model() {
        assert!(SASCHIBOT_MJCF.contains("<mujoco"));
        assert!(SASCHIBOT_MJCF.contains("base_free"));
        assert!(SASCHIBOT_MJCF.contains("lift_stage3"));
    }

    #[test]
    fn state_summary_reads_the_free_base() {
        // Shape captured from mujoco-mcp 0.3.0 on Goliath, 2026-12-08.
        let state = json!({
            "success": true, "time": 3.86, "step": 1930,
            "qpos": [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.1],
            "body_positions": [[0.0, 0.0, 0.0], [0.0, 0.0, 0.1]],
            "sensor_readings": { "lift_stage3_pos": [0.0] }
        });
        let s = summarize_state(&state);
        assert_eq!(s["steps"], 1930);
        assert_eq!(s["base_pose"]["orientation_wxyz"][0], 1.0);
        assert_eq!(s["body_count"], 2);
        assert_eq!(s["lift_stage3_m"], 0.0);
    }

    /// Needs mujoco-mcp running on this machine with MuJoCo installed.
    #[test]
    #[ignore = "needs a running mujoco-mcp on 127.0.0.1:11046"]
    fn live_step_returns_a_pose_and_stops_the_job() {
        let res = mujoco_step(1.0, true);
        assert_eq!(res["success"], true, "{res}");
        assert!(res["result"]["steps"].as_u64().unwrap_or(0) > 0);
        assert!(res["result"]["base_pose"]["position_m"].is_array());
        assert_eq!(res["job_stopped"], true);
    }
}
