//! RobotCraft Core Library & Universal Command Bus.
//!
//! Provides robotics telemetry, kinematics solvers, trajectory execution,
//! and emergency safety stops across native desktop GUI, CLI, and MCP stdio.
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(clippy::unimplemented)]
#![deny(clippy::todo)]

pub mod audit;
pub mod dojo2d;
pub mod go2;
pub mod hil;
pub mod i18n;
pub mod intent;
pub mod keyframes;
pub mod kinematics;
pub mod lidar;
pub mod model3d;
pub mod saschibot;
pub mod scad;
pub mod settings;
pub mod sim;
pub mod skills;
pub mod urdf;

use crate::kinematics::KinematicsSolver;
use databasecraft_store::DatabaseStore;
use robotcraft_hal::peers;
use robotcraft_hal::{HardwareAdapter, HardwareKind};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const CONTROL_PORT: u16 = 14116;
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "command", content = "params")]
pub enum Command {
    Status,
    ListRobots,
    GetTelemetry {
        robot_id: String,
    },
    TeleopTwist {
        linear_x: f32,
        linear_y: f32,
        angular_z: f32,
        robot_id: String,
        confirm: bool,
    },
    GetRobotModel,
    GetRobotModelById {
        robot_id: String,
    },
    GetRobotCadPlan {
        robot_id: String,
    },
    RunAiBehaviorWorkflow {
        robot_id: String,
        workflow_type: String, // "explore_and_map", "wave_and_greet", "bimanual_caddy_pickup", "stand_and_balance"
    },
    CalculateFk {
        joint_angles: Vec<f32>,
    },
    ValidatePose {
        x: f32,
        y: f32,
        z: f32,
    },
    EmergencyStop {
        reason: String,
    },
    /// Probe yahboom-mcp (:10892) and vla-mcp (:11024). Does not move hardware.
    ProbePeers,
    /// `yahboom_tool` via POST /api/v1/control/tool. Motion verbs require `confirm`.
    YahboomCall {
        operation: String,
        param1: Option<String>,
        confirm: bool,
    },
    /// Call a `loona-mcp` (:11069) tool via POST /api/tools/{tool}/call.
    /// Frame replay / mTLS / shell write ops require `confirm=true`.
    LoonaCall {
        tool: String,
        operation: String,
        host: Option<String>,
        payload_hex: Option<String>,
        confirm: bool,
    },
    /// Read vla-mcp status, tool list, and fleet bridge. Does not run training.
    VlaSnapshot,
    /// Whitelisted read/prepare calls into POST /api/v1/control/{tool}.
    VlaCall {
        tool: String,
        operation: String,
        task_hint: Option<String>,
        target: Option<String>,
        model_key: Option<String>,
        confirm: bool,
    },
    /// Pose links from a URDF file. Empty path loads the Nori expanded URDF.
    UrdfPose {
        path: String,
        joints: Vec<(String, f32)>,
    },
    /// isaac-mcp health and scene list. Does not start a simulation.
    IsaacSnapshot,
    /// POST /api/jobs/start. Requires confirm.
    IsaacStart {
        scene_name: String,
        confirm: bool,
    },
    /// Return the 2D Vienna Altbau Apartment Floorplan Digital Twin.
    FloorplanTwin,
    /// Cast 360-degree 2D LIDAR rays from (x, y, yaw_deg) against the floorplan walls & furniture.
    SimulateLidarScan {
        x: f32,
        y: f32,
        yaw_deg: f32,
        rays: usize,
        max_range_m: f32,
    },
    /// Occupancy-grid A* patrol path planner with robot footprint clearance.
    PlanPatrolPath {
        robot_id: String,
        start_x: f32,
        start_y: f32,
        goal_x: f32,
        goal_y: f32,
    },
    /// Check all apartment doorways against the selected robot's physical footprint width.
    CheckDoorwayClearance {
        robot_id: String,
    },
    /// One registry peer: spec, live probe, recent state changes.
    PeerDetail {
        id: String,
    },
    /// GET one of the peer's whitelisted read paths. Never posts.
    PeerGet {
        id: String,
        read: String,
    },
    /// Newest entries of the persistent audit log.
    AuditLog {
        limit: usize,
    },
    /// Saschibot design data (arm, lift, base, head, dock, gripper, bom, makerspace, all).
    SaschibotSpec {
        subsystem: String,
    },
    /// Run a bundled MJCF (saschibot, or unitree_go2 walking) in mujoco-mcp for a moment and
    /// return the pose. Needs confirm.
    SimStep {
        #[serde(default)]
        robot: String,
        seconds: f32,
        confirm: bool,
    },
    /// IDEAI (Intent-Driven Embodied AI) commitment lifecycle operations.
    Intent {
        action: intent::model::IntentAction,
    },
    /// Direct USB YDLIDAR probe (in-process Rust driver; no peer server needed).
    LidarStatus {
        #[serde(default)]
        port: Option<String>,
    },
    /// Direct USB YDLIDAR single 360-degree scan (degrees / millimetres).
    LidarScan {
        #[serde(default)]
        port: Option<String>,
        #[serde(default = "default_lidar_timeout_s")]
        timeout_s: f32,
    },
    /// Direct USB YDLIDAR zone watch: waits for a change relative to the baseline rotation.
    LidarWatch {
        #[serde(default)]
        port: Option<String>,
        #[serde(default = "default_lidar_zone_name")]
        zone: String,
        angle_min: f32,
        angle_max: f32,
        #[serde(default)]
        dist_min_mm: f32,
        #[serde(default)]
        dist_max_mm: f32,
        #[serde(default = "default_lidar_watch_timeout_s")]
        timeout_s: f32,
        #[serde(default = "default_lidar_tolerance_mm")]
        tolerance_mm: f32,
    },
    /// Probe local OpenSCAD CLI and BOSL2 library availability plus discovered `.scad` parts.
    ScadStatus,
    /// List parametric OpenSCAD / BOSL2 `.scad` parts in `assets/` with parsed parameters.
    ScadList {
        #[serde(default)]
        robot_id: Option<String>,
    },
    /// Validate a `.scad` file and its BOSL2 includes via temporary CSG evaluation (read-only).
    ScadCheck {
        source: String,
        #[serde(default)]
        params: BTreeMap<String, String>,
    },
    /// Plan or execute an OpenSCAD render (STL, 3MF, DXF, SVG, PNG, OFF, CSG). Writes only with `confirm=true`.
    ScadRender {
        source: String,
        #[serde(default)]
        output: Option<String>,
        #[serde(default)]
        format: Option<String>,
        #[serde(default)]
        params: BTreeMap<String, String>,
        #[serde(default)]
        confirm: bool,
    },
}

fn default_lidar_timeout_s() -> f32 {
    3.0
}

fn default_lidar_watch_timeout_s() -> f32 {
    10.0
}

fn default_lidar_tolerance_mm() -> f32 {
    150.0
}

fn default_lidar_zone_name() -> String {
    "zone".to_string()
}

/// The command bus. Gated and stop commands are written to the audit log, whatever the result.
pub async fn dispatch(cmd: Command, store: &DatabaseStore) -> Value {
    let audited = audit::audit_meta(&cmd).is_some();
    let kept = if audited { Some(cmd.clone()) } else { None };
    let mut result = dispatch_inner(cmd, store).await;
    if let Some(cmd) = kept {
        if let Err(err) = audit::record(store, &cmd, &result) {
            if let Some(obj) = result.as_object_mut() {
                obj.insert("audit_error".to_string(), json!(err));
            }
        }
    }
    result
}

