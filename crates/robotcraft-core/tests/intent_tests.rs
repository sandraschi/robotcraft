//! Integration tests for the IDEAI (Intent-Driven Embodied AI) commitment kernel.

use databasecraft_store::DatabaseStore;
use robotcraft_core::intent::model::{Assumption, GroundingOverrides, IntentAction, PlannedStep};
use robotcraft_core::{audit, dispatch, Command};
use serde_json::json;

fn mem_store() -> DatabaseStore {
    let store = DatabaseStore::open_in_memory().expect("in-memory sqlite");
    audit::ensure_schema(&store).expect("audit schema");
    store
}

#[tokio::test]
async fn dojo_patrol_commitment_lifecycle_reaches_satisfied() {
    let store = mem_store();
    let res = dispatch(
        Command::Intent {
            action: IntentAction::Commit {
                robot_id: "saschibot".to_string(),
                purpose: "Patrol Altbau hallway to balcony".to_string(),
                parent_id: None,
                assumptions: vec![
                    Assumption::DoorwayClearanceOk { min_margin_m: 0.05 },
                    Assumption::PathReachable {
                        start: [1.5, 3.7],
                        goal: [8.0, 3.2],
                    },
                ],
                value_invariants: None,
                active_plan: vec![PlannedStep {
                    id: "s1".to_string(),
                    label: "Run 2D A* patrol".to_string(),
                    kind: "dojo_patrol".to_string(),
                    params: json!({
                        "start_x": 1.5,
                        "start_y": 3.7,
                        "goal_x": 8.0,
                        "goal_y": 3.2
                    }),
                    completed: false,
                }],
                max_revisions: Some(3),
                grounding: None,
            },
        },
        &store,
    )
    .await;

    assert_eq!(res["success"], true);
    assert_eq!(res["commitment"]["status"], "committed");
    let id = res["commitment"]["id"].as_str().expect("id").to_string();

    let step = dispatch(
        Command::Intent {
            action: IntentAction::Step {
                intent_id: id.clone(),
                confirm: false,
                grounding: None,
            },
        },
        &store,
    )
    .await;
    assert_eq!(step["success"], true);
    assert_eq!(step["commitment"]["status"], "satisfied");
    assert_eq!(step["step_result"]["mode"], "dojo2d_patrol");
    assert_eq!(step["step_result"]["reachable"], true);

    let hist = dispatch(
        Command::Intent {
            action: IntentAction::History {
                intent_id: id,
                limit: Some(10),
            },
        },
        &store,
    )
    .await;
    assert_eq!(hist["success"], true);
    assert!(hist["count"].as_u64().unwrap_or(0) >= 2);
}

#[tokio::test]
async fn doorway_perturbation_triggers_revising_and_preserves_purpose() {
    let store = mem_store();
    let res = dispatch(
        Command::Intent {
            action: IntentAction::Commit {
                robot_id: "saschibot".to_string(),
                purpose: "Inspect room B".to_string(),
                parent_id: None,
                assumptions: vec![Assumption::DoorwayClearanceOk { min_margin_m: 0.05 }],
                value_invariants: None,
                active_plan: vec![PlannedStep {
                    id: "s1".to_string(),
                    label: "Traverse hallway".to_string(),
                    kind: "observe".to_string(),
                    params: json!({}),
                    completed: false,
                }],
                max_revisions: Some(2),
                grounding: None,
            },
        },
        &store,
    )
    .await;
    let id = res["commitment"]["id"].as_str().expect("id").to_string();

    // Inject synthetic obstacle narrowing doorways by 0.8m -> assumption must fail.
    let eval = dispatch(
        Command::Intent {
            action: IntentAction::Evaluate {
                intent_id: id.clone(),
                grounding: Some(GroundingOverrides {
                    doorway_narrowing_m: Some(0.8),
                    ..Default::default()
                }),
            },
        },
        &store,
    )
    .await;
    assert_eq!(eval["success"], true);
    assert_eq!(eval["commitment"]["status"], "revising");
    assert_eq!(eval["evaluation"]["grounding_ok"], false);

    // Revise with rationale -> purpose stays intact, revision_count increments.
    let rev = dispatch(
        Command::Intent {
            action: IntentAction::Revise {
                intent_id: id.clone(),
                rationale: "Doorway obstacle cleared; resume inspection".to_string(),
                active_plan: None,
                assumptions: None,
                grounding: None,
            },
        },
        &store,
    )
    .await;
    assert_eq!(rev["success"], true);
    assert_eq!(rev["commitment"]["status"], "committed");
    assert_eq!(rev["commitment"]["purpose"], "Inspect room B");
    assert_eq!(rev["commitment"]["revision_count"], 1);
}

