//! RobotCraft Native Desktop Studio.
//!
//! Visual robotics workstation with 3D joint telemetry, virtual tele-op stick,
//! kinematics reachability analyzer, and hardware kill switches.
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(clippy::unimplemented)]
#![deny(clippy::todo)]

mod dojo_ui;
mod fleet_ui;
mod help_ui;
mod intent_ui;
mod markdown;
mod mesh_view;
mod preview;
mod scad_ui;

use databasecraft_store::DatabaseStore;
use eframe::egui::{self, Color32, Vec2};
use help_ui::HelpTab;
use robotcraft_core::{dispatch, Command, APP_VERSION, CONTROL_PORT};

pub(crate) const BUILD_UTC: &str = env!("ROBOTCRAFT_BUILD_UTC");
pub(crate) const GIT_SHA: &str = env!("ROBOTCRAFT_GIT_SHA");
pub(crate) const RELEASE_NOTES: &str = include_str!("../../../CHANGELOG_LATEST.md");
use serde_json::Value;
use std::sync::Arc;
use tokio::runtime::Runtime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveWorkspace {
    Dashboard,
    ThreeJsViewer,
    ApartmentDojo2D,
    AiWorkflows,
    CadPlans,
    TeleopControl,
    KinematicsStudio,
    FleetStatus,
    YahboomDeck,
    VlaStudio,
    IntentStudio,
}

pub struct RobotCraftGui {
    pub store: Arc<DatabaseStore>,
    pub runtime: Arc<Runtime>,
    pub locale: robotcraft_core::i18n::AppLocale,
    pub active_workspace: ActiveWorkspace,
    pub selected_robot: String,
    pub linear_x: f32,
    pub linear_y: f32,
    pub angular_z: f32,
    pub target_x: f32,
    pub target_y: f32,
    pub target_z: f32,
    pub telemetry_data: Option<Value>,
    pub model_data: Option<Value>,
    pub cad_plan_data: Option<Value>,
    pub workflow_result: Option<Value>,
    pub reachability_result: Option<Value>,
    pub status_message: String,
    pub is_dark_theme: bool,
    pub is_authenticated: bool,
    pub auth_username: String,
    pub auth_password_input: String,
    pub show_auth_modal: bool,
    pub show_help_center: bool,
    pub help_tab: HelpTab,
    pub selected_skill_idx: usize,
    pub selected_doc_idx: usize,
    pub show_command_palette: bool,
    pub command_palette_query: String,
    pub show_shortcuts_dialog: bool,
    pub shortcuts_filter: String,
    pub show_ai_chat_dock: bool,
    pub ai_chat_input: String,
    pub ai_chat_history: Vec<(String, String)>,
    pub virtual_x: f32,
    pub virtual_y: f32,
    pub virtual_yaw: f32,
    pub viewer_yaw: f32,
    pub viewer_pitch: f32,
    pub viewer_zoom: f32,
    pub viewer_auto_rotate: bool,
    pub viewer_show_wireframe: bool,
    pub teleop_confirm: bool,
    pub peer_snapshot: Option<Value>,
    pub yahboom_result: Option<Value>,
    pub vla_snapshot: Option<Value>,
    pub vla_result: Option<Value>,
    pub vla_task_hint: String,
    pub urdf_pose: Option<Value>,
    pub urdf_joint_values: Vec<(String, f32)>,
    pub isaac_scene: String,
    pub isaac_confirm: bool,
    pub isaac_result: Option<Value>,
    pub dojo_robot_x: f32,
    pub dojo_robot_y: f32,
    pub dojo_robot_yaw: f32,
    pub dojo_goal_x: f32,
    pub dojo_goal_y: f32,
    pub dojo_lidar_rays: usize,
    /// Live USB YDLIDAR source for the 2D Dojo (direct Rust driver, no peer).
    pub dojo_lidar_live: bool,
    pub dojo_lidar_rx: Option<std::sync::mpsc::Receiver<robotcraft_core::lidar::LidarLiveMsg>>,
    pub dojo_lidar_frame: Option<robotcraft_core::lidar::LiveFrame>,
    pub dojo_lidar_status: String,
    pub dojo_lidar_error: String,
    pub fleet: fleet_ui::FleetState,
    pub intent_ui: intent_ui::IntentUiState,
    pub scad_ui: scad_ui::ScadUiState,
    /// Robot the current `urdf_pose` belongs to.
    pub urdf_robot: String,
    pub urdf_model: Option<robotcraft_core::urdf::ParsedUrdf>,
    pub preview: Option<preview::Preview>,
}

impl RobotCraftGui {
    pub fn new(store: Arc<DatabaseStore>, runtime: Arc<Runtime>) -> Self {
        let mut app = Self {
            store,
            runtime,
            locale: robotcraft_core::i18n::AppLocale::default(),
            active_workspace: ActiveWorkspace::ThreeJsViewer,
            selected_robot: "saschibot".to_string(),
            linear_x: 0.0,
            linear_y: 0.0,
            angular_z: 0.0,
            target_x: 0.40,
            target_y: 0.20,
            target_z: 0.35,
            telemetry_data: None,
            model_data: None,
            cad_plan_data: None,
            workflow_result: None,
            reachability_result: None,
            status_message: format!(
                "RobotCraft v{APP_VERSION} [Control Port {CONTROL_PORT} Active]"
            ),
            is_dark_theme: true,
            is_authenticated: false,
            auth_username: "teleoperator".to_string(),
            auth_password_input: String::new(),
            show_auth_modal: false,
            show_help_center: false,
            help_tab: HelpTab::GetStarted,
            selected_skill_idx: 0,
            selected_doc_idx: 0,
            show_command_palette: false,
            command_palette_query: String::new(),
            show_shortcuts_dialog: false,
            shortcuts_filter: String::new(),
            show_ai_chat_dock: false,
            ai_chat_input: String::new(),
            ai_chat_history: vec![(
                "RobotCraft".to_string(),
                "Local-first assistant ready. Ask about `status`, `peers`, `robots`, `urdf`, `safety`, or `skills`.".to_string(),
            )],
            virtual_x: 0.0,
            virtual_y: 0.0,
            virtual_yaw: 0.0,
            viewer_yaw: 0.75,
            viewer_pitch: 0.45,
            viewer_zoom: 1.0,
            viewer_auto_rotate: false,
            viewer_show_wireframe: false,
            teleop_confirm: false,
            peer_snapshot: None,
            yahboom_result: None,
            vla_snapshot: None,
            vla_result: None,
            vla_task_hint: "drive to the doorway and stop".to_string(),
            urdf_pose: None,
            urdf_joint_values: Vec::new(),
            isaac_scene: String::new(),
            isaac_confirm: false,
            isaac_result: None,
            dojo_robot_x: 1.5,
            dojo_robot_y: 3.7,
            dojo_robot_yaw: 0.0,
            dojo_goal_x: 8.0,
            dojo_goal_y: 3.2,
            dojo_lidar_rays: 72,
            dojo_lidar_live: false,
            dojo_lidar_rx: None,
            dojo_lidar_frame: None,
            dojo_lidar_status: String::new(),
            dojo_lidar_error: String::new(),
            fleet: fleet_ui::FleetState::default(),
            intent_ui: intent_ui::IntentUiState::default(),
            scad_ui: scad_ui::ScadUiState::default(),
            urdf_robot: String::new(),
            urdf_model: None,
            preview: None,
        };
        app.fetch_telemetry();
        app.fetch_model();
        app.fetch_cad();
        app
    }

    pub fn fetch_cad(&mut self) {
        let id = self.selected_robot.clone();
        let res = self.runtime.block_on(dispatch(
            Command::GetRobotCadPlan { robot_id: id },
            &self.store,
        ));
        self.cad_plan_data = Some(res);
    }

    pub fn trigger_ai_workflow(&mut self, wf_type: &str) {
        let id = self.selected_robot.clone();
        let res = self.runtime.block_on(dispatch(
            Command::RunAiBehaviorWorkflow {
                robot_id: id.clone(),
                workflow_type: wf_type.to_string(),
            },
            &self.store,
        ));
        self.workflow_result = Some(res);
        self.status_message =
            format!("Canned workflow '{wf_type}' for {id}: keyframes only, nothing sent to a robot or simulator");

        match wf_type {
            "explore_and_map" => {
                self.virtual_x += 0.4;
                self.virtual_y += 0.2;
                self.virtual_yaw += 0.5;
            }
            "wave_and_greet" => {
                self.virtual_yaw = 0.0;
            }
            "stand_and_balance" => {
                self.virtual_x = 0.0;
                self.virtual_y = 0.0;
            }
            _ => {}
        }
    }

    pub fn fetch_telemetry(&mut self) {
        let id = self.selected_robot.clone();
        let res = self.runtime.block_on(dispatch(
            Command::GetTelemetry { robot_id: id },
            &self.store,
        ));
        self.telemetry_data = Some(res);
    }

    pub fn fetch_model(&mut self) {
        let res = self
            .runtime
            .block_on(dispatch(Command::GetRobotModel, &self.store));
        self.model_data = Some(res);
    }

