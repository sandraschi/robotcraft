//! IDEAI (Intent-Driven Embodied AI) Commitments workspace in RobotCraft Studio.
//!
//! Displays explicit, revisable robot commitments from `robotcraft.db`, lets the
//! operator commit new purposes, evaluate grounding/value invariants, execute
//! confirm-gated steps, revise plans with rationale, and inspect revision history.

use crate::RobotCraftGui;
use eframe::egui::{self, Color32, RichText};
use robotcraft_core::intent::model::{
    Assumption, IntentAction, IntentCommitment, IntentRevision, IntentStatus, PlannedStep,
};
use robotcraft_core::{dispatch, Command};
use serde_json::json;

pub struct IntentUiState {
    pub commitments: Vec<IntentCommitment>,
    pub selected_id: Option<String>,
    pub revisions: Vec<IntentRevision>,
    pub new_purpose: String,
    pub new_step_label: String,
    pub revise_rationale: String,
    pub confirm_step: bool,
    pub last_message: String,
    pub loaded: bool,
}

impl Default for IntentUiState {
    fn default() -> Self {
        Self {
            commitments: Vec::new(),
            selected_id: None,
            revisions: Vec::new(),
            new_purpose: "Patrol Vienna Altbau hallway to balcony".to_string(),
            new_step_label: "Plan & run 2D dojo patrol (1.5, 3.7) -> (8.0, 3.2)".to_string(),
            revise_rationale: String::new(),
            confirm_step: false,
            last_message: String::new(),
            loaded: false,
        }
    }
}

fn status_badge(status: IntentStatus) -> (&'static str, Color32) {
    match status {
        IntentStatus::Proposed => ("PROPOSED", Color32::from_rgb(160, 175, 200)),
        IntentStatus::Committed => ("COMMITTED", Color32::from_rgb(70, 210, 130)),
        IntentStatus::Revising => ("REVISING", Color32::from_rgb(245, 190, 65)),
        IntentStatus::Suspended => ("SUSPENDED", Color32::from_rgb(235, 145, 55)),
        IntentStatus::BlockedByValue => ("BLOCKED (VALUE)", Color32::from_rgb(235, 75, 75)),
        IntentStatus::Satisfied => ("SATISFIED", Color32::from_rgb(90, 190, 245)),
        IntentStatus::Abandoned => ("ABANDONED", Color32::from_rgb(140, 140, 150)),
    }
}

fn refresh(app: &mut RobotCraftGui) {
    let res = app.runtime.block_on(dispatch(
        Command::Intent {
            action: IntentAction::List {
                status: None,
                robot_id: None,
            },
        },
        &app.store,
    ));
    if let Ok(items) = serde_json::from_value::<Vec<IntentCommitment>>(res["commitments"].clone()) {
        app.intent_ui.commitments = items;
    }
    if let Some(id) = app.intent_ui.selected_id.clone() {
        let hist = app.runtime.block_on(dispatch(
            Command::Intent {
                action: IntentAction::History {
                    intent_id: id,
                    limit: Some(25),
                },
            },
            &app.store,
        ));
        if let Ok(revs) = serde_json::from_value::<Vec<IntentRevision>>(hist["revisions"].clone()) {
            app.intent_ui.revisions = revs;
        }
    }
    app.intent_ui.loaded = true;
}