async fn dispatch_inner(cmd: Command, store: &DatabaseStore) -> Value {
    match cmd {
        Command::Status => {
            json!({
                "app": "robotcraft",
                "version": APP_VERSION,
                "control_port": CONTROL_PORT,
                "status": "ready",
                "active_drivers": ["Yahboom_MCP", "Loona_MCP", "Open_Drone_MCP", "VLA_MCP", "Isaac_MCP"],
                "peers": {
                    "yahboom_mcp": peers::yahboom_base(),
                    "loona_mcp": peers::loona_base(),
                    "open_drone_mcp": peers::open_drone_base(),
                    "vla_mcp": peers::vla_base(),
                    "isaac_mcp": peers::isaac_base()
                },
                "success": true
            })
        }
        Command::ListRobots => {
            json!({
                "success": true,
                "available_robots": [
                    { "id": "saschibot", "name": "Saschibot Mobile Service Bot P6", "dof": 14, "protocol": "studio fixture, no transport", "hardware": "in design", "has_cad": true, "has_three_js": true },
                    { "id": "nori_a3", "name": "NoriRobotics A3 Mobile Manipulator", "dof": 16, "protocol": "studio fixture; norirobotics-mcp :11970 not wired yet", "hardware": "absent", "has_cad": true, "has_three_js": true },
                    { "id": "noetix_bumi", "name": "Noetix Bumi Humanoid Robot", "dof": 21, "protocol": "studio fixture; bumi-mcp :10774 not wired yet", "hardware": "absent", "has_cad": true, "has_three_js": true },
                    { "id": "loona_petbot", "name": "KEYi Tech Loona Petbot (KY004)", "dof": 6, "protocol": "loona-mcp :11069 (KY004 mTLS :9676 / Binary :13579)", "has_cad": true, "has_three_js": true, "peer": "loona-mcp" },
                    { "id": "unitree_go2", "name": "Unitree Go2 Quadruped", "dof": 12, "protocol": "studio fixture; sim_step walks a Go2-class model in mujoco-mcp", "hardware": "absent", "has_cad": false, "has_three_js": true },
                    { "id": "yahboom_rover", "name": "Yahboom ROSMASTER X3 Rover", "dof": 4, "protocol": "yahboom-mcp :10892", "has_cad": false, "has_three_js": true, "peer": "yahboom-mcp" },
                    { "id": "craftarm_6dof", "name": "CraftArm Industrial 6-DOF Manipulator", "dof": 6, "protocol": "studio fixture, no transport", "hardware": "none", "has_cad": true, "has_three_js": true },
                    { "id": "tello_class_aerial", "name": "Ryze Tello Class Aerial (thin UDP)", "dof": 4, "protocol": "open-drone-mcp :11222 (MCP + safety harness)", "has_cad": false, "has_three_js": false, "peer": "open-drone-mcp" }
                ]
            })
        }
        Command::GetTelemetry { robot_id } => {
            if peers::is_yahboom_id(&robot_id) {
                yahboom_telemetry_response()
            } else if peers::is_loona_id(&robot_id) {
                loona_telemetry_response()
            } else if peers::is_open_drone_id(&robot_id) {
                open_drone_telemetry_response()
            } else {
                fixture_telemetry(&robot_id)
            }
        }
        Command::TeleopTwist {
            linear_x,
            linear_y,
            angular_z,
            robot_id,
            confirm,
        } => dispatch_twist(robot_id, linear_x, linear_y, angular_z, confirm),
        Command::GetRobotModel => {
            let model = KinematicsSolver::default_6dof_manipulator();
            json!({
                "success": true,
                "model": model
            })
        }
        Command::GetRobotModelById { robot_id } => {
            let model = match robot_id.to_lowercase().as_str() {
                "saschibot" | "saschi" | "saschirob" => KinematicsSolver::saschibot_model(),
                "nori_a3" | "nori" | "norirobotics" => KinematicsSolver::nori_a3_model(),
                "noetix_bumi" | "bumi" | "noetix" => KinematicsSolver::noetix_bumi_model(),
                "yahboom_rover" | "yahboom" | "raspbot" | "boomy" | "rosmaster" => {
                    KinematicsSolver::yahboom_rover_model()
                }
                "loona_petbot" | "loona" | "petbot" | "ky004" | "keyi_loona" => {
                    KinematicsSolver::loona_petbot_model()
                }
                _ => KinematicsSolver::default_6dof_manipulator(),
            };
            json!({
                "success": true,
                "robot_id": robot_id,
                "model": model
            })
        }
        Command::GetRobotCadPlan { robot_id } => match robot_id.to_lowercase().as_str() {
            "saschibot" | "saschi" | "saschirob" => {
                json!({
                    "success": true,
                    "robot_id": "saschibot",
                    "cad_type": "URDF_DXF_SVG_STL",
                    "asset_root": "assets/saschibot/fabrication",
                    "paths_relative_to": "robotcraft repository root",
                    "urdf_path": saschibot::URDF_REPO_PATH,
                    "urdf_builtin": saschibot::BUILTIN_URDF_PATH,
                    "glb": "assets/saschibot/models/gltf/saschirob.glb",
                    "base_deck": "assets/saschibot/fabrication/dxf_svg/01_base_deck_680x540mm.svg",
                    "flange_plate": "assets/saschibot/fabrication/dxf_svg/02_column_pedestal_flange_280x280mm.svg",
                    "visor_bezel": "assets/saschibot/fabrication/dxf_svg/03_head_visor_bezel_180x110mm.svg",
                    "dock_plate": "assets/saschibot/fabrication/dxf_svg/04_dock_pad_and_tag_plate_600x600mm.svg",
                    "stl_parts": [
                        "assets/saschibot/fabrication/stl/01_sts3215_bench_test_mount.stl",
                        "assets/saschibot/fabrication/stl/02_robonine_parallel_gripper_base.stl",
                        "assets/saschibot/fabrication/stl/03_robonine_parallel_finger_pair.stl",
                        "assets/saschibot/fabrication/stl/04_landscape_head_shell_130x210x150mm.stl",
                        "assets/saschibot/fabrication/stl/05_wheel_arch_fender_200mm.stl",
                        "assets/saschibot/fabrication/stl/06_column_pinch_guard_collar.stl",
                        "assets/saschibot/fabrication/stl/07_front_anti_tip_horn_pair.stl",
                        "assets/saschibot/fabrication/stl/08_wrist_micro_cam_ring_mount.stl",
                        "assets/saschibot/fabrication/stl/09_base_modular_caddy_receiver_bracket_pair.stl",
                        "assets/saschibot/fabrication/stl/10_easy_grip_tool_and_spray_adapter.stl"
                    ],
                    "scad_engine": "OpenSCAD + BOSL2",
                    "scad_parts": [
                        "assets/saschibot/fabrication/scad/01_sts3215_servo_mount.scad",
                        "assets/saschibot/fabrication/scad/02_lidar_puck_riser.scad",
                        "assets/saschibot/fabrication/scad/03_parallel_gripper_finger.scad",
                        "assets/saschibot/fabrication/scad/04_cable_chain_bracket.scad"
                    ],
                    "source_repo": "rust-saschirob-mcp (archived) a1a4d4c; see assets/saschibot/PROVENANCE.md"
                })
            }
            "nori_a3" | "nori" | "norirobotics" => {
                json!({
                    "success": true,
                    "robot_id": "nori_a3",
                    "cad_type": "URDF_STEP_STL_GLB",
                    "rig_glb": "models/nori_description/nori_a3_rig.glb",
                    "posed_glb": "models/nori_description/nori_a3_posed.glb",
                    "urdf_path": "models/nori_description/urdf/nori.expanded.urdf",
                    "step_attachments": [
                        "models/nori-printables/a3/gripper-attachment-points/gripper-attachment-points.step",
                        "models/nori-printables/a3/gripper-attachment-points/gripper-attachment-points.stl"
                    ],
                    "stl_printables": [
                        "models/nori-printables/a3/ear-pucks/ear-pucks.stl",
                        "models/nori-printables/a3/head-pegs/head-pegs.stl",
                        "models/nori_description/meshes/visual/base_shell.stl",
                        "models/nori_description/meshes/visual/shoulder_pitch.stl",
                        "models/nori_description/meshes/visual/bicep_yaw.stl",
                        "models/nori_description/meshes/visual/elbow_pitch.stl",
                        "models/nori_description/meshes/visual/wrist_pitch.stl",
                        "models/nori_description/meshes/visual/wrist_roll.stl",
                        "models/nori_description/meshes/visual/gripper_l.stl",
                        "models/nori_description/meshes/visual/RPLiDarC1.stl"
                    ],
                    "source_repo": "norirobotics-mcp/models"
                })
            }
            "noetix_bumi" | "bumi" | "noetix" => {
                json!({
                    "success": true,
                    "robot_id": "noetix_bumi",
                    "cad_type": "VENDOR_SPEC_KINEMATIC_TOPOLOGY",
                    "kinematic_architecture": "21-DOF Full Bipedal Humanoid (Lite/Air/Pro/Max/EDU)",
                    "dimensions": "Height: 1200mm, Weight: 18.5kg, Payload: 3.5kg per arm",
                    "joint_structure": {
                        "legs": ["left/right hip pitch/roll", "knee", "ankle pitch/roll", "toe"],
                        "torso": ["lumbar pitch/yaw"],
                        "arms": ["left/right shoulder", "elbow", "wrist"],
                        "head": ["head yaw", "head pitch", "RGB stereo camera mount"]
                    },
                    "cad_plans_status": "Proprietary vendor injection-mold CAD; sovereign kinematics & URDF topology extracted in RobotCraft",
                    "rosbridge_endpoint": "ws://bumi.local:9090 (/joint_states, /imu/data, /battery_state)"
                })
            }
            "loona_petbot" | "loona" | "petbot" | "ky004" | "keyi_loona" => {
                json!({
                    "success": true,
                    "robot_id": "loona_petbot",
                    "cad_type": "TEARDOWN_PCB_PINOUT_6DOF_TOPOLOGY",
                    "kinematic_architecture": "6-DOF Expressive Petbot (2x BLDC Wheels, 2x Brushed Body Posture, 2x Planetary Gear Ears)",
                    "compute_and_sensors": "Suspected Rockchip RV1126 (5 TOPS BPU, 2GB LPDDR4, 8GB eMMC), 2.4-inch LCD Eyes, 720p RGB + 3D ToF Depth, 4-Mic Array",
                    "network_ports_ky004": {
                        "tcp_5555": "Wireless Android Debug Bridge (ADB)",
                        "tcp_9676": "TLS 1.3 Control & API (CN=KY004, O=KEYi, enforces mTLS client cert)",
                        "tcp_13579_24680_49152": "Raw TCP Binary Streams (10-byte greeting: ff 00 00 00 00 00 00 00 01 7f)"
                    },
                    "joint_structure": {
                        "wheels": ["wheel_left_bldc (3-phase + Hall)", "wheel_right_bldc (3-phase + Hall)"],
                        "body": ["body_pitch_joint (H-bridge + encoder)", "body_lift_joint (H-bridge + encoder)"],
                        "ears": ["ear_left_planetary (2-pin JST)", "ear_right_planetary (2-pin JST)"]
                    },
                    "source_repo": "loona-mcp (docs/WIFI_PROTOCOL.md and docs/PINOUT.md)"
                })
            }
            _ => {
                json!({
                    "success": false,
                    "error": format!("No CAD plan available for {robot_id}")
                })
            }
        },
        Command::RunAiBehaviorWorkflow {
            robot_id,
            workflow_type,
        } => {
            let robot = robot_id.to_lowercase();
            let trajectory = match (robot.as_str(), workflow_type.as_str()) {
                ("saschibot" | "saschi" | "saschirob", "wave_and_greet") => {
                    json!({
                        "workflow": "wave_and_greet",
                        "channels": "Saschibot URDF joints (rad, m) plus base_x, base_y, base_yaw",
                        "keyframes": [
                            { "t_sec": 0.0, "left_shoulder_lift": 0.0, "left_elbow": 0.0, "left_wrist_roll": 0.0, "base_x": 0.0, "base_y": 0.0 },
                            { "t_sec": 1.0, "left_shoulder_lift": -1.3, "left_elbow": 1.2, "left_wrist_roll": 0.4, "base_x": 0.0, "base_y": 0.0 },
                            { "t_sec": 1.5, "left_shoulder_lift": -1.3, "left_elbow": 1.2, "left_wrist_roll": -0.4, "base_x": 0.0, "base_y": 0.0 },
                            { "t_sec": 2.0, "left_shoulder_lift": -1.3, "left_elbow": 1.2, "left_wrist_roll": 0.4, "base_x": 0.0, "base_y": 0.0 },
                            { "t_sec": 2.5, "left_shoulder_lift": -1.3, "left_elbow": 1.2, "left_wrist_roll": -0.4, "base_x": 0.0, "base_y": 0.0 },
                            { "t_sec": 3.5, "left_shoulder_lift": 0.0, "left_elbow": 0.0, "left_wrist_roll": 0.0, "base_x": 0.0, "base_y": 0.0 }
                        ],
                        "summary": "Canned keyframes for a left-arm wave. Not executed on any robot or simulator."
                    })
                }
                ("saschibot" | "saschi" | "saschirob", "mast_up_down") => {
                    json!({
                        "workflow": "mast_up_down",
                        "channels": "Saschibot URDF joints (m): lift_stage2 0-0.35, lift_stage3 0-0.70",
                        "keyframes": [
                            { "t_sec": 0.0, "lift_stage2": 0.0, "lift_stage3": 0.0 },
                            { "t_sec": 2.0, "lift_stage2": 0.35, "lift_stage3": 0.35 },
                            { "t_sec": 3.5, "lift_stage2": 0.35, "lift_stage3": 0.70 },
                            { "t_sec": 4.5, "lift_stage2": 0.35, "lift_stage3": 0.70 },
                            { "t_sec": 7.0, "lift_stage2": 0.0, "lift_stage3": 0.0 }
                        ],
                        "summary": "Canned keyframes: telescoping mast fully up and back down. Not executed on any robot or simulator."
                    })
                }
                ("saschibot" | "saschi" | "saschirob", "dance") => {
                    json!({
                        "workflow": "dance",
                        "channels": "Saschibot URDF joints (rad, m) plus base_yaw",
                        "keyframes": [
                            { "t_sec": 0.0, "base_yaw": 0.0, "lift_stage3": 0.10, "left_shoulder_lift": 0.0, "right_shoulder_lift": 0.0, "left_elbow": 0.0, "right_elbow": 0.0, "left_shoulder_pan": 0.0, "right_shoulder_pan": 0.0 },
                            { "t_sec": 1.0, "base_yaw": 0.6, "lift_stage3": 0.30, "left_shoulder_lift": -1.2, "right_shoulder_lift": 0.4, "left_elbow": 1.0, "right_elbow": 0.3, "left_shoulder_pan": 0.5, "right_shoulder_pan": -0.2 },
                            { "t_sec": 2.0, "base_yaw": 0.0, "lift_stage3": 0.10, "left_shoulder_lift": 0.4, "right_shoulder_lift": -1.2, "left_elbow": 0.3, "right_elbow": 1.0, "left_shoulder_pan": 0.2, "right_shoulder_pan": -0.5 },
                            { "t_sec": 3.0, "base_yaw": -0.6, "lift_stage3": 0.30, "left_shoulder_lift": -1.2, "right_shoulder_lift": 0.4, "left_elbow": 1.0, "right_elbow": 0.3, "left_shoulder_pan": 0.5, "right_shoulder_pan": -0.2 },
                            { "t_sec": 4.0, "base_yaw": 0.0, "lift_stage3": 0.45, "left_shoulder_lift": -1.4, "right_shoulder_lift": -1.4, "left_elbow": 0.2, "right_elbow": 0.2, "left_shoulder_pan": 0.8, "right_shoulder_pan": -0.8 },
                            { "t_sec": 5.0, "base_yaw": 0.0, "lift_stage3": 0.10, "left_shoulder_lift": 0.0, "right_shoulder_lift": 0.0, "left_elbow": 0.0, "right_elbow": 0.0, "left_shoulder_pan": 0.0, "right_shoulder_pan": 0.0 }
                        ],
                        "summary": "Canned keyframes: base sway, alternating arms, mast bounce. Not executed on any robot or simulator."
                    })
                }
                ("saschibot" | "saschi" | "saschirob", "bimanual_caddy_pickup") => {
                    json!({
                        "workflow": "bimanual_caddy_pickup",
                        "channels": "Saschibot URDF joints (rad, m) plus base_x",
                        "keyframes": [
                            { "t_sec": 0.0, "lift_stage2": 0.0, "lift_stage3": 0.0, "left_shoulder_lift": 0.0, "right_shoulder_lift": 0.0, "left_finger_l": 0.042, "left_finger_r": 0.042, "right_finger_l": 0.042, "right_finger_r": 0.042, "base_x": 0.0 },
                            { "t_sec": 1.5, "lift_stage2": 0.175, "lift_stage3": 0.35, "left_shoulder_lift": -0.45, "right_shoulder_lift": -0.45, "left_finger_l": 0.042, "left_finger_r": 0.042, "right_finger_l": 0.042, "right_finger_r": 0.042, "base_x": 0.5 },
                            { "t_sec": 2.5, "lift_stage2": 0.175, "lift_stage3": 0.35, "left_shoulder_lift": -0.45, "right_shoulder_lift": -0.45, "left_finger_l": 0.006, "left_finger_r": 0.006, "right_finger_l": 0.006, "right_finger_r": 0.006, "base_x": 0.5 },
                            { "t_sec": 4.0, "lift_stage2": 0.10, "lift_stage3": 0.20, "left_shoulder_lift": 0.0, "right_shoulder_lift": 0.0, "left_finger_l": 0.006, "left_finger_r": 0.006, "right_finger_l": 0.006, "right_finger_r": 0.006, "base_x": 0.0 }
                        ],
                        "summary": "Canned keyframes for a mast lift, base advance and gripper close around a caddy. Not executed on any robot or simulator."
                    })
                }
                ("nori_a3" | "nori", "explore_and_map") => {
                    json!({
                        "workflow": "explore_and_map",
                        "keyframes": [
                            { "t_sec": 0.0, "base_x": 0.0, "base_y": 0.0, "yaw": 0.0, "rplidar_rpm": 600.0, "lift_m": 0.12 },
                            { "t_sec": 2.0, "base_x": 1.2, "base_y": 0.0, "yaw": 0.0, "rplidar_rpm": 600.0, "lift_m": 0.20 },
                            { "t_sec": 4.0, "base_x": 1.8, "base_y": 0.8, "yaw": 1.57, "rplidar_rpm": 600.0, "lift_m": 0.25 },
                            { "t_sec": 6.0, "base_x": 0.5, "base_y": 1.2, "yaw": std::f32::consts::PI, "rplidar_rpm": 600.0, "lift_m": 0.15 },
                            { "t_sec": 8.0, "base_x": 0.0, "base_y": 0.0, "yaw": 0.0, "rplidar_rpm": 600.0, "lift_m": 0.12 }
                        ],
                        "summary": "Canned keyframes for a closed base loop with the lidar spinning. Not executed; no scan or map was produced."
                    })
                }
                ("noetix_bumi" | "bumi", "stand_and_balance") => {
                    json!({
                        "workflow": "stand_and_balance",
                        "keyframes": [
                            { "t_sec": 0.0, "hips_pitch": 0.5, "knees": 0.9, "ankles": -0.4, "com_z": 0.55 },
                            { "t_sec": 1.5, "hips_pitch": 0.2, "knees": 0.4, "ankles": -0.2, "com_z": 0.72 },
                            { "t_sec": 3.0, "hips_pitch": 0.0, "knees": 0.1, "ankles": 0.0, "com_z": 0.85 },
                            { "t_sec": 4.5, "hips_pitch": 0.05, "knees": 0.1, "ankles": 0.0, "com_z": 0.85 }
                        ],
                        "summary": "Canned keyframes from crouch to upright stance. Not executed; no balance controller ran."
                    })
                }
                ("loona_petbot" | "loona" | "ky004" | "petbot", _) => {
                    json!({
                        "workflow": workflow_type,
                        "partner": "Boomy (yahboom-mcp :10892)",
                        "protocol_port": 13579,
                        "greeting_frame_hex": "ff 00 00 00 00 00 00 00 01 7f",
                        "keyframes": [
                            { "t_sec": 0.0, "ear_l_rad": 0.2, "ear_r_rad": 0.2, "body_pitch_rad": 0.0, "wheel_omega": 0.0, "frame_hex": "ff 00 00 00 00 00 00 00 01 7f" },
                            { "t_sec": 1.0, "ear_l_rad": 1.4, "ear_r_rad": 0.3, "body_pitch_rad": 0.35, "wheel_omega": 1.2, "frame_hex": "ff 01 00 02 00 64 00 64 02 7f" },
                            { "t_sec": 2.0, "ear_l_rad": 0.3, "ear_r_rad": 1.4, "body_pitch_rad": -0.25, "wheel_omega": -1.2, "frame_hex": "ff 02 00 01 00 32 00 32 03 7f" },
                            { "t_sec": 3.2, "ear_l_rad": 0.9, "ear_r_rad": 0.9, "body_pitch_rad": 0.45, "wheel_omega": 0.0, "frame_hex": "ff 03 00 00 00 10 00 00 04 7f" }
                        ],
                        "summary": "Canned keyframes and example frames for an ear wiggle, bow and turn. Not executed; no frame was sent to Loona or Boomy."
                    })
                }
                _ => {
                    json!({
                        "workflow": workflow_type,
                        "keyframes": [
                            { "t_sec": 0.0, "linear_x": 0.0, "angular_z": 0.0 },
                            { "t_sec": 2.0, "linear_x": 0.3, "angular_z": 0.1 },
                            { "t_sec": 4.0, "linear_x": 0.0, "angular_z": 0.0 }
                        ],
                        "summary": format!("Generic canned keyframes for {robot_id}. Not executed on any robot or simulator.")
                    })
                }
            };

            json!({
                "success": true,
                "robot_id": robot_id,
                "workflow": workflow_type,
                "mode": "canned",
                "executed": false,
                "note": "Canned keyframes only. No planner ran and nothing was sent to a robot or simulator.",
                "trajectory": trajectory
            })
        }
        Command::CalculateFk { joint_angles } => {
            let (x, y, z) = KinematicsSolver::forward_kinematics(&joint_angles);
            json!({
                "success": true,
                "joint_angles": joint_angles,
                "end_effector_xyz": [x, y, z]
            })
        }
        Command::ValidatePose { x, y, z } => {
            match KinematicsSolver::validate_target_pose(x, y, z) {
                Ok(true) => {
                    let ik = KinematicsSolver::solve_ik(x, y, z);
                    json!({
                        "success": true,
                        "reachable": true,
                        "target_xyz": [x, y, z],
                        "ik_solution": ik
                    })
                }
                Ok(false) => {
                    json!({ "success": true, "reachable": false, "target_xyz": [x, y, z] })
                }
                Err(err) => {
                    json!({ "success": false, "reachable": false, "error": err, "target_xyz": [x, y, z] })
                }
            }
        }
        Command::EmergencyStop { reason } => {
            let mut res = emergency_stop_all(&reason);
            let suspended = intent::store::suspend_all_active(store, &reason).unwrap_or_default();
            if let Some(obj) = res.as_object_mut() {
                obj.insert("suspended_intents".to_string(), json!(suspended));
            }
            res
        }
        Command::Intent { action } => intent::dispatch_intent(action, store),
        Command::SaschibotSpec { subsystem } => saschibot::spec(&subsystem),
        Command::SimStep {
            robot,
            seconds,
            confirm,
        } => sim::mujoco_step(&robot, seconds, confirm),
        Command::PeerDetail { id } => peer_detail(&id, store),
        Command::PeerGet { id, read } => peer_get(&id, &read),
        Command::AuditLog { limit } => match audit::recent(store, limit) {
            Ok(rows) => json!({
                "success": true,
                "surface": audit::surface(),
                "db": audit::default_db_path(),
                "audit": audit::summary(&rows)
            }),
            Err(err) => json!({ "success": false, "error": err }),
        },
        Command::ProbePeers => peers::probe_peers(),
        Command::YahboomCall {
            operation,
            param1,
            confirm,
        } => dispatch_yahboom_call(&operation, param1.as_deref(), confirm),
        Command::LoonaCall {
            tool,
            operation,
            host,
            payload_hex,
            confirm,
        } => dispatch_loona_call(
            &tool,
            &operation,
            host.as_deref(),
            payload_hex.as_deref(),
            confirm,
        ),
        Command::VlaSnapshot => vla_snapshot(),
        Command::VlaCall {
            tool,
            operation,
            task_hint,
            target,
            model_key,
            confirm,
        } => dispatch_vla_call(
            &tool,
            &operation,
            task_hint.as_deref(),
            target.as_deref(),
            model_key.as_deref(),
            confirm,
        ),
        Command::UrdfPose { path, joints } => urdf_pose_response(&path, &joints),
        Command::IsaacSnapshot => isaac_snapshot(),
        Command::IsaacStart {
            scene_name,
            confirm,
        } => isaac_start(&scene_name, confirm),
        Command::FloorplanTwin => {
            let twin = dojo2d::FloorplanTwin::vienna_altbau_seed();
            json!({
                "success": true,
                "floorplan": twin
            })
        }
        Command::SimulateLidarScan {
            x,
            y,
            yaw_deg,
            rays,
            max_range_m,
        } => {
            let twin = dojo2d::FloorplanTwin::vienna_altbau_seed();
            let scan = dojo2d::simulate_lidar_scan(&twin, x, y, yaw_deg, rays, max_range_m);
            json!({
                "success": true,
                "scan": scan
            })
        }
        Command::PlanPatrolPath {
            robot_id,
            start_x,
            start_y,
            goal_x,
            goal_y,
        } => {
            let twin = dojo2d::FloorplanTwin::vienna_altbau_seed();
            let plan = dojo2d::plan_patrol_path(&twin, &robot_id, start_x, start_y, goal_x, goal_y);
            json!({
                "success": true,
                "plan": plan
            })
        }
        Command::CheckDoorwayClearance { robot_id } => {
            let twin = dojo2d::FloorplanTwin::vienna_altbau_seed();
            let clearances = dojo2d::check_doorway_clearances(&twin, &robot_id);
            json!({
                "success": true,
                "robot_id": robot_id,
                "robot_width_m": dojo2d::robot_footprint_width_m(&robot_id),
                "doorways": clearances
            })
        }
        Command::LidarStatus { port } => lidar::status_json(port),
        Command::LidarScan { port, timeout_s } => lidar::scan_json(port, timeout_s),
        Command::LidarWatch {
            port,
            zone,
            angle_min,
            angle_max,
            dist_min_mm,
            dist_max_mm,
            timeout_s,
            tolerance_mm,
        } => lidar::watch_json(
            port,
            &zone,
            angle_min,
            angle_max,
            dist_min_mm,
            dist_max_mm,
            timeout_s,
            tolerance_mm,
        ),
        Command::ScadStatus => {
            let root = scad::workspace_root();
            scad::status_json(&root)
        }
        Command::ScadList { robot_id } => {
            let root = scad::workspace_root();
            scad::list_json(&root, robot_id.as_deref())
        }
        Command::ScadCheck { source, params } => {
            let root = scad::workspace_root();
            scad::check_json(&root, &source, &params)
        }
        Command::ScadRender {
            source,
            output,
            format,
            params,
            confirm,
        } => {
            let root = scad::workspace_root();
            scad::render_json(
                &root,
                &source,
                output.as_deref(),
                format.as_deref(),
                &params,
                confirm,
            )
        }
    }
}

