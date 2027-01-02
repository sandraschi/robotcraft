//! Studio CAD tab panel for OpenSCAD + BOSL2 parametric parts.

use databasecraft_store::DatabaseStore;
use egui::Color32;
use robotcraft_core::{dispatch, Command};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::runtime::Runtime;

#[derive(Default)]
pub struct ScadUiState {
    pub status: Option<Value>,
    pub parts: Option<Value>,
    pub selected_source: String,
    pub selected_format: String,
    pub param_overrides: BTreeMap<String, String>,
    pub confirm_write: bool,
    pub last_result: Option<Value>,
    pub initialized: bool,
}

impl ScadUiState {
    pub fn refresh(&mut self, runtime: &Arc<Runtime>, store: &Arc<DatabaseStore>) {
        self.status = Some(runtime.block_on(dispatch(Command::ScadStatus, store)));
        self.parts = Some(
            runtime.block_on(dispatch(Command::ScadList { robot_id: None }, store)),
        );
        if self.selected_format.is_empty() {
            self.selected_format = "stl".to_string();
        }
        if self.selected_source.is_empty() {
            if let Some(first) = self
                .parts
                .as_ref()
                .and_then(|v| v["parts"].as_array())
                .and_then(|arr| arr.first())
                .and_then(|p| p["rel_path"].as_str())
            {
                self.select_part(first.to_string());
            }
        }
        self.initialized = true;
    }

    fn select_part(&mut self, rel_path: String) {
        self.selected_source = rel_path.clone();
        self.param_overrides.clear();
        if let Some(parts) = self.parts.as_ref().and_then(|v| v["parts"].as_array()) {
            if let Some(part) = parts
                .iter()
                .find(|p| p["rel_path"].as_str() == Some(rel_path.as_str()))
            {
                if let Some(params) = part["params"].as_array() {
                    for p in params {
                        if let (Some(k), Some(v)) =
                            (p["name"].as_str(), p["default_value"].as_str())
                        {
                            self.param_overrides.insert(k.to_string(), v.to_string());
                        }
                    }
                }
            }
        }
    }

    pub fn draw(
        &mut self,
        ui: &mut egui::Ui,
        runtime: &Arc<Runtime>,
        store: &Arc<DatabaseStore>,
    ) {
        if !self.initialized {
            self.refresh(runtime, store);
        }

        let green = Color32::from_rgb(52, 211, 153);
        let amber = Color32::from_rgb(245, 158, 11);
        let cyan = Color32::from_rgb(56, 189, 248);

        ui.add_space(10.0);
        ui.separator();
        ui.horizontal(|ui| {
            ui.heading("OpenSCAD + BOSL2 Parametric CAD");
            if ui.button("Refresh Toolchain & Parts").clicked() {
                self.refresh(runtime, store);
            }
        });

        if let Some(ref st) = self.status {
            let ready = st["toolchain"]["ready"].as_bool().unwrap_or(false);
            let scad_ver = st["toolchain"]["openscad_version"]
                .as_str()
                .unwrap_or("not found");
            let bosl2_found = st["toolchain"]["bosl2"]["found"].as_bool().unwrap_or(false);
            let parts_n = st["scad_parts_count"].as_u64().unwrap_or(0);
            let bosl2_n = st["bosl2_parts_count"].as_u64().unwrap_or(0);

            ui.group(|ui| {
                ui.horizontal(|ui| {
                    if ready {
                        ui.colored_label(green, "READY");
                    } else {
                        ui.colored_label(amber, "SETUP NEEDED");
                    }
                    ui.label(format!(
                        "OpenSCAD: {scad_ver} | BOSL2: {} | Parts: {parts_n} ({bosl2_n} BOSL2)",
                        if bosl2_found { "installed" } else { "missing" }
                    ));
                });
                if let Some(note) = st["note"].as_str() {
                    ui.small(note);
                }
            });
        }

        ui.add_space(6.0);
        let part_list: Vec<(String, String, bool, String)> = self
            .parts
            .as_ref()
            .and_then(|v| v["parts"].as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|p| {
                        let rel = p["rel_path"].as_str()?.to_string();
                        let name = p["name"].as_str().unwrap_or(&rel).to_string();
                        let bosl2 = p["uses_bosl2"].as_bool().unwrap_or(false);
                        let desc = p["description"].as_str().unwrap_or("").to_string();
                        Some((rel, name, bosl2, desc))
                    })
                    .collect()
            })
            .unwrap_or_default();

        if part_list.is_empty() {
            ui.label("No .scad files discovered under assets/.");
            return;
        }

        ui.horizontal_wrapped(|ui| {
            for (rel, name, bosl2, _desc) in &part_list {
                let label = if *bosl2 {
                    format!("{name} [BOSL2]")
                } else {
                    name.clone()
                };
                if ui
                    .selectable_label(self.selected_source == *rel, label)
                    .clicked()
                {
                    self.select_part(rel.clone());
                }
            }
        });

        if let Some((_, _, _, desc)) = part_list.iter().find(|(r, _, _, _)| *r == self.selected_source) {
            if !desc.is_empty() {
                ui.colored_label(cyan, desc);
            }
        }

        if !self.selected_source.is_empty() {
            ui.add_space(6.0);
            ui.group(|ui| {
                ui.label(format!("Source: {}", self.selected_source));
                ui.horizontal(|ui| {
                    ui.label("Format:");
                    for fmt in ["stl", "3mf", "png", "dxf", "svg"] {
                        ui.selectable_value(&mut self.selected_format, fmt.to_string(), fmt);
                    }
                });

                if !self.param_overrides.is_empty() {
                    egui::CollapsingHeader::new(format!(
                        "Parameters ({})",
                        self.param_overrides.len()
                    ))
                    .default_open(false)
                    .show(ui, |ui| {
                        let keys: Vec<String> = self.param_overrides.keys().cloned().collect();
                        for key in keys {
                            if let Some(val) = self.param_overrides.get_mut(&key) {
                                ui.horizontal(|ui| {
                                    ui.monospace(&key);
                                    ui.text_edit_singleline(val);
                                });
                            }
                        }
                    });
                }

                ui.horizontal(|ui| {
                    if ui.button("Check Syntax (CSG)").clicked() {
                        let res = runtime.block_on(dispatch(
                            Command::ScadCheck {
                                source: self.selected_source.clone(),
                                params: self.param_overrides.clone(),
                            },
                            store,
                        ));
                        self.last_result = Some(res);
                    }
                    if ui.button("Dry-Run Plan").clicked() {
                        let res = runtime.block_on(dispatch(
                            Command::ScadRender {
                                source: self.selected_source.clone(),
                                output: None,
                                format: Some(self.selected_format.clone()),
                                params: self.param_overrides.clone(),
                                confirm: false,
                            },
                            store,
                        ));
                        self.last_result = Some(res);
                    }
                    ui.checkbox(&mut self.confirm_write, "Confirm write");
                    if ui
                        .add_enabled(self.confirm_write, egui::Button::new("Render Output"))
                        .clicked()
                    {
                        let res = runtime.block_on(dispatch(
                            Command::ScadRender {
                                source: self.selected_source.clone(),
                                output: None,
                                format: Some(self.selected_format.clone()),
                                params: self.param_overrides.clone(),
                                confirm: true,
                            },
                            store,
                        ));
                        self.last_result = Some(res);
                    }
                });
            });
        }

        if let Some(ref res) = self.last_result {
            ui.add_space(6.0);
            ui.group(|ui| {
                ui.monospace(serde_json::to_string_pretty(res).unwrap_or_default());
            });
        }
    }
}