pub fn render(app: &mut RobotCraftGui, ui: &mut egui::Ui) {
    if !app.intent_ui.loaded {
        refresh(app);
    }

    ui.heading("IDEAI Intent & Commitments");
    ui.label("Explicit, revisable, value-constrained commitments stored in robotcraft.db.");
    ui.separator();

    ui.horizontal(|ui| {
        if ui.button("Refresh").clicked() {
            refresh(app);
        }
        if !app.intent_ui.last_message.is_empty() {
            ui.label(
                RichText::new(&app.intent_ui.last_message).color(Color32::from_rgb(120, 210, 240)),
            );
        }
    });

    ui.add_space(6.0);

    // Commit new intent form
    ui.group(|ui| {
        ui.strong(format!("New Commitment (Robot: {})", app.selected_robot));
        ui.horizontal(|ui| {
            ui.label("Purpose (Why):");
            ui.text_edit_singleline(&mut app.intent_ui.new_purpose);
        });
        ui.horizontal(|ui| {
            ui.label("Initial Dojo Step:");
            ui.text_edit_singleline(&mut app.intent_ui.new_step_label);
        });
        if ui.button("Commit Intent (with Dojo Grounding)").clicked() {
            let step = PlannedStep {
                id: "step-1".to_string(),
                label: app.intent_ui.new_step_label.clone(),
                kind: "dojo_patrol".to_string(),
                params: json!({
                    "start_x": app.dojo_robot_x,
                    "start_y": app.dojo_robot_y,
                    "goal_x": app.dojo_goal_x,
                    "goal_y": app.dojo_goal_y,
                }),
                completed: false,
            };
            let res = app.runtime.block_on(dispatch(
                Command::Intent {
                    action: IntentAction::Commit {
                        robot_id: app.selected_robot.clone(),
                        purpose: app.intent_ui.new_purpose.clone(),
                        parent_id: None,
                        assumptions: vec![
                            Assumption::DoorwayClearanceOk { min_margin_m: 0.05 },
                            Assumption::PathReachable {
                                start: [app.dojo_robot_x, app.dojo_robot_y],
                                goal: [app.dojo_goal_x, app.dojo_goal_y],
                            },
                        ],
                        value_invariants: None,
                        active_plan: vec![step],
                        max_revisions: None,
                        grounding: None,
                    },
                },
                &app.store,
            ));
            if let Some(id) = res["commitment"]["id"].as_str() {
                app.intent_ui.selected_id = Some(id.to_string());
                app.intent_ui.last_message = format!(
                    "Committed {id} -> {}",
                    res["commitment"]["status"].as_str().unwrap_or("unknown")
                );
            } else {
                app.intent_ui.last_message =
                    res["error"].as_str().unwrap_or("Commit failed").to_string();
            }
            refresh(app);
        }
    });

    ui.add_space(8.0);

    // Split view: left = commitment list, right = selected details & history
    ui.columns(2, |cols| {
        cols[0].strong(format!("Commitments ({})", app.intent_ui.commitments.len()));
        egui::ScrollArea::vertical()
            .id_salt("intent_list_scroll")
            .max_height(360.0)
            .show(&mut cols[0], |ui| {
                let mut clicked_id: Option<String> = None;
                for item in &app.intent_ui.commitments {
                    let (badge, color) = status_badge(item.status);
                    let selected = app.intent_ui.selected_id.as_deref() == Some(item.id.as_str());
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(badge).color(color).strong());
                            if ui.selectable_label(selected, &item.id).clicked() {
                                clicked_id = Some(item.id.clone());
                            }
                        });
                        ui.label(format!("[{}] {}", item.robot_id, item.purpose));
                        ui.small(format!(
                            "Steps: {}/{} | Revisions: {}/{}",
                            item.steps_executed,
                            item.active_plan.len(),
                            item.revision_count,
                            item.max_revisions
                        ));
                    });
                }
                if let Some(id) = clicked_id {
                    app.intent_ui.selected_id = Some(id);
                    refresh(app);
                }
            });

        cols[1].strong("Selected Commitment");
        let selected = app
            .intent_ui
            .selected_id
            .as_deref()
            .and_then(|id| app.intent_ui.commitments.iter().find(|c| c.id == id))
            .cloned();

        if let Some(item) = selected {
            let (badge, color) = status_badge(item.status);
            cols[1].horizontal(|ui| {
                ui.label(RichText::new(badge).color(color).strong());
                ui.label(RichText::new(&item.id).monospace());
            });
            cols[1].label(format!("Robot: {}", item.robot_id));
            cols[1].label(format!("Purpose: {}", item.purpose));

            cols[1].add_space(4.0);
            cols[1].horizontal(|ui| {
                if ui.button("Evaluate").clicked() {
                    let res = app.runtime.block_on(dispatch(
                        Command::Intent {
                            action: IntentAction::Evaluate {
                                intent_id: item.id.clone(),
                                grounding: None,
                            },
                        },
                        &app.store,
                    ));
                    app.intent_ui.last_message = format!(
                        "Evaluated: {}",
                        res["evaluation"]["recommended_action"]
                            .as_str()
                            .unwrap_or("done")
                    );
                    refresh(app);
                }
                ui.checkbox(&mut app.intent_ui.confirm_step, "Confirm");
                if ui.button("Execute Next Step").clicked() {
                    let res = app.runtime.block_on(dispatch(
                        Command::Intent {
                            action: IntentAction::Step {
                                intent_id: item.id.clone(),
                                confirm: app.intent_ui.confirm_step,
                                grounding: None,
                            },
                        },
                        &app.store,
                    ));
                    app.intent_ui.last_message = if res["success"].as_bool() == Some(true) {
                        "Step executed".to_string()
                    } else {
                        res["note"]
                            .as_str()
                            .or_else(|| res["refused"].as_str())
                            .or_else(|| res["error"].as_str())
                            .unwrap_or("Step blocked")
                            .to_string()
                    };
                    refresh(app);
                }
                if ui.button("Suspend").clicked() {
                    let _ = app.runtime.block_on(dispatch(
                        Command::Intent {
                            action: IntentAction::Suspend {
                                intent_id: item.id.clone(),
                                reason: "Studio operator pause".to_string(),
                            },
                        },
                        &app.store,
                    ));
                    app.intent_ui.last_message = format!("Suspended {}", item.id);
                    refresh(app);
                }
                if ui.button("Abandon").clicked() {
                    let _ = app.runtime.block_on(dispatch(
                        Command::Intent {
                            action: IntentAction::Abandon {
                                intent_id: item.id.clone(),
                                reason: "Studio operator abandon".to_string(),
                            },
                        },
                        &app.store,
                    ));
                    app.intent_ui.last_message = format!("Abandoned {}", item.id);
                    refresh(app);
                }
            });

            cols[1].add_space(4.0);
            cols[1].horizontal(|ui| {
                ui.label("Revise rationale:");
                ui.text_edit_singleline(&mut app.intent_ui.revise_rationale);
                if ui.button("Revise").clicked() {
                    let res = app.runtime.block_on(dispatch(
                        Command::Intent {
                            action: IntentAction::Revise {
                                intent_id: item.id.clone(),
                                rationale: app.intent_ui.revise_rationale.clone(),
                                active_plan: None,
                                assumptions: None,
                                grounding: None,
                            },
                        },
                        &app.store,
                    ));
                    app.intent_ui.last_message = if res["success"].as_bool() == Some(true) {
                        "Revision recorded".to_string()
                    } else {
                        res["error"]
                            .as_str()
                            .unwrap_or("Revision refused")
                            .to_string()
                    };
                    refresh(app);
                }
            });

            cols[1].add_space(6.0);
            cols[1].strong("Revision Timeline");
            egui::ScrollArea::vertical()
                .id_salt("intent_rev_scroll")
                .max_height(180.0)
                .show(&mut cols[1], |ui| {
                    for rev in &app.intent_ui.revisions {
                        ui.small(format!(
                            "{} | {} -> {} [{}] ({}): {}",
                            rev.ts,
                            rev.from_status,
                            rev.to_status,
                            rev.trigger,
                            rev.surface,
                            rev.rationale
                        ));
                    }
                });
        } else {
            cols[1].label("Select a commitment on the left to inspect or act on it.");
        }
    });
}
