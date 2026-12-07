//! Honesty and safety gates. None of these tests may move hardware: every motion call is
//! made without `confirm`, and the gate must answer before any peer is contacted.

use databasecraft_store::DatabaseStore;
use robotcraft_core::{dispatch, stop_acknowledged, Command};
use serde_json::{json, Value};

fn store() -> DatabaseStore {
    match DatabaseStore::open_in_memory() {
        Ok(store) => store,
        Err(err) => {
            eprintln!("in-memory store: {err}");
            std::process::exit(1)
        }
    }
}

async fn robot_ids(store: &DatabaseStore) -> Vec<String> {
    let listed = dispatch(Command::ListRobots, store).await;
    listed["available_robots"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row["id"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

#[tokio::test]
async fn catalog_names_no_transport_robotcraft_does_not_have() {
    let store = store();
    let listed = dispatch(Command::ListRobots, &store).await;
    let rows = listed["available_robots"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(rows.len() >= 8);
    for row in rows {
        let protocol = row["protocol"].as_str().unwrap_or("").to_ascii_lowercase();
        for claim in ["udp /", "can bus", "micro-ros", "dds", "sts3215 bus"] {
            assert!(!protocol.contains(claim), "{} claims {claim}", row["id"]);
        }
    }
}

#[tokio::test]
async fn fixture_robots_report_no_measured_state() {
    let store = store();
    for id in [
        "saschibot",
        "nori_a3",
        "noetix_bumi",
        "unitree_go2",
        "craftarm_6dof",
    ] {
        let telem = dispatch(
            Command::GetTelemetry {
                robot_id: id.to_string(),
            },
            &store,
        )
        .await;
        assert_eq!(telem["live"], false, "{id}");
        assert_eq!(telem["source"], "studio-fixture", "{id}");
        let body = &telem["telemetry"];
        assert_eq!(body["fixture"], true, "{id}");
        assert!(body["battery_percentage"].is_null(), "{id}");
        assert_eq!(body["is_armed"], false, "{id}");
        assert_eq!(body["current_velocity"]["linear_x"], 0.0, "{id}");
        assert_eq!(body["current_velocity"]["angular_z"], 0.0, "{id}");
    }
}

#[tokio::test]
async fn bumi_and_nori_say_no_hardware_yet() {
    let store = store();
    for id in ["noetix_bumi", "nori_a3"] {
        let telem = dispatch(
            Command::GetTelemetry {
                robot_id: id.to_string(),
            },
            &store,
        )
        .await;
        assert_eq!(telem["hardware"], "absent", "{id}");
        assert!(
            telem["note"].as_str().unwrap_or("").contains("no ")
                && telem["note"]
                    .as_str()
                    .unwrap_or("")
                    .contains("hardware yet"),
            "{id}: {}",
            telem["note"]
        );
    }
}

#[tokio::test]
async fn no_robot_is_live_without_a_peer_saying_so() {
    let store = store();
    for id in robot_ids(&store).await {
        let telem = dispatch(
            Command::GetTelemetry {
                robot_id: id.clone(),
            },
            &store,
        )
        .await;
        if telem["live"] == true {
            assert_ne!(telem["source"], "studio-fixture", "{id}");
        }
    }
}

#[tokio::test]
async fn every_workflow_is_labelled_canned_and_not_executed() {
    let store = store();
    let workflows = [
        "wave_and_greet",
        "bimanual_caddy_pickup",
        "explore_and_map",
        "stand_and_balance",
    ];
    for id in robot_ids(&store).await {
        for workflow in workflows {
            let res = dispatch(
                Command::RunAiBehaviorWorkflow {
                    robot_id: id.clone(),
                    workflow_type: workflow.to_string(),
                },
                &store,
            )
            .await;
            assert_eq!(res["mode"], "canned", "{id} {workflow}");
            assert_eq!(res["executed"], false, "{id} {workflow}");
            let summary = res["trajectory"]["summary"].as_str().unwrap_or("");
            assert!(
                summary.contains("Not executed"),
                "{id} {workflow}: {summary}"
            );
        }
    }
}

#[tokio::test]
async fn every_yahboom_motion_verb_holds_without_confirm() {
    let store = store();
    for op in [
        "forward",
        "backward",
        "turn_left",
        "turn_right",
        "strafe_left",
        "strafe_right",
        "FORWARD",
    ] {
        let res = dispatch(
            Command::YahboomCall {
                operation: op.to_string(),
                param1: None,
                confirm: false,
            },
            &store,
        )
        .await;
        assert_eq!(res["confirm_required"], true, "{op}");
        assert_eq!(res["dispatched"], false, "{op}");
    }
}

#[tokio::test]
async fn nonzero_twist_holds_for_every_alias_of_boomy() {
    let store = store();
    for id in ["yahboom_rover", "yahboom", "raspbot", "boomy", "rosmaster"] {
        for (x, y, z) in [(0.2, 0.0, 0.0), (0.0, 0.1, 0.0), (0.0, 0.0, -0.5)] {
            let res = dispatch(
                Command::TeleopTwist {
                    linear_x: x,
                    linear_y: y,
                    angular_z: z,
                    robot_id: id.to_string(),
                    confirm: false,
                },
                &store,
            )
            .await;
            assert_eq!(res["confirm_required"], true, "{id} {x} {y} {z}");
            assert_eq!(res["dispatched"], false, "{id} {x} {y} {z}");
        }
    }
}

#[tokio::test]
async fn isaac_start_holds_without_confirm() {
    let store = store();
    let res = dispatch(
        Command::IsaacStart {
            scene_name: "lab".to_string(),
            confirm: false,
        },
        &store,
    )
    .await;
    assert_eq!(res["confirm_required"], true);
    assert_eq!(res["success"], false);
}

#[test]
fn stop_counts_only_when_the_peer_says_so() {
    assert!(stop_acknowledged(&json!({ "success": true })));
    assert!(stop_acknowledged(&json!({ "status": "stopped" })));
    assert!(!stop_acknowledged(&json!({ "success": false })));
    assert!(!stop_acknowledged(
        &json!({ "success": true, "http_status": 503 })
    ));
}

#[tokio::test]
async fn urdf_pose_without_a_path_never_invents_one() {
    let store = store();
    let res: Value = dispatch(
        Command::UrdfPose {
            path: String::new(),
            joints: Vec::new(),
        },
        &store,
    )
    .await;
    if res["success"] == false {
        // Either nothing is configured, or the configured file failed to load.
        assert!(res["not_configured"] == true || res["path"].is_string());
    } else {
        assert!(res["path"].is_string());
    }
}