#[tokio::test]
async fn anti_thrashing_guard_suspends_after_max_revisions() {
    let store = mem_store();
    let res = dispatch(
        Command::Intent {
            action: IntentAction::Commit {
                robot_id: "saschibot".to_string(),
                purpose: "Bounded task".to_string(),
                parent_id: None,
                assumptions: vec![],
                value_invariants: None,
                active_plan: vec![],
                max_revisions: Some(1),
                grounding: None,
            },
        },
        &store,
    )
    .await;
    let id = res["commitment"]["id"].as_str().expect("id").to_string();

    let r1 = dispatch(
        Command::Intent {
            action: IntentAction::Revise {
                intent_id: id.clone(),
                rationale: "First revision".to_string(),
                active_plan: None,
                assumptions: None,
                grounding: None,
            },
        },
        &store,
    )
    .await;
    assert_eq!(r1["success"], true);

    let r2 = dispatch(
        Command::Intent {
            action: IntentAction::Revise {
                intent_id: id,
                rationale: "Second revision exceeds cap".to_string(),
                active_plan: None,
                assumptions: None,
                grounding: None,
            },
        },
        &store,
    )
    .await;
    assert_eq!(r2["success"], false);
    assert_eq!(r2["refused"], "revision_cap_exceeded");
    assert_eq!(r2["commitment"]["status"], "suspended");
}

#[tokio::test]
async fn fixture_honesty_vetoes_hardware_move_on_studio_fixture() {
    let store = mem_store();
    let res = dispatch(
        Command::Intent {
            action: IntentAction::Commit {
                robot_id: "nori_a3".to_string(),
                purpose: "Move physical arm".to_string(),
                parent_id: None,
                assumptions: vec![],
                value_invariants: None,
                active_plan: vec![PlannedStep {
                    id: "hw-1".to_string(),
                    label: "Drive joints".to_string(),
                    kind: "hardware_move".to_string(),
                    params: json!({}),
                    completed: false,
                }],
                max_revisions: None,
                grounding: None,
            },
        },
        &store,
    )
    .await;
    assert_eq!(res["success"], true);
    assert_eq!(res["commitment"]["status"], "blocked_by_value");
    assert_eq!(
        res["evaluation"]["recommended_action"],
        "halt_value_invariant_violation"
    );
}

#[tokio::test]
async fn confirm_gate_and_teleop_claim_and_estop_supremacy() {
    let store = mem_store();
    let res = dispatch(
        Command::Intent {
            action: IntentAction::Commit {
                robot_id: "yahboom_rover".to_string(),
                purpose: "Advance 20cm in lab".to_string(),
                parent_id: None,
                assumptions: vec![],
                value_invariants: None,
                active_plan: vec![PlannedStep {
                    id: "hw-1".to_string(),
                    label: "Forward pulse".to_string(),
                    kind: "hardware_move".to_string(),
                    params: json!({ "linear_x": 0.2 }),
                    completed: false,
                }],
                max_revisions: None,
                grounding: None,
            },
        },
        &store,
    )
    .await;
    assert_eq!(res["commitment"]["status"], "committed");
    let id = res["commitment"]["id"].as_str().expect("id").to_string();

    // Without confirm -> held.
    let unconfirmed = dispatch(
        Command::Intent {
            action: IntentAction::Step {
                intent_id: id.clone(),
                confirm: false,
                grounding: None,
            },
        },
        &store,
    )
    .await;
    assert_eq!(unconfirmed["success"], false);
    assert_eq!(unconfirmed["confirm_required"], true);

    // Teleop claim -> suspended.
    let claimed = dispatch(
        Command::Intent {
            action: IntentAction::Evaluate {
                intent_id: id.clone(),
                grounding: Some(GroundingOverrides {
                    teleop_claimed: Some(true),
                    ..Default::default()
                }),
            },
        },
        &store,
    )
    .await;
    assert_eq!(claimed["commitment"]["status"], "suspended");

    // Re-evaluate with claim cleared -> committed again.
    let restored = dispatch(
        Command::Intent {
            action: IntentAction::Evaluate {
                intent_id: id.clone(),
                grounding: None,
            },
        },
        &store,
    )
    .await;
    assert_eq!(restored["commitment"]["status"], "committed");

    // Global E-Stop must suspend every active commitment atomically.
    let estop = dispatch(
        Command::EmergencyStop {
            reason: "operator halt".to_string(),
        },
        &store,
    )
    .await;
    let suspended = estop["suspended_intents"]
        .as_array()
        .expect("suspended_intents array");
    assert!(suspended.iter().any(|v| v.as_str() == Some(id.as_str())));

    let after = dispatch(
        Command::Intent {
            action: IntentAction::Show { intent_id: id },
        },
        &store,
    )
    .await;
    assert_eq!(after["commitment"]["status"], "suspended");
}
