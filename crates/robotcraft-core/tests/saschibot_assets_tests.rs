//! The Saschibot CAD plan names files that exist in this repository, and the spec and URDF
//! answer through the command bus.

use databasecraft_store::DatabaseStore;
use robotcraft_core::{dispatch, saschibot, Command};
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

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
async fn every_cad_plan_path_exists() {
    let store = store();
    let plan = dispatch(
        Command::GetRobotCadPlan {
            robot_id: "saschirob".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(plan["success"], true);
    let mut paths: Vec<String> = [
        "urdf_path",
        "glb",
        "base_deck",
        "flange_plate",
        "visor_bezel",
        "dock_plate",
    ]
    .iter()
    .filter_map(|k| plan[*k].as_str().map(str::to_string))
    .collect();
    for part in plan["stl_parts"].as_array().cloned().unwrap_or_default() {
        if let Some(p) = part.as_str() {
            paths.push(p.to_string());
        }
    }
    assert_eq!(paths.len(), 16);
    for p in paths {
        assert!(repo_root().join(&p).is_file(), "missing {p}");
    }
    assert!(!plan["source_repo"]
        .as_str()
        .unwrap_or("")
        .starts_with("rust-saschirob-mcp/models"));
}

#[tokio::test]
async fn bundled_urdf_poses_and_the_mast_extends() {
    let store = store();
    let low = dispatch(
        Command::UrdfPose {
            path: saschibot::BUILTIN_URDF_PATH.to_string(),
            joints: vec![("lift_stage3".to_string(), 0.0)],
        },
        &store,
    )
    .await;
    let high = dispatch(
        Command::UrdfPose {
            path: saschibot::BUILTIN_URDF_PATH.to_string(),
            joints: vec![
                ("lift_stage2".to_string(), 0.35),
                ("lift_stage3".to_string(), 0.70),
            ],
        },
        &store,
    )
    .await;
    assert_eq!(low["success"], true);
    assert_eq!(low["robot"], "saschirob");
    let top = |v: &serde_json::Value| {
        v["links"]
            .as_array()
            .map(|links| {
                links
                    .iter()
                    .filter_map(|l| l["z"].as_f64())
                    .fold(f64::MIN, f64::max)
            })
            .unwrap_or(0.0)
    };
    assert!(
        top(&high) > top(&low) + 0.5,
        "mast did not rise: {} vs {}",
        top(&high),
        top(&low)
    );
}

#[tokio::test]
async fn spec_through_the_bus_is_design_data() {
    let store = store();
    let res = dispatch(
        Command::SaschibotSpec {
            subsystem: "lift".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(res["source"], "design-spec");
    assert_eq!(res["live"], false);
    assert_eq!(res["spec"]["stages"], 3);
}

#[tokio::test]
async fn saschibot_workflows_use_its_urdf_joints() {
    let store = store();
    let model = robotcraft_core::urdf::parse_urdf(saschibot::URDF);
    assert!(model.is_ok());
    let Ok(model) = model else {
        return;
    };
    for wf in [
        "wave_and_greet",
        "bimanual_caddy_pickup",
        "mast_up_down",
        "dance",
    ] {
        let res = dispatch(
            Command::RunAiBehaviorWorkflow {
                robot_id: "saschibot".to_string(),
                workflow_type: wf.to_string(),
            },
            &store,
        )
        .await;
        assert_eq!(res["executed"], false, "{wf}");
        let frames = res["trajectory"]["keyframes"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert!(frames.len() >= 3, "{wf}");
        let sample = robotcraft_core::keyframes::sample(&frames, 1.0);
        let (joints, _) = robotcraft_core::keyframes::split_base(&sample);
        assert!(!joints.is_empty(), "{wf}");
        for (name, _) in joints {
            assert!(
                model.joints.iter().any(|j| j.name == name),
                "{wf}: channel {name} is not a Saschibot URDF joint"
            );
        }
    }
}
