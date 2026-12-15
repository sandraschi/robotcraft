//! IDEAI (Intent-Driven Embodied AI) Commitment Kernel for RobotCraft.
//!
//! Organizes embodied control around explicit, revisable, value-constrained commitments
//! persisted in `robotcraft.db` and gated by RobotCraft's safety and honesty invariants.

pub mod evaluator;
pub mod model;
pub mod store;

use crate::dojo2d::{self, FloorplanTwin};
use databasecraft_store::DatabaseStore;
use model::{
    default_max_revisions, default_value_invariants, GroundingOverrides, IntentAction,
    IntentCommitment, IntentStatus, ValueRule,
};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};

static ID_SEQ: AtomicU64 = AtomicU64::new(1);

fn next_intent_id() -> String {
    let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
    let ts = chrono::Utc::now().format("%Y%m%d%H%M%S");
    format!("int-{ts}-{seq:04}")
}

/// Entry point invoked by `Command::Intent`.
pub fn dispatch_intent(action: IntentAction, store: &DatabaseStore) -> Value {
    match action {
        IntentAction::List { status, robot_id } => {
            match store::list_commitments(store, status.as_deref(), robot_id.as_deref()) {
                Ok(items) => json!({
                    "success": true,
                    "count": items.len(),
                    "commitments": items,
                }),
                Err(err) => json!({ "success": false, "error": err }),
            }
        }
        IntentAction::Show { intent_id } => match store::get_commitment(store, &intent_id) {
            Ok(Some(item)) => {
                let revisions = store::list_revisions(store, &intent_id, 25).unwrap_or_default();
                json!({
                    "success": true,
                    "commitment": item,
                    "revisions": revisions,
                })
            }
            Ok(None) => json!({
                "success": false,
                "error": format!("intent '{}' not found", intent_id),
            }),
            Err(err) => json!({ "success": false, "error": err }),
        },
        IntentAction::Commit {
            robot_id,
            purpose,
            parent_id,
            assumptions,
            value_invariants,
            active_plan,
            max_revisions,
            grounding,
        } => handle_commit(
            store,
            robot_id,
            purpose,
            parent_id,
            assumptions,
            value_invariants,
            active_plan,
            max_revisions,
            grounding.as_ref(),
        ),
        IntentAction::Evaluate {
            intent_id,
            grounding,
        } => handle_evaluate(store, &intent_id, grounding.as_ref()),
        IntentAction::Revise {
            intent_id,
            rationale,
            active_plan,
            assumptions,
            grounding,
        } => handle_revise(
            store,
            &intent_id,
            &rationale,
            active_plan,
            assumptions,
            grounding.as_ref(),
        ),
        IntentAction::Step {
            intent_id,
            confirm,
            grounding,
        } => handle_step(store, &intent_id, confirm, grounding.as_ref()),
        IntentAction::Suspend { intent_id, reason } => handle_status_change(
            store,
            &intent_id,
            IntentStatus::Suspended,
            "operator_suspend",
            &reason,
        ),
        IntentAction::Abandon { intent_id, reason } => handle_status_change(
            store,
            &intent_id,
            IntentStatus::Abandoned,
            "operator_abandon",
            &reason,
        ),
        IntentAction::History { intent_id, limit } => {
            match store::list_revisions(store, &intent_id, limit.unwrap_or(50)) {
                Ok(revisions) => json!({
                    "success": true,
                    "intent_id": intent_id,
                    "count": revisions.len(),
                    "revisions": revisions,
                }),
                Err(err) => json!({ "success": false, "error": err }),
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_commit(
    store: &DatabaseStore,
    robot_id: String,
    purpose: String,
    parent_id: Option<String>,
    assumptions: Vec<model::Assumption>,
    value_invariants: Option<Vec<ValueRule>>,
    active_plan: Vec<model::PlannedStep>,
    max_revisions: Option<u32>,
    grounding: Option<&GroundingOverrides>,
) -> Value {
    if robot_id.trim().is_empty() || purpose.trim().is_empty() {
        return json!({
            "success": false,
            "error": "robot_id and purpose must be non-empty",
        });
    }
    let now = chrono::Utc::now().to_rfc3339();
    let mut commitment = IntentCommitment {
        id: next_intent_id(),
        parent_id,
        robot_id,
        purpose,
        assumptions,
        value_invariants: value_invariants.unwrap_or_else(default_value_invariants),
        active_plan,
        status: IntentStatus::Proposed,
        steps_executed: 0,
        revision_count: 0,
        max_revisions: max_revisions.unwrap_or_else(default_max_revisions),
        created_at: now.clone(),
        updated_at: now,
    };

    let report = evaluator::evaluate_commitment(&commitment, grounding);
    commitment.status = report.recommended_status;

    if let Err(err) = store::save_commitment(store, &commitment) {
        return json!({ "success": false, "error": err });
    }
    let _ = store::record_evaluation(store, &report);
    let _ = store::record_revision(
        store,
        &commitment.id,
        IntentStatus::Proposed,
        commitment.status,
        "commit",
        &format!("Initial commitment for purpose: {}", commitment.purpose),
        None,
    );

    json!({
        "success": true,
        "commitment": commitment,
        "evaluation": report,
    })
}

fn handle_evaluate(
    store: &DatabaseStore,
    intent_id: &str,
    grounding: Option<&GroundingOverrides>,
) -> Value {
    let mut commitment = match store::get_commitment(store, intent_id) {
        Ok(Some(item)) => item,
        Ok(None) => {
            return json!({ "success": false, "error": format!("intent '{}' not found", intent_id) })
        }
        Err(err) => return json!({ "success": false, "error": err }),
    };

    let prev = commitment.status;
    let report = evaluator::evaluate_commitment(&commitment, grounding);
    if !prev.is_terminal() && report.recommended_status != prev {
        commitment.status = report.recommended_status;
        commitment.updated_at = chrono::Utc::now().to_rfc3339();
        if let Err(err) = store::save_commitment(store, &commitment) {
            return json!({ "success": false, "error": err });
        }
        let trigger = if !report.violated_invariants.is_empty() {
            "invariant_violated"
        } else if !report.violated_assumptions.is_empty() {
            "assumption_failed"
        } else {
            "grounding_restored"
        };
        let rationale = if !report.violated_invariants.is_empty() {
            report.violated_invariants.join("; ")
        } else if !report.violated_assumptions.is_empty() {
            report.violated_assumptions.join("; ")
        } else {
            "All grounding assumptions and value invariants satisfied".to_string()
        };
        let _ = store::record_revision(
            store,
            &commitment.id,
            prev,
            commitment.status,
            trigger,
            &rationale,
            None,
        );
    }
    let _ = store::record_evaluation(store, &report);

    json!({
        "success": true,
        "commitment": commitment,
        "evaluation": report,
    })
}

fn handle_revise(
    store: &DatabaseStore,
    intent_id: &str,
    rationale: &str,
    active_plan: Option<Vec<model::PlannedStep>>,
    assumptions: Option<Vec<model::Assumption>>,
    grounding: Option<&GroundingOverrides>,
) -> Value {
    if rationale.trim().is_empty() {
        return json!({
            "success": false,
            "error": "revise requires a non-empty rationale explaining why the commitment changed",
        });
    }
    let mut commitment = match store::get_commitment(store, intent_id) {
        Ok(Some(item)) => item,
        Ok(None) => {
            return json!({ "success": false, "error": format!("intent '{}' not found", intent_id) })
        }
        Err(err) => return json!({ "success": false, "error": err }),
    };

    if commitment.status.is_terminal() {
        return json!({
            "success": false,
            "error": format!("cannot revise terminal intent in state '{}'", commitment.status.as_str()),
        });
    }

    let prev = commitment.status;
    if commitment.revision_count >= commitment.max_revisions {
        commitment.status = IntentStatus::Suspended;
        commitment.updated_at = chrono::Utc::now().to_rfc3339();
        let _ = store::save_commitment(store, &commitment);
        let _ = store::record_revision(
            store,
            &commitment.id,
            prev,
            IntentStatus::Suspended,
            "revision_cap_exceeded",
            rationale,
            None,
        );
        return json!({
            "success": false,
            "refused": "revision_cap_exceeded",
            "commitment": commitment,
            "error": format!(
                "anti-thrashing guard: revision_count ({}) reached max_revisions ({})",
                commitment.revision_count, commitment.max_revisions
            ),
        });
    }

    if let Some(plan) = active_plan {
        commitment.active_plan = plan;
    }
    if let Some(new_assumptions) = assumptions {
        commitment.assumptions = new_assumptions;
    }
    commitment.revision_count += 1;
    commitment.updated_at = chrono::Utc::now().to_rfc3339();

    let report = evaluator::evaluate_commitment(&commitment, grounding);
    commitment.status = report.recommended_status;

    if let Err(err) = store::save_commitment(store, &commitment) {
        return json!({ "success": false, "error": err });
    }
    let _ = store::record_evaluation(store, &report);
    let _ = store::record_revision(
        store,
        &commitment.id,
        prev,
        commitment.status,
        "revise",
        rationale,
        Some(&json!({ "revision_count": commitment.revision_count })),
    );

    json!({
        "success": true,
        "commitment": commitment,
        "evaluation": report,
    })
}

fn handle_step(
    store: &DatabaseStore,
    intent_id: &str,
    confirm: bool,
    grounding: Option<&GroundingOverrides>,
) -> Value {
    let mut commitment = match store::get_commitment(store, intent_id) {
        Ok(Some(item)) => item,
        Ok(None) => {
            return json!({ "success": false, "error": format!("intent '{}' not found", intent_id) })
        }
        Err(err) => return json!({ "success": false, "error": err }),
    };

    if commitment.status.is_terminal() {
        return json!({
            "success": false,
            "error": format!("intent '{}' is already {}", intent_id, commitment.status.as_str()),
        });
    }

    // Re-evaluate grounding and Layer 4 invariants before executing any step.
    let prev = commitment.status;
    let report = evaluator::evaluate_commitment(&commitment, grounding);
    if !report.grounding_ok {
        commitment.status = report.recommended_status;
        commitment.updated_at = chrono::Utc::now().to_rfc3339();
        let _ = store::save_commitment(store, &commitment);
        let _ = store::record_evaluation(store, &report);
        let _ = store::record_revision(
            store,
            &commitment.id,
            prev,
            commitment.status,
            "step_blocked",
            &report.recommended_action,
            None,
        );
        return json!({
            "success": false,
            "refused": report.recommended_action,
            "commitment": commitment,
            "evaluation": report,
        });
    }

    let next_idx = commitment.active_plan.iter().position(|s| !s.completed);
    let Some(idx) = next_idx else {
        commitment.status = IntentStatus::Satisfied;
        commitment.updated_at = chrono::Utc::now().to_rfc3339();
        let _ = store::save_commitment(store, &commitment);
        let _ = store::record_revision(
            store,
            &commitment.id,
            prev,
            IntentStatus::Satisfied,
            "plan_complete",
            "All planned steps completed",
            None,
        );
        return json!({
            "success": true,
            "completed": true,
            "commitment": commitment,
        });
    };

    let requires_confirm = commitment
        .value_invariants
        .iter()
        .any(|r| matches!(r, ValueRule::RequireOperatorConfirm));
    let step_kind = commitment.active_plan[idx].kind.clone();
    let step_needs_confirm = matches!(step_kind.as_str(), "hardware_move" | "sim_step");

    if requires_confirm && step_needs_confirm && !confirm {
        return json!({
            "success": false,
            "confirm_required": true,
            "step": commitment.active_plan[idx],
            "note": "Layer 4 RequireOperatorConfirm invariant: pass confirm=true to execute hardware_move or sim_step",
        });
    }

    // Execute step deterministically (dojo2d patrol runs in-process; hardware/sim steps record gated intent).
    let step_result = if step_kind == "dojo_patrol" {
        let p = &commitment.active_plan[idx].params;
        let sx = p["start_x"].as_f64().unwrap_or(1.5) as f32;
        let sy = p["start_y"].as_f64().unwrap_or(3.7) as f32;
        let gx = p["goal_x"].as_f64().unwrap_or(8.0) as f32;
        let gy = p["goal_y"].as_f64().unwrap_or(3.2) as f32;
        let twin = FloorplanTwin::vienna_altbau_seed();
        let path = dojo2d::plan_patrol_path(&twin, &commitment.robot_id, sx, sy, gx, gy);
        if !path.reachable {
            commitment.status = IntentStatus::Revising;
            commitment.updated_at = chrono::Utc::now().to_rfc3339();
            let _ = store::save_commitment(store, &commitment);
            let _ = store::record_revision(
                store,
                &commitment.id,
                prev,
                IntentStatus::Revising,
                "dojo_path_unreachable",
                "A* patrol step unreachable; revision required",
                None,
            );
            return json!({
                "success": false,
                "refused": "dojo_path_unreachable",
                "commitment": commitment,
            });
        }
        json!({
            "mode": "dojo2d_patrol",
            "reachable": path.reachable,
            "waypoints": path.waypoints.len(),
            "total_distance_m": path.total_distance_m,
            "estimated_seconds": path.estimated_seconds,
            "battery_cost_pct": path.battery_cost_pct,
        })
    } else {
        json!({
            "mode": step_kind,
            "confirm": confirm,
            "executed": true,
        })
    };

    commitment.active_plan[idx].completed = true;
    commitment.steps_executed += 1;
    let all_done = commitment.active_plan.iter().all(|s| s.completed);
    let new_status = if all_done {
        IntentStatus::Satisfied
    } else {
        IntentStatus::Committed
    };
    commitment.status = new_status;
    commitment.updated_at = chrono::Utc::now().to_rfc3339();

    if let Err(err) = store::save_commitment(store, &commitment) {
        return json!({ "success": false, "error": err });
    }
    if all_done {
        let _ = store::record_revision(
            store,
            &commitment.id,
            prev,
            IntentStatus::Satisfied,
            "plan_complete",
            "Final planned step completed",
            None,
        );
    }

    json!({
        "success": true,
        "step_index": idx,
        "step_result": step_result,
        "commitment": commitment,
    })
}

fn handle_status_change(
    store: &DatabaseStore,
    intent_id: &str,
    target: IntentStatus,
    trigger: &str,
    reason: &str,
) -> Value {
    let mut commitment = match store::get_commitment(store, intent_id) {
        Ok(Some(item)) => item,
        Ok(None) => {
            return json!({ "success": false, "error": format!("intent '{}' not found", intent_id) })
        }
        Err(err) => return json!({ "success": false, "error": err }),
    };
    let prev = commitment.status;
    commitment.status = target;
    commitment.updated_at = chrono::Utc::now().to_rfc3339();
    if let Err(err) = store::save_commitment(store, &commitment) {
        return json!({ "success": false, "error": err });
    }
    let _ = store::record_revision(store, &commitment.id, prev, target, trigger, reason, None);
    json!({
        "success": true,
        "commitment": commitment,
    })
}
