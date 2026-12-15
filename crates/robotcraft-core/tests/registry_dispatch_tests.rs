//! Registry commands, audit log and the teleoperator claim gate, through the command bus.
//! These tests never send motion: every motion command is unconfirmed.

use databasecraft_store::DatabaseStore;
use robotcraft_core::{audit, claim_block, dispatch, stop_report, Command};
use serde_json::json;

fn store() -> DatabaseStore {
    match DatabaseStore::open_in_memory() {
        Ok(store) => store,
        Err(err) => {
            eprintln!("in-memory store: {err}");
            std::process::exit(1)
        }
    }
}

#[tokio::test]
async fn probe_lists_every_registry_peer_and_none_is_live_without_its_rule() {
    let store = store();
    let res = dispatch(Command::ProbePeers, &store).await;
    let peers = res["peers"].as_array().cloned().unwrap_or_default();
    assert_eq!(
        peers.len(),
        res["peer_count"].as_u64().unwrap_or(0) as usize
    );
    assert!(peers.len() >= 15);
    for row in &peers {
        let state = row["state"].as_str().unwrap_or("");
        assert!(
            ["disabled", "offline", "up", "degraded", "simulated", "live"].contains(&state),
            "{row}"
        );
        if state == "offline" || state == "disabled" {
            assert!(row["health"].is_null(), "{}", row["id"]);
        }
        if row["hardware"] == "absent" && row["kind"] == "robot" {
            // A robot with no hardware can be simulated or up, never live.
            assert_ne!(state, "live", "{}", row["id"]);
        }
    }
    for legacy in ["yahboom", "vla", "isaac", "loona", "open_drone"] {
        assert!(res[legacy].is_object(), "legacy key {legacy}");
    }
}

#[tokio::test]
async fn peer_detail_and_unknown_peer() {
    let store = store();
    let res = dispatch(
        Command::PeerDetail {
            id: "mujoco-mcp".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(res["success"], true);
    assert_eq!(res["spec"]["id"], "mujoco");
    assert_eq!(res["env_override"], "ROBOTCRAFT_MUJOCO_URL");
    assert!(res["history"].is_array());

    let missing = dispatch(
        Command::PeerDetail {
            id: "universal-actuator-mcp".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(missing["success"], false);
    assert!(missing["known"].as_array().map(|k| k.len()).unwrap_or(0) >= 15);
}

#[tokio::test]
async fn peer_get_refuses_paths_outside_the_whitelist() {
    let store = store();
    let res = dispatch(
        Command::PeerGet {
            id: "ros".to_string(),
            read: "publish".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(res["success"], false);
    assert_eq!(res["not_implemented"], true);
}

#[tokio::test]
async fn gated_commands_land_in_the_audit_log_even_when_held() {
    let store = store();
    let _ = dispatch(
        Command::YahboomCall {
            operation: "forward".to_string(),
            param1: None,
            confirm: false,
        },
        &store,
    )
    .await;
    let _ = dispatch(
        Command::IsaacStart {
            scene_name: "lab".to_string(),
            confirm: false,
        },
        &store,
    )
    .await;
    let _ = dispatch(Command::Status, &store).await;
    let log = dispatch(Command::AuditLog { limit: 10 }, &store).await;
    let entries = log["audit"]["entries"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(entries.len(), 2, "{log}");
    assert_eq!(entries[0]["command"], "isaac_start");
    assert_eq!(entries[0]["outcome"], "held_confirm_required");
    assert_eq!(entries[1]["command"], "yahboom_call");
    assert_eq!(entries[1]["confirm"], 0);
}

#[test]
fn a_drone_stop_report_says_hover_and_that_the_motors_still_run() {
    let registry = robotcraft_hal::registry::Registry::bundled();
    let Some(spec) = registry.get("open_drone") else {
        unreachable!("open_drone is bundled");
    };
    let (row, ok) = stop_report(spec, Ok(json!({ "success": true })));
    assert!(ok);
    let effect = row["effect"].as_str().unwrap_or("");
    assert!(effect.contains("Hover"), "{row}");
    assert!(effect.contains("keep running"), "{row}");

    let (refused, ok) = stop_report(
        spec,
        Ok(json!({ "success": false, "error": "The vehicle is in RTL" })),
    );
    assert!(!ok);
    assert_eq!(refused["acknowledged"], false);
    assert_eq!(refused["peer"]["error"], "The vehicle is in RTL");
}

#[test]
fn claim_gate_blocks_only_a_claimed_robot() {
    let claims = json!({
        "boomy": { "robot_id": "boomy", "operator_id": "pico-headset", "claimed_at": 1765100000.0 }
    });
    let blocked = claim_block(&["boomy", "yahboom"], Some(&claims));
    assert!(blocked.is_some());
    if let Some(refusal) = blocked {
        assert_eq!(refusal["refused"], "claimed");
        assert_eq!(refusal["claimed_by"], "pico-headset");
        assert_eq!(refusal["dispatched"], false);
        assert_eq!(audit::outcome_of(&refusal), "refused");
    }
    assert!(claim_block(&["loona"], Some(&claims)).is_none());
    assert!(claim_block(&["boomy"], None).is_none());
    assert!(claim_block(&["boomy"], Some(&json!({}))).is_none());
}