    pub fn send_teleop(&mut self) {
        let lx = self.linear_x;
        let ly = self.linear_y;
        let az = self.angular_z;
        let robot_id = self.selected_robot.clone();
        let confirm = self.teleop_confirm;
        let res = self.runtime.block_on(dispatch(
            Command::TeleopTwist {
                linear_x: lx,
                linear_y: ly,
                angular_z: az,
                robot_id,
                confirm,
            },
            &self.store,
        ));
        self.yahboom_result = Some(res.clone());
        if res
            .get("confirm_required")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            self.status_message =
                "Yahboom did not move. Tick confirm, then dispatch again.".to_string();
        } else if res
            .get("simulated")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            self.status_message =
                format!("Simulated twist [{lx:.2}, {ly:.2}, {az:.2}] (no hardware peer)");
        } else if res
            .get("success")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            self.status_message = format!(
                "Twist [{lx:.2}, {ly:.2}, {az:.2}] accepted by {}",
                res["source"].as_str().unwrap_or("studio")
            );
        } else {
            self.status_message = res["error"]
                .as_str()
                .unwrap_or("teleop rejected")
                .to_string();
        }
    }

    pub fn fetch_peers(&mut self) {
        let res = self
            .runtime
            .block_on(dispatch(Command::ProbePeers, &self.store));
        self.peer_snapshot = Some(res);
        self.status_message = "Probed yahboom-mcp and vla-mcp".to_string();
    }

    pub fn yahboom_op(&mut self, operation: &str, confirm: bool) {
        let res = self.runtime.block_on(dispatch(
            Command::YahboomCall {
                operation: operation.to_string(),
                param1: None,
                confirm,
            },
            &self.store,
        ));
        if res
            .get("confirm_required")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            self.status_message =
                format!("{operation} held. Confirm is required before the base moves.");
        } else if res
            .get("success")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            self.status_message = format!("yahboom-mcp {operation} ok");
        } else {
            self.status_message = res["error"]
                .as_str()
                .unwrap_or("yahboom-mcp call failed")
                .to_string();
        }
        self.yahboom_result = Some(res);
        self.fetch_telemetry();
    }

    pub fn fetch_vla(&mut self) {
        let res = self
            .runtime
            .block_on(dispatch(Command::VlaSnapshot, &self.store));
        let reachable = res
            .get("reachable")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        self.status_message = if reachable {
            "vla-mcp snapshot loaded".to_string()
        } else {
            "vla-mcp is not reachable on :11024".to_string()
        };
        self.vla_snapshot = Some(res);
    }

    /// File dialog, then store the choice in the user settings so the next start finds it.
    pub fn choose_urdf_file(&mut self) {
        let picked = rfd::FileDialog::new()
            .add_filter("URDF", &["urdf", "xml"])
            .set_title("Open URDF")
            .pick_file();
        let Some(path) = picked else {
            return;
        };
        let mut settings = robotcraft_core::settings::load();
        settings.nori_urdf = Some(path.clone());
        match robotcraft_core::settings::save(&settings) {
            Ok(saved) => {
                self.urdf_joint_values.clear();
                self.reload_urdf();
                if self.urdf_pose.is_some() {
                    self.status_message =
                        format!("{} (saved to {})", self.status_message, saved.display());
                }
            }
            Err(err) => {
                self.status_message = format!("URDF {} not saved: {err}", path.display());
            }
        }
    }

    /// Re-pose the loaded model after a slider change without re-reading the URDF and its
    /// meshes. Falls back to a full reload when nothing is loaded.
    pub fn repose_urdf(&mut self) {
        let Some(model) = self.urdf_model.as_ref() else {
            self.reload_urdf();
            return;
        };
        let links = robotcraft_core::urdf::pose_links(model, &self.urdf_joint_values);
        let joints = robotcraft_core::urdf::movable_joints(model, &self.urdf_joint_values);
        if let Some(obj) = self.urdf_pose.as_mut().and_then(|p| p.as_object_mut()) {
            obj.insert(
                "links".to_string(),
                serde_json::to_value(links).unwrap_or(Value::Null),
            );
            obj.insert(
                "joints".to_string(),
                serde_json::to_value(joints).unwrap_or(Value::Null),
            );
        }
    }

    pub fn reload_urdf(&mut self) {
        let joints = self.urdf_joint_values.clone();
        let path = preview::urdf_path_for(&self.selected_robot)
            .unwrap_or("")
            .to_string();
        let res = self
            .runtime
            .block_on(dispatch(Command::UrdfPose { path, joints }, &self.store));
        self.urdf_robot = self.selected_robot.clone();
        self.urdf_model = preview::load_model(&self.selected_robot);
        if res
            .get("success")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            if self.urdf_joint_values.is_empty() {
                if let Some(rows) = res.get("joints").and_then(|v| v.as_array()) {
                    self.urdf_joint_values = rows
                        .iter()
                        .filter_map(|row| {
                            let name = row.get("name")?.as_str()?.to_string();
                            let value = row.get("value")?.as_f64()? as f32;
                            Some((name, value))
                        })
                        .collect();
                }
            }
            let count = res.get("link_count").and_then(|v| v.as_u64()).unwrap_or(0);
            let robot = res.get("robot").and_then(|v| v.as_str()).unwrap_or("urdf");
            self.status_message = format!("URDF {robot}: {count} links");
            self.urdf_pose = Some(res);
        } else {
            self.urdf_pose = None;
            self.status_message = res
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("URDF load failed")
                .to_string();
        }
    }

    pub fn fetch_isaac(&mut self) {
        let res = self
            .runtime
            .block_on(dispatch(Command::IsaacSnapshot, &self.store));
        let reachable = res
            .get("reachable")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        self.status_message = if reachable {
            "isaac-mcp snapshot loaded".to_string()
        } else {
            "isaac-mcp is not reachable on :11049".to_string()
        };
        self.isaac_result = Some(res);
    }

    pub fn start_isaac(&mut self) {
        let scene_name = self.isaac_scene.clone();
        let confirm = self.isaac_confirm;
        let res = self.runtime.block_on(dispatch(
            Command::IsaacStart {
                scene_name,
                confirm,
            },
            &self.store,
        ));
        self.status_message = if res
            .get("confirm_required")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            "Isaac job held. Tick confirm before start.".to_string()
        } else if res
            .get("success")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            "Isaac job accepted".to_string()
        } else {
            res.get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("Isaac start failed")
                .to_string()
        };
        self.isaac_result = Some(res);
    }

    pub fn vla_prepare(&mut self, tool: &str, operation: &str) {
        let hint = self.vla_task_hint.clone();
        let res = self.runtime.block_on(dispatch(
            Command::VlaCall {
                tool: tool.to_string(),
                operation: operation.to_string(),
                task_hint: Some(hint),
                target: Some("raspbot".to_string()),
                model_key: None,
                confirm: false,
            },
            &self.store,
        ));
        self.status_message = if res
            .get("success")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            format!("{tool} {operation} returned")
        } else {
            res["error"]
                .as_str()
                .unwrap_or("vla-mcp call failed")
                .to_string()
        };
        self.vla_result = Some(res);
    }

    pub fn validate_reachability(&mut self) {
        let x = self.target_x;
        let y = self.target_y;
        let z = self.target_z;
        let res = self
            .runtime
            .block_on(dispatch(Command::ValidatePose { x, y, z }, &self.store));
        self.reachability_result = Some(res);
    }

    pub fn trigger_estop(&mut self) {
        let res = self.runtime.block_on(dispatch(
            Command::EmergencyStop {
                reason: "GUI E-Stop Button Activated".to_string(),
            },
            &self.store,
        ));
        self.linear_x = 0.0;
        self.angular_z = 0.0;
        self.status_message = estop_status_message(&res);
        self.telemetry_data = Some(res);
    }
}

fn project_3d_point(
    p: [f32; 3],
    yaw: f32,
    pitch: f32,
    zoom: f32,
    center: egui::Pos2,
) -> egui::Pos2 {
    mesh_view::project(p, yaw, pitch, zoom, center).0
}

#[allow(clippy::too_many_arguments)]
fn draw_3d_box(
    painter: &egui::Painter,
    center: [f32; 3],
    size: [f32; 3],
    fill_color: Color32,
    stroke_color: Color32,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    viewport_center: egui::Pos2,
    wireframe_only: bool,
) {
    let hx = size[0] * 0.5;
    let hy = size[1] * 0.5;
    let hz = size[2] * 0.5;

    let corners = [
        [center[0] - hx, center[1] - hy, center[2] - hz],
        [center[0] + hx, center[1] - hy, center[2] - hz],
        [center[0] + hx, center[1] + hy, center[2] - hz],
        [center[0] - hx, center[1] + hy, center[2] - hz],
        [center[0] - hx, center[1] - hy, center[2] + hz],
        [center[0] + hx, center[1] - hy, center[2] + hz],
        [center[0] + hx, center[1] + hy, center[2] + hz],
        [center[0] - hx, center[1] + hy, center[2] + hz],
    ];

    let pts: Vec<egui::Pos2> = corners
        .iter()
        .map(|&c| project_3d_point(c, yaw, pitch, zoom, viewport_center))
        .collect();

    if !wireframe_only {
        let faces = [
            ([pts[4], pts[5], pts[6], pts[7]], fill_color),
            (
                [pts[1], pts[2], pts[6], pts[5]],
                Color32::from_rgba_unmultiplied(
                    fill_color.r().saturating_sub(15),
                    fill_color.g().saturating_sub(15),
                    fill_color.b().saturating_sub(15),
                    fill_color.a(),
                ),
            ),
            (
                [pts[2], pts[3], pts[7], pts[6]],
                Color32::from_rgba_unmultiplied(
                    fill_color.r().saturating_add(15),
                    fill_color.g().saturating_add(15),
                    fill_color.b().saturating_add(15),
                    fill_color.a(),
                ),
            ),
            (
                [pts[0], pts[1], pts[5], pts[4]],
                Color32::from_rgba_unmultiplied(
                    fill_color.r().saturating_sub(25),
                    fill_color.g().saturating_sub(25),
                    fill_color.b().saturating_sub(25),
                    fill_color.a(),
                ),
            ),
        ];
        for (poly, col) in faces {
            painter.add(egui::Shape::convex_polygon(
                poly.to_vec(),
                col,
                egui::Stroke::NONE,
            ));
        }
    }

    let stroke = egui::Stroke::new(1.2, stroke_color);
    let edges = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];
    for (i, j) in edges {
        painter.line_segment([pts[i], pts[j]], stroke);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_3d_cylinder(
    painter: &egui::Painter,
    center: [f32; 3],
    radius: f32,
    height: f32,
    fill_color: Color32,
    stroke_color: Color32,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    viewport_center: egui::Pos2,
    wireframe_only: bool,
) {
    let segments = 12;
    let hz = height * 0.5;
    let mut top_pts = Vec::with_capacity(segments);
    let mut bot_pts = Vec::with_capacity(segments);

    for i in 0..segments {
        let angle = (i as f32) * std::f32::consts::TAU / (segments as f32);
        let x = radius * angle.cos();
        let y = radius * angle.sin();
        let p_top = project_3d_point(
            [center[0] + x, center[1] + y, center[2] + hz],
            yaw,
            pitch,
            zoom,
            viewport_center,
        );
        let p_bot = project_3d_point(
            [center[0] + x, center[1] + y, center[2] - hz],
            yaw,
            pitch,
            zoom,
            viewport_center,
        );
        top_pts.push(p_top);
        bot_pts.push(p_bot);
    }

    if !wireframe_only {
        painter.add(egui::Shape::convex_polygon(
            top_pts.clone(),
            fill_color,
            egui::Stroke::NONE,
        ));
    }

    let stroke = egui::Stroke::new(1.0, stroke_color);
    for i in 0..segments {
        let next = (i + 1) % segments;
        painter.line_segment([top_pts[i], top_pts[next]], stroke);
        painter.line_segment([bot_pts[i], bot_pts[next]], stroke);
        if i % 3 == 0 {
            painter.line_segment([top_pts[i], bot_pts[i]], stroke);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_3d_sphere_node(
    painter: &egui::Painter,
    center: [f32; 3],
    radius: f32,
    color: Color32,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    viewport_center: egui::Pos2,
) {
    let p = project_3d_point(center, yaw, pitch, zoom, viewport_center);
    let r_screen = radius * 140.0 * zoom;
    painter.circle_filled(p, r_screen.max(4.0), color);
    painter.circle_stroke(p, r_screen.max(4.0), egui::Stroke::new(1.5, Color32::WHITE));
}

fn harsh_visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();
    let ink = Color32::from_rgb(242, 246, 252);
    visuals.override_text_color = Some(ink);
    visuals.window_fill = Color32::from_rgb(2, 6, 18);
    visuals.panel_fill = Color32::from_rgb(10, 18, 34);
    visuals.extreme_bg_color = Color32::from_rgb(2, 6, 18);
    visuals.code_bg_color = Color32::from_rgb(4, 10, 24);
    visuals.faint_bg_color = Color32::from_rgb(16, 28, 50);
    visuals.warn_fg_color = Color32::from_rgb(255, 200, 120);
    visuals.error_fg_color = Color32::from_rgb(255, 130, 130);
    visuals.widgets.noninteractive.fg_stroke =
        egui::Stroke::new(1.0, Color32::from_rgb(210, 220, 235));
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, ink);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, Color32::WHITE);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, Color32::WHITE);
    visuals.selection.bg_fill = Color32::from_rgb(36, 64, 107);
    visuals.selection.stroke = egui::Stroke::new(1.0, Color32::WHITE);
    visuals.hyperlink_color = Color32::from_rgb(147, 197, 253);
    visuals.weak_text_color = Some(Color32::from_rgb(203, 213, 225));
    visuals
}