/// One peer's row in the stop result, and whether it acknowledged.
pub fn stop_report(
    spec: &robotcraft_hal::registry::PeerSpec,
    result: Result<Value, String>,
) -> (Value, bool) {
    let mut row = match result {
        Ok(body) => {
            let ok = stop_acknowledged(&body);
            json!({ "attempted": true, "acknowledged": ok, "peer": body })
        }
        Err(err) => json!({ "attempted": true, "acknowledged": false, "error": err }),
    };
    if let Some(effect) = &spec.estop_effect {
        row["effect"] = json!(effect);
    }
    let ok = row["acknowledged"] == true;
    (row, ok)
}

/// Send every registry peer with an e-stop path its stop, in parallel. No confirm.
/// The entry decides what stopping means: wheels stop, a drone hovers.
fn emergency_stop_all(reason: &str) -> Value {
    let registry = robotcraft_hal::registry::global();
    let targets: Vec<_> = registry
        .peers()
        .filter(|spec| spec.estop_path.is_some())
        .collect();
    let results: Vec<(String, Value, bool)> = std::thread::scope(|scope| {
        let handles: Vec<_> = targets
            .iter()
            .map(|spec| {
                scope.spawn(move || {
                    if robotcraft_hal::registry::base_for(spec).is_none() {
                        return (
                            spec.server.clone(),
                            json!({ "attempted": false, "acknowledged": false, "disabled": true }),
                            false,
                        );
                    }
                    let (row, ok) = stop_report(spec, robotcraft_hal::registry::estop(spec));
                    (spec.server.clone(), row, ok)
                })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    let acknowledged: Vec<&String> = results
        .iter()
        .filter(|(_, _, ok)| *ok)
        .map(|(server, _, _)| server)
        .collect();
    let mut per_peer = serde_json::Map::new();
    for (server, body, _) in &results {
        per_peer.insert(server.clone(), body.clone());
    }
    let yahboom = per_peer
        .get("yahboom-mcp")
        .cloned()
        .unwrap_or(json!({ "attempted": false, "acknowledged": false, "disabled": true }));
    json!({
        "success": !acknowledged.is_empty(),
        "emergency_stop": "requested",
        "acknowledged_by": acknowledged,
        "sent_to": results.iter().filter(|(_, b, _)| b["attempted"] == true).count(),
        "reason": reason,
        "peers": per_peer,
        "yahboom": yahboom,
        "note": "Sent to every registry peer with an e-stop path. success is true only when at least one peer acknowledged; check acknowledged_by for which. A drone is asked to hover, not to cut its motors.",
        "timestamp_utc": chrono::Utc::now().to_rfc3339()
    })
}

fn peer_detail(id: &str, store: &DatabaseStore) -> Value {
    let registry = robotcraft_hal::registry::global();
    let Some(spec) = registry.get(id) else {
        return json!({
            "success": false,
            "error": format!("unknown peer '{id}'"),
            "known": registry.peers().map(|p| p.id.clone()).collect::<Vec<_>>()
        });
    };
    let status = robotcraft_hal::registry::probe(spec);
    let _ = audit::record_peer_states(
        store,
        &[(status.id.clone(), status.state.as_str().to_string())],
    );
    let history = audit::peer_history(store, &spec.id, 20).unwrap_or_default();
    json!({
        "success": true,
        "spec": spec,
        "env_override": robotcraft_hal::registry::env_var_for(&spec.id),
        "status": status,
        "history": history
    })
}

fn peer_get(id: &str, read: &str) -> Value {
    let registry = robotcraft_hal::registry::global();
    let Some(spec) = registry.get(id) else {
        return json!({ "success": false, "error": format!("unknown peer '{id}'") });
    };
    match robotcraft_hal::registry::read(spec, read) {
        Ok(body) => json!({
            "success": body.get("http_status").is_none(),
            "peer": spec.server,
            "read": read,
            "body": body
        }),
        Err(err) => json!({
            "success": false,
            "peer": spec.server,
            "read": read,
            "not_implemented": err.starts_with("not_implemented"),
            "error": err
        }),
    }
}

/// When teleoperator-mcp reports a claim on this robot, RobotCraft does not send motion.
/// RobotCraft holds no claims itself, so any claim is someone else's.
pub fn claim_block(robot_aliases: &[&str], claims: Option<&Value>) -> Option<Value> {
    let claims = claims?.as_object()?;
    for (rid, claim) in claims {
        let rid_l = rid.to_ascii_lowercase();
        if robot_aliases.iter().any(|a| a.eq_ignore_ascii_case(&rid_l)) {
            return Some(json!({
                "success": false,
                "dispatched": false,
                "refused": "claimed",
                "robot": rid,
                "claimed_by": claim.get("operator_id").cloned().unwrap_or(Value::Null),
                "claimed_at": claim.get("claimed_at").cloned().unwrap_or(Value::Null),
                "message": "teleoperator-mcp reports this robot as claimed. Release the claim there before RobotCraft sends motion."
            }));
        }
    }
    None
}

const YAHBOOM_ALIASES: &[&str] = &["boomy", "yahboom", "yahboom_rover", "raspbot", "rosmaster"];

fn yahboom_claim_block() -> Option<Value> {
    let claims = peers::teleoperator_claims().ok().flatten();
    claim_block(YAHBOOM_ALIASES, claims.as_ref())
}

/// A stop counts only when the peer answered without an HTTP error and did not say `success: false`.
pub fn stop_acknowledged(body: &Value) -> bool {
    body.get("http_status").is_none()
        && body.get("success").and_then(|v| v.as_bool()) != Some(false)
}

fn hardware_kind(robot_id: &str) -> HardwareKind {
    match robot_id.to_lowercase().as_str() {
        "saschibot" | "saschi" | "saschirob" => HardwareKind::SaschibotService,
        "nori_a3" | "nori" | "norirobotics" => HardwareKind::NoriRoboticsA3,
        "noetix_bumi" | "bumi" | "noetix" => HardwareKind::NoetixBumiHumanoid,
        "unitree_go2" | "go2" | "quadruped" => HardwareKind::UnitreeQuadruped,
        "yahboom_rover" | "yahboom" | "rover" | "raspbot" | "boomy" | "rosmaster" => {
            HardwareKind::YahboomRover
        }
        "loona_petbot" | "loona" | "petbot" | "ky004" | "keyi_loona" => HardwareKind::LoonaPetbot,
        "tello" | "tello_class_aerial" | "open_drone" | "aerial_drone" | "ryze_tello" => {
            HardwareKind::AerialDrone
        }
        _ => HardwareKind::Unknown,
    }
}

fn fixture_telemetry(robot_id: &str) -> Value {
    let telem = HardwareAdapter::fixture_telemetry(hardware_kind(robot_id));
    let hardware = robotcraft_hal::registry::global()
        .for_robot(robot_id)
        .map(|spec| spec.hardware.clone());
    let note = match (robot_id.to_ascii_lowercase().as_str(), hardware.as_deref()) {
        ("saschibot" | "saschi" | "saschirob", _) => {
            "Studio fixture: Saschibot hardware is still in design. Robot shape only, no measured values.".to_string()
        }
        (_, Some("absent")) => format!(
            "Studio fixture: no {robot_id} hardware yet. Robot shape only, no measured values; the peer server can be probed in the Fleet workspace."
        ),
        _ => "Studio fixture: robot shape only, no measured values. This robot has no live peer in RobotCraft.".to_string(),
    };
    json!({
        "success": true,
        "live": false,
        "source": "studio-fixture",
        "hardware": hardware.unwrap_or_else(|| "none".to_string()),
        "note": note,
        "telemetry": telem
    })
}

fn loona_telemetry_response() -> Value {
    let mut body = fixture_telemetry("loona_petbot");
    if peers::loona_base().is_none() {
        if let Some(obj) = body.as_object_mut() {
            obj.insert(
                "note".to_string(),
                json!("loona-mcp disabled (ROBOTCRAFT_LOONA_URL=off)"),
            );
        }
        return body;
    }
    match peers::loona_status() {
        Ok(raw) => {
            // loona-mcp's `loona_connected` only means an IP is configured, not that Loona
            // answered, so it never makes this card live.
            let ip_configured = raw
                .pointer("/hardware_status/loona_connected")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if let Some(obj) = body.as_object_mut() {
                obj.insert("live".to_string(), json!(false));
                obj.insert("peer_state".to_string(), json!("up"));
                obj.insert("ip_configured".to_string(), json!(ip_configured));
                obj.insert("peer".to_string(), raw);
                obj.insert(
                    "note".to_string(),
                    json!(if ip_configured {
                        "loona-mcp (:11069) is up and has a Loona IP configured. It does not report a live link, so the numbers below are a studio fixture."
                    } else {
                        "loona-mcp (:11069) is up with no Loona IP configured. The numbers below are a studio fixture."
                    }),
                );
            }
            body
        }
        Err(err) => {
            if let Some(obj) = body.as_object_mut() {
                obj.insert("peer_error".to_string(), json!(err));
                obj.insert(
                    "note".to_string(),
                    json!("loona-mcp (:11069) is not running. Numbers below are a studio fixture."),
                );
            }
            body
        }
    }
}

fn open_drone_telemetry_response() -> Value {
    let mut body = fixture_telemetry("tello_class_aerial");
    if peers::open_drone_base().is_none() {
        if let Some(obj) = body.as_object_mut() {
            obj.insert(
                "note".to_string(),
                json!("open-drone-mcp disabled (ROBOTCRAFT_OPEN_DRONE_URL=off)"),
            );
        }
        return body;
    }
    match peers::open_drone_health() {
        Ok(raw) => {
            let connected = raw
                .get("connected")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let simulated = raw
                .get("simulated")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            if let Some(obj) = body.as_object_mut() {
                obj.insert("live".to_string(), json!(connected && !simulated));
                obj.insert("source".to_string(), json!("open-drone-mcp"));
                obj.insert("peer".to_string(), raw);
                obj.insert(
                    "note".to_string(),
                    json!(if connected {
                        "open-drone-mcp (:11222) linked; cognitive aerial stack (no ROS)."
                    } else {
                        "open-drone-mcp (:11222) reachable; connect a backend via MCP."
                    }),
                );
            }
            body
        }
        Err(err) => {
            if let Some(obj) = body.as_object_mut() {
                obj.insert("peer_error".to_string(), json!(err));
                obj.insert(
                    "note".to_string(),
                    json!("open-drone-mcp (:11222) not running. See mcp-central-docs/docs/robotics/AERIAL_THIN_STACK.md"),
                );
            }
            body
        }
    }
}

fn yahboom_telemetry_response() -> Value {
    if peers::yahboom_base().is_none() {
        let mut body = fixture_telemetry("yahboom_rover");
        if let Some(obj) = body.as_object_mut() {
            obj.insert(
                "note".to_string(),
                json!("yahboom-mcp disabled (ROBOTCRAFT_YAHBOOM_URL=off)"),
            );
        }
        return body;
    }
    match peers::yahboom_telemetry() {
        Ok(raw) if raw.get("status").and_then(|s| s.as_str()) == Some("live") => json!({
            "success": true,
            "live": true,
            "source": "yahboom-mcp",
            "peer": raw,
            "telemetry": map_yahboom_telemetry(&raw)
        }),
        Ok(raw) => {
            let mut body = fixture_telemetry("yahboom_rover");
            if let Some(obj) = body.as_object_mut() {
                obj.insert("peer".to_string(), raw.clone());
                let note = raw.get("message").and_then(|m| m.as_str()).unwrap_or("yahboom-mcp is up. The robot bridge is offline, so the numbers below are a studio fixture.");
                obj.insert("note".to_string(), json!(note));
            }
            body
        }
        Err(err) => {
            let mut body = fixture_telemetry("yahboom_rover");
            if let Some(obj) = body.as_object_mut() {
                obj.insert("peer_error".to_string(), json!(err));
                obj.insert(
                    "note".to_string(),
                    json!("yahboom-mcp is not reachable. Numbers below are a studio fixture."),
                );
            }
            body
        }
    }
}

fn map_yahboom_telemetry(raw: &Value) -> Value {
    // Missing values stay null: a live card never shows a number the robot did not send.
    let battery = raw.get("battery").and_then(|b| b.as_f64());
    let linear = raw
        .pointer("/velocity/linear")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let angular = raw
        .pointer("/velocity/angular")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    json!({
        "hardware_id": "YAHBOOM-RASPBOT",
        "kind": "YahboomRover",
        "fixture": false,
        "battery_percentage": battery,
        "voltage": raw.get("voltage").cloned().unwrap_or(Value::Null),
        "is_armed": Value::Null,
        "emergency_stopped": Value::Null,
        "motor_temperatures_c": [],
        "current_velocity": { "linear_x": linear, "linear_y": 0.0, "angular_z": angular },
        "imu": raw.get("imu").cloned().unwrap_or(Value::Null),
        "scan": raw.get("scan").cloned().unwrap_or(Value::Null),
        "timestamp_ms": chrono::Utc::now().timestamp_millis()
    })
}

fn dispatch_twist(
    robot_id: String,
    linear_x: f32,
    linear_y: f32,
    angular_z: f32,
    confirm: bool,
) -> Value {
    if peers::is_yahboom_id(&robot_id) {
        let stop = linear_x == 0.0 && linear_y == 0.0 && angular_z == 0.0;
        if stop {
            return match peers::yahboom_stop_all() {
                Ok(body) => json!({
                    "success": stop_acknowledged(&body),
                    "dispatched": true,
                    "source": "yahboom-mcp",
                    "command": "stop_all",
                    "peer": body
                }),
                Err(err) => json!({
                    "success": false,
                    "dispatched": false,
                    "source": "yahboom-mcp",
                    "error": err
                }),
            };
        }
        if !confirm {
            return json!({
                "success": false,
                "dispatched": false,
                "confirm_required": true,
                "source": "yahboom-mcp",
                "command": "VELOCITY_TWIST",
                "linear_x": linear_x,
                "linear_y": linear_y,
                "angular_z": angular_z,
                "message": "Yahboom motion stays local until confirm=true."
            });
        }
        if let Some(refusal) = yahboom_claim_block() {
            return refusal;
        }
        return match peers::yahboom_move(linear_x, linear_y, angular_z) {
            Ok(body) => {
                let http_ok = body.get("http_status").is_none();
                let status_ok = body.get("status").and_then(|s| s.as_str()) == Some("success");
                json!({
                    "success": http_ok && status_ok,
                    "dispatched": true,
                    "source": "yahboom-mcp",
                    "command": "VELOCITY_TWIST",
                    "linear_x": linear_x,
                    "linear_y": linear_y,
                    "angular_z": angular_z,
                    "peer": body
                })
            }
            Err(err) => json!({
                "success": false,
                "dispatched": false,
                "source": "yahboom-mcp",
                "error": err
            }),
        };
    }
    json!({
        "success": false,
        "dispatched": false,
        "source": "studio-fixture",
        "command": "VELOCITY_TWIST",
        "robot_id": robot_id,
        "linear_x": linear_x,
        "linear_y": linear_y,
        "angular_z": angular_z,
        "error": format!("not_implemented: {robot_id} has no motion peer in RobotCraft; nothing was sent or simulated")
    })
}

fn dispatch_yahboom_call(operation: &str, param1: Option<&str>, confirm: bool) -> Value {
    let op = operation.trim().to_ascii_lowercase();
    if op == "stop" || op == "stop_all" {
        return match peers::yahboom_stop_all() {
            Ok(body) => {
                json!({ "success": stop_acknowledged(&body), "dispatched": true, "source": "yahboom-mcp", "operation": op, "peer": body })
            }
            Err(err) => {
                json!({ "success": false, "dispatched": false, "source": "yahboom-mcp", "operation": op, "error": err })
            }
        };
    }
    if peers::is_motion_operation(&op) && !confirm {
        return json!({
            "success": false,
            "dispatched": false,
            "confirm_required": true,
            "source": "yahboom-mcp",
            "operation": op,
            "message": "Motion verbs require confirm=true before yahboom-mcp is called."
        });
    }
    if peers::is_motion_operation(&op) {
        if let Some(refusal) = yahboom_claim_block() {
            return refusal;
        }
    }
    match peers::yahboom_tool(&op, param1) {
        Ok(body) => {
            let ok = body
                .get("success")
                .and_then(|v| v.as_bool())
                .unwrap_or(body.get("http_status").is_none());
            json!({ "success": ok, "dispatched": true, "source": "yahboom-mcp", "operation": op, "peer": body })
        }
        Err(err) => {
            json!({ "success": false, "dispatched": false, "source": "yahboom-mcp", "operation": op, "error": err })
        }
    }
}

fn vla_call_allowed(tool: &str, operation: &str) -> bool {
    matches!(
        (tool, operation),
        ("vla_wall", "health" | "infer_prepare" | "list_tasks")
            | (
                "vla_xvla",
                "health" | "list_targets" | "infer_prepare" | "peft_config_template"
            )
            | ("vla_weights", "list_models" | "local_status" | "download")
            | ("vla_world_model", "health")
    )
}

fn vla_snapshot() -> Value {
    match peers::vla_status() {
        Ok(status) => {
            let tools = peers::vla_tools().unwrap_or_else(|err| json!({ "error": err }));
            let fleet = peers::vla_fleet().unwrap_or_else(|err| json!({ "error": err }));
            let episodes = peers::vla_episodes(20).unwrap_or_else(|err| json!({ "error": err }));
            json!({
                "success": true,
                "reachable": true,
                "source": "vla-mcp",
                "summary": peers::summarize_vla_status(&status),
                "tools": tools,
                "fleet": fleet,
                "episodes": episodes
            })
        }
        Err(err) => json!({
            "success": false,
            "reachable": false,
            "source": "vla-mcp",
            "error": err
        }),
    }
}

fn dispatch_vla_call(
    tool: &str,
    operation: &str,
    task_hint: Option<&str>,
    target: Option<&str>,
    model_key: Option<&str>,
    confirm: bool,
) -> Value {
    if !vla_call_allowed(tool, operation) {
        return json!({
            "success": false,
            "dispatched": false,
            "source": "vla-mcp",
            "error": format!("'{tool}' operation '{operation}' is outside the RobotCraft whitelist"),
            "allowed": [
                "vla_wall health|infer_prepare|list_tasks",
                "vla_xvla health|list_targets|infer_prepare|peft_config_template",
                "vla_weights list_models|local_status|download",
                "vla_world_model health"
            ]
        });
    }
    if operation == "download" && !confirm {
        return json!({
            "success": false,
            "dispatched": false,
            "confirm_required": true,
            "source": "vla-mcp",
            "message": "Weight download requires confirm=true (sends X-VLA-Confirm: 1)."
        });
    }
    let mut body = json!({ "operation": operation });
    if let Some(hint) = task_hint {
        body["task_hint"] = json!(hint);
    }
    if let Some(edge) = target {
        body["target"] = json!(edge);
    }
    if let Some(key) = model_key {
        body["model_key"] = json!(key);
    }
    let needs_header = operation == "download";
    match peers::vla_control(tool, &body, needs_header && confirm) {
        Ok(peer) => {
            let ok = peer
                .get("success")
                .and_then(|v| v.as_bool())
                .unwrap_or(peer.get("http_status").is_none());
            json!({
                "success": ok,
                "dispatched": true,
                "source": "vla-mcp",
                "tool": tool,
                "operation": operation,
                "peer": peer
            })
        }
        Err(err) => json!({
            "success": false,
            "dispatched": false,
            "source": "vla-mcp",
            "tool": tool,
            "operation": operation,
            "error": err
        }),
    }
}

fn urdf_pose_response(path: &str, joints: &[(String, f32)]) -> Value {
    if path.trim() == saschibot::BUILTIN_URDF_PATH {
        return match urdf::parse_urdf(saschibot::URDF) {
            Ok(model) => {
                let links = urdf::pose_links(&model, joints);
                let movable = urdf::movable_joints(&model, joints);
                json!({
                    "success": true,
                    "source": "urdf",
                    "path": saschibot::BUILTIN_URDF_PATH,
                    "repo_path": saschibot::URDF_REPO_PATH,
                    "robot": model.name,
                    "link_count": links.len(),
                    "links": links,
                    "joints": movable
                })
            }
            Err(err) => {
                json!({ "success": false, "source": "urdf", "path": saschibot::BUILTIN_URDF_PATH, "error": err })
            }
        };
    }
    let resolved = if path.trim().is_empty() {
        match urdf::default_nori_urdf() {
            Some(path) => path,
            None => {
                return json!({
                    "success": false,
                    "source": "urdf",
                    "not_configured": true,
                    "error": "no URDF configured: pass a path, set ROBOTCRAFT_NORI_URDF, or choose a file in the studio (File > Open URDF...)"
                })
            }
        }
    } else {
        std::path::PathBuf::from(path)
    };
    match urdf::load_urdf_file(&resolved) {
        Ok(model) => {
            let links = urdf::pose_links(&model, joints);
            let movable = urdf::movable_joints(&model, joints);
            json!({
                "success": true,
                "source": "urdf",
                "path": resolved,
                "robot": model.name,
                "link_count": links.len(),
                "links": links,
                "joints": movable
            })
        }
        Err(err) => json!({
            "success": false,
            "source": "urdf",
            "path": resolved,
            "error": err
        }),
    }
}

fn isaac_snapshot() -> Value {
    match peers::isaac_health() {
        Ok(health) => {
            let scenes = peers::isaac_scenes().unwrap_or_else(|err| json!({ "error": err }));
            json!({
                "success": true,
                "reachable": true,
                "source": "isaac-mcp",
                "health": health,
                "scenes": scenes
            })
        }
        Err(err) => json!({
            "success": false,
            "reachable": false,
            "source": "isaac-mcp",
            "error": err
        }),
    }
}

fn isaac_start(scene_name: &str, confirm: bool) -> Value {
    if !confirm {
        return json!({
            "success": false,
            "dispatched": false,
            "confirm_required": true,
            "source": "isaac-mcp",
            "scene_name": scene_name,
            "message": "Starting an Isaac job requires confirm=true."
        });
    }
    if scene_name.trim().is_empty() {
        return json!({
            "success": false,
            "dispatched": false,
            "source": "isaac-mcp",
            "error": "scene_name is required"
        });
    }
    match peers::isaac_start(scene_name.trim()) {
        Ok(peer) => json!({
            "success": peer.get("success").and_then(|v| v.as_bool()).unwrap_or(peer.get("http_status").is_none()),
            "dispatched": true,
            "source": "isaac-mcp",
            "scene_name": scene_name,
            "peer": peer
        }),
        Err(err) => json!({
            "success": false,
            "dispatched": false,
            "source": "isaac-mcp",
            "scene_name": scene_name,
            "error": err
        }),
    }
}

fn dispatch_loona_call(
    tool: &str,
    operation: &str,
    host: Option<&str>,
    payload_hex: Option<&str>,
    confirm: bool,
) -> Value {
    let tool_clean = tool.trim();
    let op_clean = operation.trim().to_ascii_lowercase();
    let allowed_tools = [
        "loona_status",
        "loona_probe",
        "loona_protocol",
        "loona_shell",
        "loona_hardware",
    ];
    if !allowed_tools.contains(&tool_clean) {
        return json!({
            "success": false,
            "dispatched": false,
            "source": "loona-mcp",
            "error": format!("'{tool_clean}' is outside the RobotCraft loona-mcp whitelist"),
            "allowed": allowed_tools
        });
    }
    let needs_confirm = matches!(
        op_clean.as_str(),
        "send_binary_frame" | "mtls_request" | "shell" | "push"
    );
    if needs_confirm && !confirm {
        return json!({
            "success": false,
            "dispatched": false,
            "confirm_required": true,
            "source": "loona-mcp",
            "tool": tool_clean,
            "operation": op_clean,
            "message": "Loona active transmission / shell ops require confirm=true."
        });
    }
    let mut args = json!({});
    if !op_clean.is_empty() && tool_clean != "loona_status" {
        args["operation"] = json!(op_clean);
    }
    if let Some(h) = host.map(str::trim).filter(|s| !s.is_empty()) {
        args["host"] = json!(h);
    }
    if let Some(hex) = payload_hex.map(str::trim).filter(|s| !s.is_empty()) {
        args["payload_hex"] = json!(hex);
    }
    match peers::loona_tool_call(tool_clean, &args) {
        Ok(peer) => {
            let ok = peer
                .get("success")
                .and_then(|v| v.as_bool())
                .unwrap_or(peer.get("http_status").is_none());
            json!({
                "success": ok,
                "dispatched": true,
                "source": "loona-mcp",
                "tool": tool_clean,
                "operation": op_clean,
                "peer": peer
            })
        }
        Err(err) => json!({
            "success": false,
            "dispatched": false,
            "source": "loona-mcp",
            "tool": tool_clean,
            "operation": op_clean,
            "error": err
        }),
    }
}
