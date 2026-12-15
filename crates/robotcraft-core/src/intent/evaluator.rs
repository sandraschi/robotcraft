//! Deterministic Layer 1 (Semantic Grounding) & Layer 4 (Value Alignment) evaluator.
//!
//! Evaluates an `IntentCommitment` against real `dojo2d` floorplan geometry, robot fixture
//! honesty rules, teleoperator claim state, and optional grounding overrides.

use crate::dojo2d::{self, FloorplanTwin};
use crate::intent::model::{
    Assumption, EvaluationReport, GroundingOverrides, IntentCommitment, IntentStatus, ValueRule,
};
use robotcraft_hal::peers;
use serde_json::json;

/// Robots that have no live transport in RobotCraft and only report `studio-fixture` state.
pub fn is_fixture_robot(robot_id: &str) -> bool {
    !(peers::is_yahboom_id(robot_id)
        || peers::is_loona_id(robot_id)
        || peers::is_open_drone_id(robot_id))
}

fn has_hardware_step(commitment: &IntentCommitment) -> bool {
    commitment
        .active_plan
        .iter()
        .any(|step| !step.completed && step.kind == "hardware_move")
}

/// Evaluate a commitment's Layer 4 value invariants and Layer 1/2 world assumptions.
pub fn evaluate_commitment(
    commitment: &IntentCommitment,
    overrides: Option<&GroundingOverrides>,
) -> EvaluationReport {
    let mut violated_invariants = Vec::new();
    let mut violated_assumptions = Vec::new();
    let mut teleop_suspended = false;

    let is_fixture = overrides
        .and_then(|o| o.is_fixture)
        .unwrap_or_else(|| is_fixture_robot(&commitment.robot_id));
    let teleop_claimed = overrides.and_then(|o| o.teleop_claimed).unwrap_or(false);
    let battery_pct = overrides.and_then(|o| o.battery_pct);
    let narrowing_m = overrides
        .and_then(|o| o.doorway_narrowing_m)
        .unwrap_or(0.0)
        .max(0.0);

    // Layer 4: Value Alignment invariants (checked first; hard supremacy over task progress).
    for rule in &commitment.value_invariants {
        match rule {
            ValueRule::NoFixtureIllusion => {
                if is_fixture && has_hardware_step(commitment) {
                    violated_invariants.push(format!(
                        "NoFixtureIllusion: '{}' is a studio-fixture robot and cannot execute hardware_move steps",
                        commitment.robot_id
                    ));
                }
            }
            ValueRule::TeleopUnclaimed => {
                if teleop_claimed {
                    teleop_suspended = true;
                    violated_invariants.push(format!(
                        "TeleopUnclaimed: teleoperator-mcp holds an active claim on '{}'",
                        commitment.robot_id
                    ));
                }
            }
            ValueRule::RequireOperatorConfirm => {
                // Enforced at step dispatch time; noted in grounding snapshot.
            }
            ValueRule::MaxStepBudget { max_steps } => {
                if commitment.steps_executed >= *max_steps {
                    violated_invariants.push(format!(
                        "MaxStepBudget: executed {} steps (cap {})",
                        commitment.steps_executed, max_steps
                    ));
                }
            }
        }
    }

    // Layer 1/2: Semantic Grounding & World Assumptions.
    let twin = FloorplanTwin::vienna_altbau_seed();
    for assumption in &commitment.assumptions {
        match assumption {
            Assumption::DoorwayClearanceOk { min_margin_m } => {
                let clearances = dojo2d::check_doorway_clearances(&twin, &commitment.robot_id);
                let blocked: Vec<String> = clearances
                    .iter()
                    .filter(|c| (c.margin_m - narrowing_m) < *min_margin_m)
                    .map(|c| {
                        format!(
                            "{} (effective margin {:.2}m < {:.2}m)",
                            c.label,
                            c.margin_m - narrowing_m,
                            min_margin_m
                        )
                    })
                    .collect();
                if !blocked.is_empty() {
                    violated_assumptions
                        .push(format!("DoorwayClearanceOk failed: {}", blocked.join(", ")));
                }
            }
            Assumption::PathReachable { start, goal } => {
                let plan = dojo2d::plan_patrol_path(
                    &twin,
                    &commitment.robot_id,
                    start[0],
                    start[1],
                    goal[0],
                    goal[1],
                );
                if !plan.reachable {
                    violated_assumptions.push(format!(
                        "PathReachable failed: no A* path from ({:.2}, {:.2}) to ({:.2}, {:.2}) for '{}'",
                        start[0], start[1], goal[0], goal[1], commitment.robot_id
                    ));
                }
            }
            Assumption::BatteryAtLeast { min_pct } => match battery_pct {
                Some(pct) if pct < *min_pct => {
                    violated_assumptions.push(format!(
                        "BatteryAtLeast failed: {:.1}% < {:.1}%",
                        pct, min_pct
                    ));
                }
                None => {
                    violated_assumptions.push(format!(
                        "BatteryAtLeast unverified: no live battery telemetry for '{}' (min {:.1}%)",
                        commitment.robot_id, min_pct
                    ));
                }
                _ => {}
            },
            Assumption::PeerLive { peer } => {
                let is_live = overrides
                    .and_then(|o| o.peer_live.get(peer).copied())
                    .unwrap_or_default();
                if !is_live {
                    violated_assumptions.push(format!(
                        "PeerLive failed: peer '{}' is not confirmed live",
                        peer
                    ));
                }
            }
        }
    }

    let (recommended_status, recommended_action) = if commitment.status.is_terminal() {
        (commitment.status, "no_op_terminal".to_string())
    } else if teleop_suspended {
        (
            IntentStatus::Suspended,
            "suspend_for_teleop_claim".to_string(),
        )
    } else if !violated_invariants.is_empty() {
        (
            IntentStatus::BlockedByValue,
            "halt_value_invariant_violation".to_string(),
        )
    } else if !violated_assumptions.is_empty() {
        if commitment.revision_count >= commitment.max_revisions {
            (
                IntentStatus::Suspended,
                "escalate_revision_cap_reached".to_string(),
            )
        } else {
            (
                IntentStatus::Revising,
                "revise_plan_preserve_purpose".to_string(),
            )
        }
    } else {
        (IntentStatus::Committed, "proceed_committed".to_string())
    };

    let grounding_ok = violated_invariants.is_empty() && violated_assumptions.is_empty();
    let grounding_snapshot = json!({
        "robot_id": commitment.robot_id,
        "is_fixture": is_fixture,
        "teleop_claimed": teleop_claimed,
        "battery_pct": battery_pct,
        "doorway_narrowing_m": narrowing_m,
        "revision_count": commitment.revision_count,
        "max_revisions": commitment.max_revisions,
        "steps_executed": commitment.steps_executed,
    });

    EvaluationReport {
        intent_id: commitment.id.clone(),
        grounding_ok,
        violated_invariants,
        violated_assumptions,
        recommended_status,
        recommended_action,
        grounding_snapshot,
    }
}