fn crisp_light_visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::light();
    let ink = Color32::BLACK;
    visuals.override_text_color = Some(ink);
    visuals.weak_text_color = Some(ink);
    visuals.window_fill = Color32::WHITE;
    visuals.panel_fill = Color32::WHITE;
    visuals.extreme_bg_color = Color32::WHITE;
    visuals.faint_bg_color = Color32::WHITE;
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, ink);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, ink);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, ink);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, ink);
    visuals.widgets.open.fg_stroke = egui::Stroke::new(1.0, ink);
    visuals.hyperlink_color = Color32::from_rgb(3, 105, 161);
    visuals
}

impl eframe::App for RobotCraftGui {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let (wheel_y, zoom_reset) = ctx.input(|i| {
            let ctrl = i.modifiers.ctrl || i.modifiers.command;
            (
                if ctrl { i.smooth_scroll_delta.y } else { 0.0 },
                ctrl && i.key_pressed(egui::Key::Num0),
            )
        });
        if wheel_y.abs() > 0.1 {
            let step = if wheel_y > 0.0 {
                1.1_f32
            } else {
                1.0 / 1.1_f32
            };
            ctx.set_zoom_factor((ctx.zoom_factor() * step).clamp(0.75, 2.0));
        } else if zoom_reset {
            ctx.set_zoom_factor(1.0);
        }
        help_ui::handle_global_shortcuts(self, &ctx);
        ctx.set_visuals(if self.is_dark_theme {
            harsh_visuals()
        } else {
            crisp_light_visuals()
        });
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            ctx.style_mut_of(theme, |style| {
                style
                    .text_styles
                    .insert(egui::TextStyle::Heading, egui::FontId::proportional(20.0));
                style
                    .text_styles
                    .insert(egui::TextStyle::Body, egui::FontId::proportional(14.5));
                style
                    .text_styles
                    .insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
                style
                    .text_styles
                    .insert(egui::TextStyle::Monospace, egui::FontId::monospace(13.5));
                style
                    .text_styles
                    .insert(egui::TextStyle::Small, egui::FontId::proportional(12.5));
            });
        }

        let cyan = Color32::from_rgb(6, 182, 212);
        let red_estop = Color32::from_rgb(239, 68, 68);

        // 0. Desktop Menu Bar
        egui::Panel::top("desktop_menu_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                let r_file = ui.menu_button("File", |ui| {
                    if ui.button("Open URDF...").clicked() {
                        ui.close();
                        self.choose_urdf_file();
                    }
                    if ui.button("Sync Joint States").clicked() {
                        self.fetch_telemetry();
                        ui.close();
                    }
                    if ui.button("Emergency Kill Switch").clicked() {
                        self.trigger_estop();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Exit").clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                let r_edit = ui.menu_button("Edit", |ui| {
                    if ui.button("Reset Virtual Pose").clicked() {
                        self.virtual_x = 0.0;
                        self.virtual_y = 0.0;
                        self.virtual_yaw = 0.0;
                        self.dojo_robot_x = 1.5;
                        self.dojo_robot_y = 3.7;
                        self.dojo_robot_yaw = 0.0;
                        ui.close();
                    }
                    if ui.button("Reset Patrol Goal").clicked() {
                        self.dojo_goal_x = 8.0;
                        self.dojo_goal_y = 3.2;
                        ui.close();
                    }
                });

                let r_view = ui.menu_button("View", |ui| {
                    let chat_label = if self.show_ai_chat_dock {
                        "✓ AI Chat Dock (Ctrl+J)"
                    } else {
                        "AI Chat Dock (Ctrl+J)"
                    };
                    if ui.button(chat_label).clicked() {
                        self.show_ai_chat_dock = !self.show_ai_chat_dock;
                        ui.close();
                    }
                    ui.separator();
                    let theme_label = if self.is_dark_theme {
                        "☀ Switch to Light Theme"
                    } else {
                        "🌙 Switch to Dark Theme"
                    };
                    if ui.button(theme_label).clicked() {
                        self.is_dark_theme = !self.is_dark_theme;
                        ui.close();
                    }
                });

                let r_insert = ui.menu_button("Insert", |ui| {
                    if ui.button("Patrol Preset: Salon -> Goliath Lab").clicked() {
                        self.active_workspace = ActiveWorkspace::ApartmentDojo2D;
                        self.dojo_robot_x = 1.5;
                        self.dojo_robot_y = 3.7;
                        self.dojo_goal_x = 8.0;
                        self.dojo_goal_y = 3.2;
                        ui.close();
                    }
                    if ui.button("Patrol Preset: Goliath Lab -> Kitchen").clicked() {
                        self.active_workspace = ActiveWorkspace::ApartmentDojo2D;
                        self.dojo_robot_x = 7.5;
                        self.dojo_robot_y = 3.2;
                        self.dojo_goal_x = 9.0;
                        self.dojo_goal_y = 5.6;
                        ui.close();
                    }
                });

                let r_modify = ui.menu_button("Modify", |ui| {
                    if ui.button("Saschibot Mobile Service Bot P6").clicked() {
                        self.selected_robot = "saschibot".to_string();
                        self.fetch_telemetry();
                        self.fetch_cad();
                        ui.close();
                    }
                    if ui.button("NoriRobotics A3 Mobile Manipulator").clicked() {
                        self.selected_robot = "nori_a3".to_string();
                        self.fetch_telemetry();
                        self.fetch_cad();
                        ui.close();
                    }
                    if ui.button("Noetix Bumi Bipedal Humanoid").clicked() {
                        self.selected_robot = "noetix_bumi".to_string();
                        self.fetch_telemetry();
                        self.fetch_cad();
                        ui.close();
                    }
                    if ui.button("KEYi Loona Petbot (KY004 / loona-mcp)").clicked() {
                        self.selected_robot = "loona_petbot".to_string();
                        self.fetch_telemetry();
                        self.fetch_cad();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Unitree Go2 Quadruped").clicked() {
                        self.selected_robot = "unitree_go2".to_string();
                        self.fetch_telemetry();
                        self.fetch_cad();
                        ui.close();
                    }
                    if ui.button("CraftArm 6-DOF Industrial Arm").clicked() {
                        self.selected_robot = "craftarm_6dof".to_string();
                        self.fetch_telemetry();
                        self.fetch_cad();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Yahboom ROSMASTER (yahboom-mcp)").clicked() {
                        self.selected_robot = "yahboom_rover".to_string();
                        self.active_workspace = ActiveWorkspace::YahboomDeck;
                        self.fetch_telemetry();
                        self.fetch_peers();
                        ui.close();
                    }
                });

                let r_commands = ui.menu_button("Commands", |ui| {
                    if ui.button("Probe Fleet Peers").clicked() {
                        self.fetch_peers();
                        ui.close();
                    }
                    if ui.button("Emergency Stop (E-Stop)").clicked() {
                        self.trigger_estop();
                        ui.close();
                    }
                    ui.separator();
                    if self.is_authenticated {
                        ui.label(format!("Operator: {}", self.auth_username));
                        if ui.button("Sign Out").clicked() {
                            self.is_authenticated = false;
                            self.status_message = "Signed out".to_string();
                            ui.close();
                        }
                    } else if ui.button("Basic Auth Login...").clicked() {
                        self.show_auth_modal = true;
                        ui.close();
                    }
                });

                let r_window = ui.menu_button("Window", |ui| {
                    for (label, ws) in [
                        ("3D Viewport", ActiveWorkspace::ThreeJsViewer),
                        ("2D LIDAR & Patrol Dojo", ActiveWorkspace::ApartmentDojo2D),
                        ("Live Telemetry", ActiveWorkspace::Dashboard),
                        ("Teleop Joystick", ActiveWorkspace::TeleopControl),
                        ("Kinematics Studio", ActiveWorkspace::KinematicsStudio),
                        ("Multi-Robot Fleet", ActiveWorkspace::FleetStatus),
                        ("Yahboom Deck", ActiveWorkspace::YahboomDeck),
                        ("VLA Studio", ActiveWorkspace::VlaStudio),
                        ("IDEAI Commitments", ActiveWorkspace::IntentStudio),
                    ] {
                        if ui.button(label).clicked() {
                            self.active_workspace = ws;
                            ui.close();
                        }
                    }
                });

                let r_help = ui.menu_button("Help", |ui| {
                    if ui.button("Command Palette... (Ctrl+Shift+P)").clicked() {
                        self.show_command_palette = true;
                        self.command_palette_query.clear();
                        ui.close();
                    }
                    if ui.button("Keyboard Shortcuts... (F1)").clicked() {
                        self.show_shortcuts_dialog = true;
                        ui.close();
                    }
                    if ui.button("User Guide...").clicked() {
                        let url = robotcraft_user_guide_url();
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        ui.close();
                    }
                    ui.separator();
                    for (label, tab) in [
                        ("Getting Started...", HelpTab::GetStarted),
                        ("Usage (GUI, CLI & MCP)...", HelpTab::Usage),
                        ("Tips & Tricks...", HelpTab::TipsAndTricks),
                        ("Common Pitfalls & Safety...", HelpTab::PitfallsAndSafety),
                        ("Planned Extensions...", HelpTab::PlannedExtensions),
                        ("Bundled Skills...", HelpTab::BundledSkills),
                        ("Project Files & Docs...", HelpTab::ProjectDocs),
                    ] {
                        if ui.button(label).clicked() {
                            self.help_tab = tab;
                            self.show_help_center = true;
                            ui.close();
                        }
                    }
                    ui.separator();
                    if ui.button("Licenses & Notices...").clicked() {
                        self.help_tab = HelpTab::Licenses;
                        self.show_help_center = true;
                        ui.close();
                    }
                    if ui.button("About RobotCraft").clicked() {
                        self.help_tab = HelpTab::About;
                        self.show_help_center = true;
                        ui.close();
                    }
                });

                help_ui::switch_on_hover(
                    ui.ctx(),
                    &[
                        r_file.response,
                        r_edit.response,
                        r_view.response,
                        r_insert.response,
                        r_modify.response,
                        r_commands.response,
                        r_window.response,
                        r_help.response,
                    ],
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let cur_loc = self.locale;
                    let label = format!("{} {}", cur_loc.flag(), cur_loc.code().to_uppercase());
                    egui::ComboBox::from_id_salt("topbar_locale_selector")
                        .selected_text(label)
                        .show_ui(ui, |ui| {
                            for loc_item in robotcraft_core::i18n::AppLocale::all() {
                                let text =
                                    format!("{} {}", loc_item.flag(), loc_item.display_name());
                                let _ = ui.selectable_value(&mut self.locale, *loc_item, text);
                            }
                        });

                    let (icon, label) = if self.is_dark_theme {
                        ("☀", "Light")
                    } else {
                        ("🌙", "Dark")
                    };
                    if ui.small_button(format!("{icon} {label}")).clicked() {
                        self.is_dark_theme = !self.is_dark_theme;
                    }

                    if self.is_authenticated {
                        ui.colored_label(cyan, format!("🤖 {}", self.auth_username));
                    } else if ui.small_button("🔑 Login").clicked() {
                        self.show_auth_modal = true;
                    }
                });
            });
        });

        // 1. Top Bar
        egui::Panel::top("robot_top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(
                    egui::RichText::new("🤖 ROBOTCRAFT STUDIO")
                        .color(cyan)
                        .size(16.0),
                );
                ui.separator();
                ui.label(format!("v{APP_VERSION}"));
                ui.label(format!("| Port {CONTROL_PORT}"));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("EMERGENCY STOP")
                                    .color(Color32::WHITE)
                                    .strong(),
                            )
                            .fill(red_estop),
                        )
                        .clicked()
                    {
                        self.trigger_estop();
                    }
                });
            });
        });

        // 2. Bottom Status Bar
        egui::Panel::bottom("robot_bottom_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.colored_label(cyan, "●");
                ui.label(&self.status_message);
            });
        });

        // 3. Navigation Rail
        egui::Panel::left("robot_nav_rail")
            .min_size(200.0)
            .show(ui, |ui| {
                ui.add_space(8.0);
                ui.strong("WORKSPACES");
                ui.add_space(4.0);

                let nav_btn = |ui: &mut egui::Ui, active: bool, text: &str| -> bool {
                    let idle = ui.visuals().text_color();
                    let rich = egui::RichText::new(text).color(if active { cyan } else { idle });
                    ui.selectable_label(active, rich).clicked()
                };

                if nav_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::ThreeJsViewer,
                    "🪐 Three.js 3D View",
                ) {
                    self.active_workspace = ActiveWorkspace::ThreeJsViewer;
                }
                if nav_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::ApartmentDojo2D,
                    "🗺 2D LIDAR & Patrol Dojo",
                ) {
                    self.active_workspace = ActiveWorkspace::ApartmentDojo2D;
                }
                if nav_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::AiWorkflows,
                    "🧠 AI Motion Workflows",
                ) {
                    self.active_workspace = ActiveWorkspace::AiWorkflows;
                }
                if nav_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::CadPlans,
                    "📐 CAD Plans & BOM",
                ) {
                    self.active_workspace = ActiveWorkspace::CadPlans;
                    self.fetch_cad();
                }
                if nav_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::Dashboard,
                    "📊 Live Telemetry",
                ) {
                    self.active_workspace = ActiveWorkspace::Dashboard;
                    self.fetch_telemetry();
                }
                if nav_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::TeleopControl,
                    "🎮 Teleop Joystick",
                ) {
                    self.active_workspace = ActiveWorkspace::TeleopControl;
                }
                if nav_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::KinematicsStudio,
                    "📐 Kinematics Studio",
                ) {
                    self.active_workspace = ActiveWorkspace::KinematicsStudio;
                }
                if nav_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::FleetStatus,
                    "🌐 Multi-Robot Fleet",
                ) {
                    self.active_workspace = ActiveWorkspace::FleetStatus;
                }
                if nav_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::YahboomDeck,
                    "🛞 Yahboom Deck",
                ) {
                    self.active_workspace = ActiveWorkspace::YahboomDeck;
                    self.selected_robot = "yahboom_rover".to_string();
                    self.fetch_peers();
                    self.fetch_telemetry();
                }
                if nav_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::VlaStudio,
                    "🧠 VLA Studio",
                ) {
                    self.active_workspace = ActiveWorkspace::VlaStudio;
                    self.fetch_vla();
                }
                if nav_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::IntentStudio,
                    "IDEAI Intents",
                ) {
                    self.active_workspace = ActiveWorkspace::IntentStudio;
                }
            });

        // 4. Central Panel
        help_ui::render_ai_chat_dock(self, ui);

        egui::CentralPanel::default().show(ui, |ui| match self.active_workspace {
            ActiveWorkspace::ApartmentDojo2D => {
                dojo_ui::render_apartment_dojo_2d(self, ui);
            }
            ActiveWorkspace::ThreeJsViewer => {
                ui.heading("🪐 Three.js 3D Virtual Robot Viewer");
                ui.label("Full WebGL & Native 3D viewport for Saschibot P6, NoriRobotics A3, and Noetix Bumi.");
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("Selected Robot for 3D View:");
                    if ui.selectable_label(self.selected_robot == "saschibot", "🤖 Saschibot P6 (URDF)").clicked() {
                        self.selected_robot = "saschibot".to_string();
                        self.urdf_joint_values.clear();
                        self.fetch_telemetry();
                        self.fetch_cad();
                        self.reload_urdf();
                    }
                    if ui.selectable_label(self.selected_robot == "nori_a3", "🤖 NoriRobotics A3 (16-DOF)").clicked() {
                        self.selected_robot = "nori_a3".to_string();
                        self.urdf_joint_values.clear();
                        self.fetch_telemetry();
                        self.fetch_cad();
                        self.reload_urdf();
                    }
                    if ui.selectable_label(self.selected_robot == "noetix_bumi", "🤖 Noetix Bumi (21-DOF)").clicked() {
                        self.selected_robot = "noetix_bumi".to_string();
                        self.fetch_telemetry();
                        self.fetch_cad();
                    }
                    if ui.selectable_label(self.selected_robot == "loona_petbot", "🐾 KEYi Loona (6-DOF KY004)").clicked() {
                        self.selected_robot = "loona_petbot".to_string();
                        self.fetch_telemetry();
                        self.fetch_cad();
                    }
                    if ui.selectable_label(self.selected_robot == "yahboom_rover", "🛞 Yahboom ROSMASTER").clicked() {
                        self.selected_robot = "yahboom_rover".to_string();
                        self.fetch_telemetry();
                    }
                });

                ui.add_space(4.0);

                // Viewport Controls Toolbar
                ui.horizontal(|ui| {
                    if ui.button("🚀 Open WebGL Three.js Studio (Browser)").on_hover_text("Open full Three.js WebGL canvas in default web browser").clicked() {
                        match write_bundled_viewer() {
                            Ok(viewer_path) => {
                                let viewer_path = viewer_path.to_string_lossy().to_string();
                                #[cfg(target_os = "windows")]
                                let _ = std::process::Command::new("cmd")
                                    .args(["/C", "start", "", &viewer_path])
                                    .spawn();
                                #[cfg(target_os = "macos")]
                                let _ = std::process::Command::new("open").arg(&viewer_path).spawn();
                                #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
                                let _ = std::process::Command::new("xdg-open").arg(&viewer_path).spawn();
                            }
                            Err(err) => {
                                self.status_message = format!("viewer not written: {err}");
                            }
                        }
                    }

                    if ui.button("🔄 Reset Camera").clicked() {
                        self.viewer_yaw = 0.75;
                        self.viewer_pitch = 0.45;
                        self.viewer_zoom = 1.0;
                    }

                    ui.toggle_value(&mut self.viewer_auto_rotate, "🌀 Auto-Rotate");
                    ui.toggle_value(&mut self.viewer_show_wireframe, "📐 Wireframe");

                    ui.add_space(8.0);
                    ui.label("Zoom:");
                    ui.add(egui::Slider::new(&mut self.viewer_zoom, 0.4..=2.5).text(""));
                });

                ui.add_space(4.0);
                preview::controls(self, ui);

                // Interactive 3D Viewport
                let vp_width = ui.available_width().max(360.0);
                let vp_height = 370.0;
                let (vp_rect, vp_response) = ui.allocate_exact_size(egui::vec2(vp_width, vp_height), egui::Sense::drag());
                let painter = ui.painter_at(vp_rect);
                let vp_center = egui::pos2(vp_rect.center().x, vp_rect.center().y + 40.0);

                // Handle drag to orbit
                if vp_response.dragged() {
                    let delta = vp_response.drag_delta();
                    self.viewer_yaw += delta.x * 0.012;
                    self.viewer_pitch = (self.viewer_pitch + delta.y * 0.012).clamp(-1.45, 1.45);
                }

                // Wheel zoom (hover the viewport; matches Zoom slider 0.4..=2.5)
                let wheel = ui.input(|i| i.smooth_scroll_delta.y);
                if vp_response.hovered() && wheel != 0.0 {
                    self.viewer_zoom = (self.viewer_zoom * (1.0 + wheel * 0.0015)).clamp(0.4, 2.5);
                }

                if self.viewer_auto_rotate {
                    self.viewer_yaw += 0.015;
                    ui.ctx().request_repaint();
                }

                // Load the URDF lazily when a URDF robot is shown, then advance any preview.
                if preview::urdf_path_for(&self.selected_robot).is_some()
                    && self.urdf_robot != self.selected_robot
                {
                    self.urdf_joint_values.clear();
                    self.reload_urdf();
                }
                preview::tick(self, ui.ctx());

                // Dark viewport background with border
                painter.rect_filled(vp_rect, 8.0, Color32::from_rgb(9, 13, 22));
                painter.rect_stroke(vp_rect, 8.0, egui::Stroke::new(1.5, Color32::from_rgb(30, 41, 59)), egui::StrokeKind::Outside);

                // Draw Ground Grid (Z=0 plane)
                let grid_range = 7;
                let grid_step = 0.20_f32;
                let grid_stroke = egui::Stroke::new(0.8, Color32::from_rgb(30, 41, 59));
                let grid_sub_stroke = egui::Stroke::new(0.5, Color32::from_rgb(20, 27, 40));
                for i in -grid_range..=grid_range {
                    let v = i as f32 * grid_step;
                    let p1 = project_3d_point([-1.4, v, 0.0], self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                    let p2 = project_3d_point([1.4, v, 0.0], self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                    let stroke = if i == 0 { egui::Stroke::new(1.2, Color32::from_rgb(6, 182, 212)) } else if i % 2 == 0 { grid_stroke } else { grid_sub_stroke };
                    painter.line_segment([p1, p2], stroke);

                    let q1 = project_3d_point([v, -1.4, 0.0], self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                    let q2 = project_3d_point([v, 1.4, 0.0], self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                    let stroke_q = if i == 0 { egui::Stroke::new(1.2, Color32::from_rgb(245, 158, 11)) } else if i % 2 == 0 { grid_stroke } else { grid_sub_stroke };
                    painter.line_segment([q1, q2], stroke_q);
                }

                // Origin Axes Gizmo (+X red, +Y green, +Z blue)
                let o_pt = project_3d_point([0.0, 0.0, 0.0], self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                let x_pt = project_3d_point([0.35, 0.0, 0.0], self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                let y_pt = project_3d_point([0.0, 0.35, 0.0], self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                let z_pt = project_3d_point([0.0, 0.0, 0.35], self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                painter.line_segment([o_pt, x_pt], egui::Stroke::new(2.5, Color32::from_rgb(239, 68, 68)));
                painter.line_segment([o_pt, y_pt], egui::Stroke::new(2.5, Color32::from_rgb(16, 185, 129)));
                painter.line_segment([o_pt, z_pt], egui::Stroke::new(2.5, Color32::from_rgb(59, 130, 246)));

                let wire = self.viewer_show_wireframe;

                let urdf_links = if preview::urdf_path_for(&self.selected_robot).is_some()
                    && self.urdf_robot == self.selected_robot
                {
                    self.urdf_pose.as_ref().and_then(|pose| pose.get("links")).and_then(|links| links.as_array()).cloned()
                } else {
                    None
                };
                let mesh_model = if preview::urdf_path_for(&self.selected_robot).is_some()
                    && self.urdf_robot == self.selected_robot
                {
                    self.urdf_model
                        .as_ref()
                        .map(|m| Arc::clone(&m.model))
                        .filter(|m| !m.parts.is_empty())
                } else {
                    None
                };
                if let Some(model) = mesh_model {
                    let base = if self.preview.is_some() {
                        [self.virtual_x, self.virtual_y, self.virtual_yaw]
                    } else {
                        [0.0; 3]
                    };
                    mesh_view::draw_model(
                        &painter,
                        &model,
                        &self.urdf_joint_values,
                        base,
                        self.viewer_yaw,
                        self.viewer_pitch,
                        self.viewer_zoom,
                        vp_center,
                        wire,
                    );
                } else if let Some(links) = urdf_links {
                    for link in links {
                        let x = link.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        let y = link.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        let z = link.get("z").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        let sx = link.get("sx").and_then(|v| v.as_f64()).unwrap_or(0.04) as f32;
                        let sy = link.get("sy").and_then(|v| v.as_f64()).unwrap_or(0.04) as f32;
                        let sz = link.get("sz").and_then(|v| v.as_f64()).unwrap_or(0.04) as f32;
                        draw_3d_box(
                            &painter,
                            [x, y, z],
                            [sx.max(0.02), sy.max(0.02), sz.max(0.02)],
                            Color32::from_rgb(56, 189, 248),
                            Color32::from_rgb(14, 116, 144),
                            self.viewer_yaw,
                            self.viewer_pitch,
                            self.viewer_zoom,
                            vp_center,
                            wire,
                        );
                    }
                } else { match self.selected_robot.as_str() {
                    "saschibot" => {
                        // 1. Mobile base chassis (680 x 540 x 80mm)
                        draw_3d_box(&painter, [0.0, 0.0, 0.08], [0.68, 0.54, 0.08], Color32::from_rgb(30, 41, 59), Color32::from_rgb(100, 116, 139), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // Outboard wheels (cylinders at y=±0.27)
                        draw_3d_cylinder(&painter, [0.0, 0.27, 0.08], 0.08, 0.05, Color32::from_rgb(15, 23, 42), Color32::from_rgb(71, 85, 105), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        draw_3d_cylinder(&painter, [0.0, -0.27, 0.08], 0.08, 0.05, Color32::from_rgb(15, 23, 42), Color32::from_rgb(71, 85, 105), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // Fixed mast stage 1
                        draw_3d_box(&painter, [0.0, 0.0, 0.44], [0.14, 0.14, 0.64], Color32::from_rgb(71, 85, 105), Color32::from_rgb(148, 163, 184), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // Telescoping stage 2 & 3
                        draw_3d_box(&painter, [0.0, 0.0, 0.76], [0.11, 0.11, 0.36], Color32::from_rgb(100, 116, 139), Color32::from_rgb(203, 213, 225), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // Head shell (130 x 210 x 150mm)
                        draw_3d_box(&painter, [0.0, 0.0, 0.94], [0.21, 0.13, 0.15], Color32::from_rgb(2, 132, 199), Color32::from_rgb(56, 189, 248), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // Visor bezel with cyan eyes
                        draw_3d_box(&painter, [0.0, 0.07, 0.94], [0.18, 0.02, 0.10], Color32::from_rgb(6, 182, 212), Color32::WHITE, self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // Dual Bimanual Arms (Gold STS3215 servos)
                        for sign in [-1.0_f32, 1.0_f32] {
                            let sy = sign * 0.16;
                            draw_3d_sphere_node(&painter, [0.0, sy, 0.88], 0.04, Color32::from_rgb(245, 158, 11), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                            draw_3d_box(&painter, [0.0, sy, 0.77], [0.05, 0.05, 0.22], Color32::from_rgb(217, 119, 6), Color32::from_rgb(251, 191, 36), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                            draw_3d_sphere_node(&painter, [0.0, sy, 0.66], 0.03, Color32::from_rgb(245, 158, 11), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                            draw_3d_box(&painter, [0.0, sy, 0.56], [0.04, 0.04, 0.20], Color32::from_rgb(217, 119, 6), Color32::from_rgb(251, 191, 36), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                            draw_3d_box(&painter, [0.0, sy, 0.44], [0.06, 0.084, 0.04], Color32::from_rgb(51, 65, 85), Color32::WHITE, self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        }
                    }
                    "yahboom_rover" => {
                        draw_3d_box(&painter, [0.0, 0.0, 0.06], [0.24, 0.18, 0.06], Color32::from_rgb(30, 41, 59), Color32::from_rgb(245, 158, 11), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        for (x, y) in [(0.09_f32, 0.10_f32), (0.09, -0.10), (-0.09, 0.10), (-0.09, -0.10)] {
                            draw_3d_cylinder(&painter, [x, y, 0.04], 0.035, 0.03, Color32::from_rgb(15, 23, 42), Color32::from_rgb(148, 163, 184), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        }
                        draw_3d_box(&painter, [0.06, 0.0, 0.14], [0.04, 0.04, 0.10], Color32::from_rgb(51, 65, 85), Color32::WHITE, self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        draw_3d_box(&painter, [0.09, 0.0, 0.18], [0.04, 0.06, 0.03], Color32::from_rgb(6, 182, 212), Color32::WHITE, self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                    }
                    "loona_petbot" => {
                        // KEYi Loona (KY004) 6-DOF Petbot: 2x BLDC Wheels, Body Posture Chassis, Head with 2.4" LCD Eyes + ToF, 2x Planetary Ears
                        // Large BLDC side wheels
                        draw_3d_cylinder(&painter, [-0.02, 0.11, 0.075], 0.075, 0.035, Color32::from_rgb(15, 23, 42), Color32::from_rgb(245, 158, 11), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        draw_3d_cylinder(&painter, [-0.02, -0.11, 0.075], 0.075, 0.035, Color32::from_rgb(15, 23, 42), Color32::from_rgb(245, 158, 11), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // White & Slate Body Chassis + Posture Linkage
                        draw_3d_box(&painter, [0.0, 0.0, 0.11], [0.21, 0.15, 0.10], Color32::from_rgb(241, 245, 249), Color32::from_rgb(148, 163, 184), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        draw_3d_sphere_node(&painter, [0.05, 0.0, 0.18], 0.035, Color32::from_rgb(245, 158, 11), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                        // Expressive Head Cube + 2.4" LCD Face Visor
                        draw_3d_box(&painter, [0.08, 0.0, 0.25], [0.14, 0.16, 0.13], Color32::from_rgb(248, 250, 252), Color32::from_rgb(203, 213, 225), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        draw_3d_box(&painter, [0.152, 0.0, 0.25], [0.015, 0.13, 0.095], Color32::from_rgb(6, 182, 212), Color32::WHITE, self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // 2x Planetary-Gear Expressive Ears (Amber/Gold)
                        draw_3d_box(&painter, [0.07, 0.105, 0.34], [0.07, 0.03, 0.08], Color32::from_rgb(245, 158, 11), Color32::WHITE, self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        draw_3d_box(&painter, [0.07, -0.105, 0.34], [0.07, 0.03, 0.08], Color32::from_rgb(245, 158, 11), Color32::WHITE, self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                    }
                    "nori_a3" => {
                        // Cylindrical molded base shell (Z=0.08, r=0.25, h=0.16)
                        draw_3d_cylinder(&painter, [0.0, 0.0, 0.08], 0.25, 0.16, Color32::from_rgb(241, 245, 249), Color32::from_rgb(148, 163, 184), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // RPLiDar C1 dome turret (front deck)
                        draw_3d_cylinder(&painter, [0.12, 0.0, 0.18], 0.05, 0.04, Color32::from_rgb(6, 182, 212), Color32::WHITE, self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // White Torso Column
                        draw_3d_box(&painter, [0.0, 0.0, 0.41], [0.18, 0.22, 0.48], Color32::WHITE, Color32::from_rgb(203, 213, 225), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // Ear pucks
                        draw_3d_cylinder(&painter, [0.0, 0.12, 0.61], 0.04, 0.02, Color32::from_rgb(6, 182, 212), Color32::WHITE, self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        draw_3d_cylinder(&painter, [0.0, -0.12, 0.61], 0.04, 0.02, Color32::from_rgb(6, 182, 212), Color32::WHITE, self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // Feetech dual manipulator arms
                        for sign in [-1.0_f32, 1.0_f32] {
                            let sy = sign * 0.14;
                            draw_3d_sphere_node(&painter, [0.0, sy, 0.56], 0.035, Color32::from_rgb(2, 132, 199), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                            draw_3d_box(&painter, [0.0, sy, 0.46], [0.045, 0.045, 0.20], Color32::from_rgb(3, 105, 161), Color32::from_rgb(56, 189, 248), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                            draw_3d_sphere_node(&painter, [0.0, sy, 0.36], 0.03, Color32::from_rgb(2, 132, 199), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                            draw_3d_box(&painter, [0.0, sy, 0.27], [0.035, 0.035, 0.18], Color32::from_rgb(3, 105, 161), Color32::from_rgb(56, 189, 248), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                            draw_3d_box(&painter, [0.0, sy, 0.16], [0.05, 0.06, 0.04], Color32::from_rgb(30, 41, 59), Color32::WHITE, self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        }
                    }
                    _ => {
                        // "noetix_bumi" 21-DOF Humanoid
                        // Dual 6-DOF Legs standing upright on ground
                        for sign in [-1.0_f32, 1.0_f32] {
                            let sy = sign * 0.08;
                            // Feet on ground
                            draw_3d_box(&painter, [0.03, sy, 0.02], [0.14, 0.07, 0.04], Color32::from_rgb(51, 65, 85), Color32::from_rgb(148, 163, 184), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                            // Shins
                            draw_3d_box(&painter, [0.0, sy, 0.16], [0.05, 0.05, 0.24], Color32::from_rgb(226, 232, 240), Color32::from_rgb(100, 116, 139), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                            // Knee joint
                            draw_3d_sphere_node(&painter, [0.0, sy, 0.28], 0.032, Color32::from_rgb(51, 65, 85), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                            // Thighs
                            draw_3d_box(&painter, [0.0, sy, 0.40], [0.06, 0.06, 0.24], Color32::from_rgb(226, 232, 240), Color32::from_rgb(100, 116, 139), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                            // Hip joint
                            draw_3d_sphere_node(&painter, [0.0, sy, 0.52], 0.035, Color32::from_rgb(51, 65, 85), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                        }
                        // Pelvis
                        draw_3d_box(&painter, [0.0, 0.0, 0.57], [0.18, 0.22, 0.10], Color32::from_rgb(203, 213, 225), Color32::from_rgb(100, 116, 139), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // Torso & Lumbar
                        draw_3d_box(&painter, [0.0, 0.0, 0.74], [0.20, 0.22, 0.24], Color32::from_rgb(241, 245, 249), Color32::from_rgb(148, 163, 184), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // Head
                        draw_3d_sphere_node(&painter, [0.0, 0.0, 0.96], 0.08, Color32::from_rgb(248, 250, 252), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                        // Camera Visor
                        draw_3d_box(&painter, [0.08, 0.0, 0.96], [0.04, 0.10, 0.03], Color32::from_rgb(168, 85, 247), Color32::WHITE, self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        // Arms
                        for sign in [-1.0_f32, 1.0_f32] {
                            let sy = sign * 0.13;
                            draw_3d_sphere_node(&painter, [0.0, sy, 0.85], 0.03, Color32::from_rgb(168, 85, 247), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                            draw_3d_box(&painter, [0.0, sy, 0.76], [0.045, 0.045, 0.18], Color32::from_rgb(226, 232, 240), Color32::from_rgb(148, 163, 184), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                            draw_3d_sphere_node(&painter, [0.0, sy, 0.67], 0.025, Color32::from_rgb(51, 65, 85), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center);
                            draw_3d_box(&painter, [0.0, sy, 0.59], [0.04, 0.04, 0.16], Color32::from_rgb(226, 232, 240), Color32::from_rgb(148, 163, 184), self.viewer_yaw, self.viewer_pitch, self.viewer_zoom, vp_center, wire);
                        }
                    }
                }
                }

                // HUD Overlay (Top-Left of 3D canvas)
                let hud_rect = egui::Rect::from_min_size(vp_rect.min + egui::vec2(12.0, 12.0), egui::vec2(280.0, 68.0));
                painter.rect_filled(hud_rect, 6.0, Color32::from_rgba_unmultiplied(15, 23, 42, 220));
                painter.rect_stroke(hud_rect, 6.0, egui::Stroke::new(1.0, Color32::from_rgb(51, 65, 85)), egui::StrokeKind::Outside);

                let bot_label = match self.selected_robot.as_str() {
                    "saschibot" => "🤖 Saschibot P6 (14-DOF Bimanual + Mast)",
                    "nori_a3" => "🤖 NoriRobotics A3 (16-DOF Manipulator)",
                    "loona_petbot" => "🐾 KEYi Loona KY004 (6-DOF Petbot · loona-mcp)",
                    "yahboom_rover" => "🛞 Yahboom ROSMASTER (yahboom-mcp)",
                    _ => "🤖 Noetix Bumi (21-DOF Bipedal Humanoid)",
                };
                painter.text(hud_rect.min + egui::vec2(10.0, 10.0), egui::Align2::LEFT_TOP, bot_label, egui::FontId::proportional(13.0), cyan);
                painter.text(hud_rect.min + egui::vec2(10.0, 28.0), egui::Align2::LEFT_TOP, "● Local viewport (not a live twin)", egui::FontId::proportional(11.0), Color32::from_rgb(242, 246, 252));
                painter.text(hud_rect.min + egui::vec2(10.0, 46.0), egui::Align2::LEFT_TOP, format!("Azimuth: {:.0}° | Elev: {:.0}° | Zoom: {:.1}x", self.viewer_yaw.to_degrees(), self.viewer_pitch.to_degrees(), self.viewer_zoom), egui::FontId::proportional(10.5), Color32::from_rgb(242, 246, 252));

                // Bottom-right hint
                painter.text(vp_rect.max - egui::vec2(12.0, 12.0), egui::Align2::RIGHT_BOTTOM, "Drag: Orbit | Scroll: Zoom", egui::FontId::proportional(11.0), Color32::from_rgb(242, 246, 252));

                ui.add_space(8.0);

                if preview::urdf_path_for(&self.selected_robot).is_some() {
                    ui.horizontal(|ui| {
                        if ui.button("Reload URDF").clicked() {
                            self.urdf_joint_values.clear();
                            self.reload_urdf();
                        }
                        if let Some(path) = self.urdf_pose.as_ref().and_then(|pose| pose.get("path")).and_then(|path| path.as_str()) {
                            ui.label(path);
                        }
                    });
                    let specs: Vec<(String, f32, f32)> = self
                        .urdf_pose
                        .as_ref()
                        .and_then(|pose| pose.get("joints"))
                        .and_then(|joints| joints.as_array())
                        .map(|rows| {
                            rows.iter()
                                .filter_map(|row| {
                                    let name = row.get("name")?.as_str()?.to_string();
                                    let lower = row.get("lower")?.as_f64()? as f32;
                                    let upper = row.get("upper")?.as_f64()? as f32;
                                    Some((name, lower, upper))
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let mut dirty = false;
                    egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                        for (name, lower, upper) in &specs {
                            if let Some((_, value)) = self.urdf_joint_values.iter_mut().find(|(joint_name, _)| joint_name == name) {
                                if ui.add(egui::Slider::new(value, *lower..=*upper).text(name)).changed() {
                                    dirty = true;
                                }
                            }
                        }
                    });
                    if dirty {
                        self.repose_urdf();
                    }
                }

                // Quick CAD & Telemetry cards
                ui.columns(2, |cols| {
                    cols[0].group(|ui| {
                        ui.colored_label(cyan, "📋 CAD & Kinematics Specs:");
                        match self.selected_robot.as_str() {
                            "saschibot" => {
                                ui.label("• 01_base_deck_680x540mm.svg (18 cut profiles)");
                                ui.label("• 02_column_pedestal_flange_280x280mm.svg");
                                ui.label("• 10 STL Modules: STS3215 cradle, Robonine jaws");
                            }
                            "nori_a3" => {
                                ui.label("• nori_a3_rig.glb & nori_a3_posed.glb");
                                ui.label("• nori.expanded.urdf (Full kinematics model)");
                                ui.label("• Printables: ear-pucks.stl, RPLiDar C1 mount");
                            }
                            "loona_petbot" => {
                                ui.label("• 6-DOF: 2x BLDC Wheels, 2x Body Tilt, 2x Planetary Ears");
                                ui.label("• Compute: 5 TOPS BPU (RV1126), 2.4\" LCD, 3D ToF + 720p RGB");
                                ui.label("• Partner: Synchronized Dance with Boomy (yahboom-mcp)");
                            }
                            _ => {
                                ui.label("• Kinematics: 21-DOF Bipedal Architecture");
                                ui.label("• Height: 1200mm | Mass: 18.5kg | Orin Brain");
                                ui.label("• Topologies: 6-DOF per leg, 3-DOF per arm");
                            }
                        }
                    });

                    cols[1].group(|ui| {
                        ui.colored_label(Color32::from_rgb(16, 185, 129), "⚡ Live Hardware Telemetry:");
                        match self.selected_robot.as_str() {
                            "saschibot" => {
                                ui.label("• Protocol: Micro-ROS / STS3215 Bus");
                                ui.label("• Battery: 94.2% (LiFePO4 24V)");
                                ui.label("• Servos: 14 Channels Active (31°C avg)");
                            }
                            "nori_a3" => {
                                ui.label("• Protocol: ROS 2 DDS / Feetech");
                                ui.label("• Battery: 88.0% | LIDAR: 600 RPM Active");
                                ui.label("• Arms: 16-DOF Calibrated");
                            }
                            "loona_petbot" => {
                                ui.label("• Peer: loona-mcp (:11069) | ADB & LAN Scanner Ready");
                                ui.label("• Ports: 9676 (KY004 mTLS 1.3), 13579/24680 (0xFF..0x7F)");
                                ui.label("• Greeting: ff 00 00 00 00 00 00 00 01 7f");
                            }
                            _ => {
                                ui.label("• Protocol: rosbridge /ws (:9090)");
                                ui.label("• Brain: Jetson Orin | Wake Word: 'Bumi Bumi'");
                                ui.label("• Balance: Inverted Pendulum ZMP Ready");
                            }
                        }
                    });
                });
            }
            ActiveWorkspace::AiWorkflows => {
                ui.heading("🧠 AI Motion & Trajectory Workflows");
                ui.label("Canned keyframe workflows. No planner runs and nothing is sent to a robot or simulator; the browser viewer (Open WebGL Three.js Studio) animates them.");
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label(format!("Target Robot: {}", self.selected_robot));
                });

                ui.add_space(8.0);
                ui.columns(2, |cols| {
                    cols[0].group(|ui| {
                        ui.colored_label(cyan, "👋 Wave & Greet Workflow");
                        ui.label("Servos articulate arm to friendly greeting wave keyframe trajectory.");
                        if ui.button("▶ Dispatch Wave & Greet").clicked() {
                            self.trigger_ai_workflow("wave_and_greet");
                        }
                    });

                    cols[1].group(|ui| {
                        ui.colored_label(Color32::from_rgb(16, 185, 129), "🗺️ SLAM Explore & Map");
                        ui.label("RPLiDar active sweep + mobile base boundary traversal.");
                        if ui.button("▶ Dispatch Explore & Map").clicked() {
                            self.trigger_ai_workflow("explore_and_map");
                        }
                    });
                });

                ui.add_space(6.0);
                ui.columns(2, |cols| {
                    cols[0].group(|ui| {
                        ui.colored_label(Color32::from_rgb(245, 158, 11), "📦 Bimanual Caddy Pickup");
                        ui.label("3-stage mast extension + Robonine 84mm parallel jaw grasping.");
                        if ui.button("▶ Dispatch Caddy Dock").clicked() {
                            self.trigger_ai_workflow("bimanual_caddy_pickup");
                        }
                    });

                    cols[1].group(|ui| {
                        ui.colored_label(Color32::from_rgb(168, 85, 247), "⚖️ ZMP Stand & Balance");
                        ui.label("Inverted pendulum bipedal stabilization for humanoid locomotion.");
                        if ui.button("▶ Dispatch Stand & Balance").clicked() {
                            self.trigger_ai_workflow("stand_and_balance");
                        }
                    });
                });

                if self.selected_robot == "saschibot" {
                    ui.add_space(6.0);
                    ui.columns(2, |cols| {
                        cols[0].group(|ui| {
                            ui.colored_label(Color32::from_rgb(56, 189, 248), "Mast up and down");
                            ui.label("Telescoping column: lift_stage2 and lift_stage3 to full travel and back.");
                            if ui.button("▶ Mast up/down").clicked() {
                                self.trigger_ai_workflow("mast_up_down");
                            }
                        });
                        cols[1].group(|ui| {
                            ui.colored_label(Color32::from_rgb(236, 72, 153), "Dance");
                            ui.label("Base sway, alternating arms, mast bounce.");
                            if ui.button("▶ Dance").clicked() {
                                self.trigger_ai_workflow("dance");
                            }
                        });
                    });
                }

                if self.workflow_result.is_some() {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("🎬 Preview in 3D viewport").on_hover_text("Plays the canned keyframes on the URDF. Nothing is sent to a robot or simulator.").clicked() {
                            preview::start(self, false);
                        }
                        if ui.button("🔁 Preview (loop)").clicked() {
                            preview::start(self, true);
                        }
                    });
                }

                if let Some(ref wf) = self.workflow_result {
                    ui.add_space(10.0);
                    ui.heading("Canned keyframes (not executed)");
                    ui.group(|ui| {
                        ui.monospace(serde_json::to_string_pretty(wf).unwrap_or_default());
                    });
                }
            }
            ActiveWorkspace::CadPlans => {
                ui.heading("📐 Robot CAD Plans & Manufacturing BOM");
                ui.label("Sovereign fabrication blueprints, DXF/SVG laser sheets, 3D printable STLs, and URDF kinematics.");
                ui.separator();

                ui.horizontal(|ui| {
                    if ui.selectable_label(self.selected_robot == "saschibot", "Saschibot CAD").clicked() {
                        self.selected_robot = "saschibot".to_string();
                        self.fetch_cad();
                    }
                    if ui.selectable_label(self.selected_robot == "nori_a3", "NoriRobotics A3 CAD").clicked() {
                        self.selected_robot = "nori_a3".to_string();
                        self.fetch_cad();
                    }
                    if ui.selectable_label(self.selected_robot == "noetix_bumi", "Noetix Bumi CAD").clicked() {
                        self.selected_robot = "noetix_bumi".to_string();
                        self.fetch_cad();
                    }
                    if ui.selectable_label(self.selected_robot == "loona_petbot", "KEYi Loona (KY004) PCB & Topology").clicked() {
                        self.selected_robot = "loona_petbot".to_string();
                        self.fetch_cad();
                    }
                });

                ui.add_space(8.0);
                if let Some(ref cad) = self.cad_plan_data {
                    ui.group(|ui| {
                        ui.colored_label(cyan, format!("CAD PLAN FOR: {}", self.selected_robot.to_uppercase()));
                        ui.monospace(serde_json::to_string_pretty(cad).unwrap_or_default());
                    });
                } else {
                    ui.label("Loading CAD plan data...");
                }
                self.scad_ui.draw(ui, &self.runtime, &self.store);
            }
            ActiveWorkspace::Dashboard => {
                ui.horizontal(|ui| {
                    ui.heading("📊 Real-Time Robot Telemetry");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("⟳ Refresh").clicked() {
                            self.fetch_telemetry();
                        }
                    });
                });
                ui.separator();
                if let Some(ref telem_res) = self.telemetry_data {
                    let source = telem_res["source"].as_str().unwrap_or("studio-fixture");
                    let live = telem_res["live"].as_bool().unwrap_or(false);
                    if live {
                        ui.colored_label(Color32::from_rgb(16, 185, 129), format!("Source: {source} (live)"));
                    } else {
                        ui.colored_label(Color32::from_rgb(245, 158, 11), format!("Source: {source}"));
                    }
                    if let Some(note) = telem_res["note"].as_str() {
                        ui.label(note);
                    }
                }

                if let Some(ref telem_res) = self.telemetry_data {
                    if let Some(telem) = telem_res.get("telemetry") {
                        ui.columns(3, |cols| {
                            cols[0].group(|ui| {
                                ui.colored_label(cyan, "HARDWARE ID");
                                ui.heading(telem["hardware_id"].as_str().unwrap_or(""));
                                ui.label(match telem["is_armed"].as_bool() {
                                    Some(true) => "Armed: yes",
                                    Some(false) => "Armed: no",
                                    None => "Armed: not reported",
                                });
                            });
                            cols[1].group(|ui| {
                                ui.colored_label(Color32::from_rgb(52, 211, 153), "BATTERY LEVEL");
                                match telem["battery_percentage"].as_f64() {
                                    Some(pct) => ui.heading(format!("{pct:.1}%")),
                                    None => ui.heading("not reported"),
                                };
                                if let Some(volts) = telem.get("voltage").and_then(|v| v.as_f64()) {
                                    ui.label(format!("Voltage: {volts:.2} V"));
                                } else {
                                    ui.label("Voltage: not reported");
                                }
                            });
                            cols[2].group(|ui| {
                                ui.colored_label(Color32::from_rgb(251, 191, 36), "SAFETY STATUS");
                                let stopped = telem["emergency_stopped"].as_bool().unwrap_or(false);
                                if stopped {
                                    ui.colored_label(red_estop, "⛔ ESTOP ACTIVE");
                                } else {
                                    ui.colored_label(Color32::from_rgb(52, 211, 153), "✔ PERIMETER CLEAR");
                                }
                            });
                        });

                        ui.add_space(8.0);
                        ui.strong("Motor Joint Temperatures (°C):");
                        if let Some(temps) = telem["motor_temperatures_c"].as_array() {
                            ui.horizontal(|ui| {
                                for (i, t) in temps.iter().enumerate() {
                                    ui.group(|ui| {
                                        ui.label(format!("M{}", i + 1));
                                        ui.colored_label(ui.visuals().text_color(), format!("{:.1}°", t.as_f64().unwrap_or(0.0)));
                                    });
                                }
                            });
                        }
                    } else {
                        ui.monospace(serde_json::to_string_pretty(telem_res).unwrap_or_default());
                    }
                }
            }
            ActiveWorkspace::TeleopControl => {
                ui.heading("🎮 Virtual Teleop & Twist Velocity Dispatch");
                ui.label("Control mobile robot bases with linear surge and angular yaw commands.");
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("Linear X (Forward/Reverse):");
                    ui.add(egui::Slider::new(&mut self.linear_x, -1.5..=1.5).suffix(" m/s"));
                });
                ui.horizontal(|ui| {
                    ui.label("Linear Y (Strafe Left/Right):");
                    ui.add(egui::Slider::new(&mut self.linear_y, -1.0..=1.0).suffix(" m/s"));
                });
                ui.horizontal(|ui| {
                    ui.label("Angular Z (Yaw Turn):");
                    ui.add(egui::Slider::new(&mut self.angular_z, -std::f32::consts::PI..=std::f32::consts::PI).suffix(" rad/s"));
                });

                ui.add_space(8.0);
                ui.checkbox(&mut self.teleop_confirm, "Confirm hardware motion (required for Yahboom)");
                ui.horizontal(|ui| {
                    if ui.button(egui::RichText::new("🚀 Dispatch Velocity").color(cyan).strong()).clicked() {
                        self.send_teleop();
                    }
                    if ui.button("⏹ Zero Stop").clicked() {
                        self.linear_x = 0.0;
                        self.linear_y = 0.0;
                        self.angular_z = 0.0;
                        self.send_teleop();
                    }
                });
            }
            ActiveWorkspace::KinematicsStudio => {
                ui.heading("📐 Kinematics & Reachability Studio");
                ui.label("Inspect URDF joint limits, compute forward kinematics, and validate target workspaces.");
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("Target Position (m):");
                    ui.add(egui::DragValue::new(&mut self.target_x).speed(0.01).prefix("X: "));
                    ui.add(egui::DragValue::new(&mut self.target_y).speed(0.01).prefix("Y: "));
                    ui.add(egui::DragValue::new(&mut self.target_z).speed(0.01).prefix("Z: "));

                    if ui.button("🔍 Check Reachability").clicked() {
                        self.validate_reachability();
                    }
                });

                if let Some(ref reach) = self.reachability_result {
                    ui.add_space(6.0);
                    if reach["reachable"] == true {
                        ui.colored_label(Color32::from_rgb(52, 211, 153), "✔ Target coordinates within valid collision-free kinematic envelope");
                    } else {
                        ui.colored_label(red_estop, format!("✖ Invalid Pose: {}", reach["error"].as_str().unwrap_or("Out of bounds")));
                    }
                }
            }
            ActiveWorkspace::YahboomDeck => {
                ui.heading("Yahboom deck");
                ui.label("Talks to yahboom-mcp on :10892. Motion verbs do nothing until confirm is ticked. Stop always posts.");
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Probe peers").clicked() {
                        self.fetch_peers();
                        self.fetch_telemetry();
                    }
                    if ui.button("Read battery / IMU").clicked() {
                        self.yahboom_op("read_all", false);
                    }
                    if ui.button("Stop").clicked() {
                        self.yahboom_op("stop_all", true);
                    }
                });
                ui.checkbox(&mut self.teleop_confirm, "Confirm motion");
                ui.horizontal(|ui| {
                    let go = self.teleop_confirm;
                    if ui.button("Forward").clicked() {
                        self.yahboom_op("forward", go);
                    }
                    if ui.button("Back").clicked() {
                        self.yahboom_op("backward", go);
                    }
                    if ui.button("Left").clicked() {
                        self.yahboom_op("turn_left", go);
                    }
                    if ui.button("Right").clicked() {
                        self.yahboom_op("turn_right", go);
                    }
                });
                if let Some(note) = self.telemetry_data.as_ref().and_then(|v| v.get("note")).and_then(|n| n.as_str()) {
                    ui.label(note);
                }
                if let Some(ref peer) = self.peer_snapshot {
                    ui.add_space(6.0);
                    ui.strong("Peer probe");
                    ui.group(|ui| {
                        ui.monospace(serde_json::to_string_pretty(peer).unwrap_or_default());
                    });
                }
                if let Some(ref result) = self.yahboom_result {
                    ui.add_space(6.0);
                    ui.strong("Last yahboom-mcp result");
                    ui.group(|ui| {
                        ui.monospace(serde_json::to_string_pretty(result).unwrap_or_default());
                    });
                }
            }
            ActiveWorkspace::VlaStudio => {
                ui.heading("VLA studio");
                ui.label("Reads vla-mcp on :11024. Prepare calls stay inside the whitelist (health, infer_prepare, list). Training launch is rejected.");
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Refresh snapshot").clicked() {
                        self.fetch_vla();
                    }
                    if ui.button("Wall-OSS health").clicked() {
                        self.vla_prepare("vla_wall", "health");
                    }
                    if ui.button("X-VLA health (raspbot)").clicked() {
                        self.vla_prepare("vla_xvla", "health");
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Task hint");
                    ui.add(egui::TextEdit::singleline(&mut self.vla_task_hint).desired_width(360.0));
                    if ui.button("Prepare Wall-OSS inference").clicked() {
                        self.vla_prepare("vla_wall", "infer_prepare");
                    }
                });
                if let Some(ref snap) = self.vla_snapshot {
                    ui.add_space(6.0);
                    if snap.get("reachable").and_then(|v| v.as_bool()).unwrap_or(false) {
                        ui.colored_label(Color32::from_rgb(16, 185, 129), "vla-mcp reachable");
                    } else {
                        ui.colored_label(Color32::from_rgb(245, 158, 11), "vla-mcp offline");
                    }
                    if let Some(items) = snap.get("episodes").and_then(|ep| ep.get("items")).and_then(|items| items.as_array()) {
                        let needle = if self.selected_robot.contains("nori") { "nori" } else { self.selected_robot.as_str() };
                        ui.strong(format!("Episodes ({})", items.len()));
                        for item in items.iter().take(12) {
                            let source = item.get("source").and_then(|v| v.as_str()).unwrap_or("");
                            let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("");
                            let created = item.get("created_at").and_then(|v| v.as_str()).unwrap_or("");
                            let tagged = source.to_ascii_lowercase().contains(&needle.to_ascii_lowercase());
                            let line = format!("{id}  {source}  {created}");
                            if tagged {
                                ui.colored_label(Color32::from_rgb(16, 185, 129), line);
                            } else {
                                ui.label(line);
                            }
                        }
                    }
                    if let Some(summary) = snap.get("summary") {
                        ui.group(|ui| {
                            ui.monospace(serde_json::to_string_pretty(summary).unwrap_or_default());
                        });
                    } else {
                        ui.group(|ui| {
                            ui.monospace(serde_json::to_string_pretty(snap).unwrap_or_default());
                        });
                    }
                }
                if let Some(ref result) = self.vla_result {
                    ui.add_space(6.0);
                    ui.strong("Last vla-mcp call");
                    ui.group(|ui| {
                        ui.monospace(serde_json::to_string_pretty(result).unwrap_or_default());
                    });
                }
            }
            ActiveWorkspace::IntentStudio => {
                intent_ui::render(self, ui);
            }
            ActiveWorkspace::FleetStatus => {
                fleet_ui::render(self, ui);
                ui.add_space(10.0);
                ui.separator();
                ui.group(|ui| {
                    ui.colored_label(cyan, "isaac-mcp :11049");
                    ui.label("Probe is read-only. Start posts /api/jobs/start only after confirm.");
                    ui.horizontal(|ui| {
                        if ui.button("Probe Isaac").clicked() {
                            self.fetch_isaac();
                        }
                        ui.label("Scene");
                        ui.add(egui::TextEdit::singleline(&mut self.isaac_scene).desired_width(180.0));
                        ui.checkbox(&mut self.isaac_confirm, "Confirm start");
                        if ui.button("Start job").clicked() {
                            self.start_isaac();
                        }
                    });
                    if let Some(ref isaac) = self.isaac_result {
                        ui.monospace(serde_json::to_string_pretty(isaac).unwrap_or_default());
                    }
                });
                ui.add_space(6.0);

                let robots = [
                    ("saschibot", "Saschibot Mobile Service Bot P6", "Mobile Bimanual", "14-DOF", "studio fixture, hardware in design"),
                    ("nori_a3", "NoriRobotics A3 Mobile Manipulator", "Wheeled Arm", "16-DOF", "studio fixture, no hardware yet (norirobotics-mcp)"),
                    ("noetix_bumi", "Noetix Bumi Humanoid", "Biped Humanoid", "21-DOF", "studio fixture, no hardware yet (bumi-mcp)"),
                    ("loona_petbot", "KEYi Tech Loona Petbot (KY004)", "Expressive Petbot", "6-DOF", "loona-mcp :11069"),
                    ("unitree_go2", "Unitree Go2", "Quadruped", "12-DOF", "studio fixture; walks in MuJoCo from Fleet, mujoco"),
                    ("yahboom_rover", "Yahboom Raspbot (Boomy)", "Rover", "4-DOF", "yahboom-mcp :10892"),
                    ("craftarm_6dof", "CraftArm Industrial Manipulator", "Arm", "6-DOF", "studio fixture, no hardware"),
                ];

                for (id, name, cat, dof, proto) in robots {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            let is_sel = self.selected_robot == id;
                            if is_sel {
                                ui.colored_label(cyan, format!("● ACTIVE: {name}"));
                            } else {
                                ui.colored_label(ui.visuals().text_color(), name);
                            }
                            ui.label(format!("• {cat} • {dof} • {proto}"));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.selectable_label(is_sel, if is_sel { "Selected" } else { "Select" }).clicked() {
                                    self.selected_robot = id.to_string();
                                    self.fetch_telemetry();
                                }
                            });
                        });
                    });
                }
            }
        });

        // Modal: Basic Auth Login
        if self.show_auth_modal {
            egui::Window::new("🔐 Teleoperation Security Auth")
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.label("Authenticate for Tele-Op & Actuator override:");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("User:");
                        ui.text_edit_singleline(&mut self.auth_username);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Pass:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.auth_password_input)
                                .password(true),
                        );
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Confirm").clicked() && !self.auth_username.is_empty() {
                            self.is_authenticated = true;
                            self.show_auth_modal = false;
                            self.status_message = format!("Signed in as {}", self.auth_username);
                        }
                        if ui.button("Cancel").clicked() {
                            self.show_auth_modal = false;
                        }
                    });
                });
        }

        help_ui::render_help_center(self, ui.ctx());
        help_ui::render_command_palette(self, ui.ctx());
        help_ui::render_shortcuts_dialog(self, ui.ctx());
    }
}

/// Status line after an e-stop: says who acknowledged, never claims more.
fn estop_status_message(res: &serde_json::Value) -> String {
    let acked: Vec<&str> = res["acknowledged_by"]
        .as_array()
        .map(|rows| rows.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default();
    if acked.is_empty() {
        "E-STOP sent: no peer acknowledged (no live robot reachable). Sliders zeroed.".to_string()
    } else {
        format!(
            "E-STOP acknowledged by {}. Sliders zeroed.",
            acked.join(", ")
        )
    }
}

/// The browser viewer ships inside the binary, so no repo checkout or install path is needed.
const BUNDLED_VIEWER_HTML: &str = include_str!("../../../web/three_viewer.html");

/// Write the bundled viewer to the temp dir and return its path.
fn write_bundled_viewer() -> std::io::Result<std::path::PathBuf> {
    let path = std::env::temp_dir().join("robotcraft-three-viewer.html");
    std::fs::write(&path, BUNDLED_VIEWER_HTML)?;
    Ok(path)
}

pub(crate) fn build_profile() -> &'static str {
    if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    }
}

pub(crate) fn binary_path() -> String {
    std::env::current_exe()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|_| "unavailable".to_string())
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let rt = Arc::new(Runtime::new().unwrap_or_else(|e| {
        eprintln!("Failed to init tokio runtime: {e}");
        std::process::exit(1);
    }));

    robotcraft_core::audit::set_surface("studio");
    let (store, store_warning) = robotcraft_core::audit::open_store();
    let store = Arc::new(store);
    if let Some(warning) = &store_warning {
        eprintln!("[robotcraft] audit log kept in memory only: {warning}");
    }

    // Headless smoke test (CRAFT_MENU_BAR_STANDARD 2B.1 & 2B.3)
    if args.contains(&"--smoke".to_string()) {
        println!("[robotcraft] Running headless smoke verification...");
        let missing = help_ui::missing_help_sections();
        if !missing.is_empty() {
            eprintln!(
                "[robotcraft] Smoke FAILED: HELP.md is missing required sections: {}",
                missing.join(", ")
            );
            std::process::exit(1);
        }
        let status = rt.block_on(dispatch(Command::Status, &store));
        println!("[robotcraft] Smoke OK (HELP.md 7/7 sections): {status}");
        return Ok(());
    }

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(Vec2::new(1024.0, 720.0))
            .with_title(format!("RobotCraft Studio v{APP_VERSION}")),
        ..Default::default()
    };

    eframe::run_native(
        "RobotCraft Studio",
        native_options,
        Box::new(move |_cc| {
            let mut gui = RobotCraftGui::new(store, rt);
            if let Some(warning) = store_warning {
                gui.status_message = format!("Audit log kept in memory only: {warning}");
            }
            Ok(Box::new(gui))
        }),
    )
}

fn robotcraft_user_guide_url() -> String {
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent();
        for _ in 0..4 {
            if let Some(d) = dir {
                let candidate = d.join("docs").join("guide").join("index.md");
                if candidate.is_file() {
                    let normalized = candidate.to_string_lossy().replace('\\', "/");
                    return format!("file:///{normalized}");
                }
                dir = d.parent();
            } else {
                break;
            }
        }
    }
    "https://github.com/sandraschi/robotcraft/blob/main/docs/guide/index.md".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_gui() -> RobotCraftGui {
        let rt = Arc::new(Runtime::new().unwrap_or_else(|_| std::process::exit(1)));
        let store =
            Arc::new(DatabaseStore::open_in_memory().unwrap_or_else(|_| std::process::exit(1)));
        RobotCraftGui::new(store, rt)
    }

    #[test]
    fn gui_initializes_with_default_dojo_and_telemetry() {
        let app = test_gui();
        assert_eq!(app.selected_robot, "saschibot");
        assert_eq!(app.dojo_lidar_rays, 72);
        assert!(app.telemetry_data.is_some());
        assert!(app.cad_plan_data.is_some());
    }

    #[test]
    fn gui_triggers_ai_workflows_and_estop() {
        let mut app = test_gui();
        app.trigger_ai_workflow("explore_and_map");
        assert!(app.workflow_result.is_some());
        app.trigger_estop();
        assert_eq!(app.linear_x, 0.0);
        assert_eq!(app.angular_z, 0.0);
    }

    #[test]
    fn mast_preview_poses_the_saschibot_urdf_without_sending_anything() {
        let mut app = test_gui();
        app.selected_robot = "saschibot".to_string();
        app.trigger_ai_workflow("mast_up_down");
        assert_eq!(
            app.workflow_result.as_ref().map(|r| r["executed"].clone()),
            Some(serde_json::json!(false))
        );
        preview::start(&mut app, true);
        assert!(app.preview.is_some());
        assert_eq!(app.urdf_robot, "saschibot");
        assert!(app.urdf_model.is_some());
        let ctx = egui::Context::default();
        preview::tick(&mut app, &ctx);
        let links = app
            .urdf_pose
            .as_ref()
            .and_then(|p| p["links"].as_array().map(|a| a.len()))
            .unwrap_or(0);
        assert!(links > 10, "links {links}");
        assert!(app
            .urdf_joint_values
            .iter()
            .any(|(n, _)| n == "lift_stage3"));
        assert_eq!(app.active_workspace, ActiveWorkspace::ThreeJsViewer);
    }

    #[test]
    fn estop_message_never_claims_an_unacknowledged_stop() {
        let none = serde_json::json!({ "acknowledged_by": [] });
        assert!(estop_status_message(&none).contains("no peer acknowledged"));
        let yahboom = serde_json::json!({ "acknowledged_by": ["yahboom-mcp"] });
        assert!(estop_status_message(&yahboom).contains("acknowledged by yahboom-mcp"));
    }

    #[test]
    fn bundled_viewer_is_written_to_temp() {
        assert!(BUNDLED_VIEWER_HTML.contains("<html"));
        let written = write_bundled_viewer();
        assert!(written.is_ok());
        if let Ok(path) = written {
            assert!(path.starts_with(std::env::temp_dir()));
            assert_eq!(
                std::fs::read_to_string(&path).ok().as_deref(),
                Some(BUNDLED_VIEWER_HTML)
            );
        }
    }

    #[test]
    fn gui_switches_to_apartment_dojo_2d_and_updates_pose() {
        let mut app = test_gui();
        app.active_workspace = ActiveWorkspace::ApartmentDojo2D;
        app.dojo_robot_x = 3.0;
        app.dojo_robot_y = 4.0;
        assert_eq!(app.active_workspace, ActiveWorkspace::ApartmentDojo2D);
    }

    #[test]
    fn help_md_satisfies_craft_menu_bar_standard_seven_sections() {
        let missing = help_ui::missing_help_sections();
        assert!(missing.is_empty(), "HELP.md missing sections: {missing:?}");
        let parsed = help_ui::parse_help_md(help_ui::HELP_MD);
        let usage = parsed
            .get("Usage (GUI, CLI & MCP)")
            .map(String::as_str)
            .unwrap_or("");
        assert!(usage.contains("### In the window"));
        assert!(usage.contains("### On the command line"));
        assert!(usage.contains("### For agents (MCP)"));
        assert!(
            parsed.contains_key("References & Bibliography"),
            "HELP.md should keep References & Bibliography in its own ## section"
        );
    }

    #[test]
    fn help_tabs_cover_all_seven_sections_and_special_tabs() {
        let keys: Vec<&str> = help_ui::HelpTab::all()
            .iter()
            .filter_map(|t| t.help_section_key())
            .collect();
        assert_eq!(keys, help_ui::HELP_SECTIONS);
    }
}
