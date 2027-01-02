//! RobotCraft MCP Server & Universal CLI.
//!
//! Follows the MCP 2026-07-28 standard: stdout is 100% JSON-RPC, diagnostics go to stderr.
#![recursion_limit = "256"]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(clippy::unimplemented)]
#![deny(clippy::todo)]

use clap::{Parser, Subcommand};
use databasecraft_store::DatabaseStore;
use robotcraft_core::{
    dispatch,
    skills::{bundled_skills, get_skill},
    Command, APP_VERSION, CONTROL_PORT,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use tokio::runtime::Runtime;

#[derive(Parser)]
#[command(name = "robotcraft-cli")]
#[command(about = "RobotCraft: Embodied Intelligence Studio & Universal Robotics CLI", version = APP_VERSION)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
    /// Run as MCP 2026-07-28 stdio server
    #[arg(long)]
    mcp: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Check RobotCraft status and active hardware drivers
    Status,
    /// List supported robot hardware platforms
    Robots,
    /// Query real-time robot telemetry (battery, motors, velocity)
    Telemetry {
        #[arg(default_value = "unitree_go2")]
        robot_id: String,
    },
    /// Send velocity twist command to robot base
    Teleop {
        #[arg(long, default_value_t = 0.5)]
        x: f32,
        #[arg(long, default_value_t = 0.0)]
        y: f32,
        #[arg(long, default_value_t = 0.0)]
        z: f32,
        #[arg(long, default_value = "studio")]
        robot: String,
        /// Required before a Yahboom base actually moves
        #[arg(long, default_value_t = false)]
        confirm: bool,
    },
    /// Inspect robot kinematic model and joint bounds
    Model,
    /// Compute forward kinematics from joint angles
    Fk {
        #[arg(num_args = 1..)]
        angles: Vec<f32>,
    },
    /// Trigger immediate hardware-enforced emergency stop
    Estop {
        #[arg(long, default_value = "Manual CLI trigger")]
        reason: String,
    },
    /// Probe every registry peer (robots, simulators, policies, tools) without moving hardware
    Peers,
    /// One registry peer: spec, live probe and recent state changes
    Peer { id: String },
    /// GET one of a peer's whitelisted read paths (see `peer <id>` for the names)
    PeerGet { id: String, read: String },
    /// Boomy hardware-in-the-loop check you run and watch: needs live telemetry and typing
    /// BOOMY; drives forward slowly for a moment, stops, prints telemetry before and after.
    HilBoomy {
        /// m/s, clamped to 0.05..0.15
        #[arg(long, default_value_t = 0.1)]
        speed: f32,
        /// seconds, clamped to 0.3..2.0
        #[arg(long, default_value_t = 1.0)]
        seconds: f32,
    },
    /// Run a simulated robot in mujoco-mcp, return its pose, stop the job. Needs --confirm.
    SimStep {
        /// saschibot (stands) or unitree_go2 (walks)
        #[arg(long, default_value = "saschibot")]
        robot: String,
        #[arg(long, default_value_t = 1.0)]
        seconds: f32,
        #[arg(long, default_value_t = false)]
        confirm: bool,
    },
    /// Saschibot design data: arm, lift, base, head, dock, gripper, bom, makerspace or all
    SaschibotSpec {
        #[arg(default_value = "all")]
        subsystem: String,
    },
    /// Newest entries of the persistent audit log of gated and stop commands
    Audit {
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Call a yahboom_tool operation. Motion verbs need --confirm.
    Yahboom {
        operation: String,
        #[arg(long)]
        param1: Option<String>,
        #[arg(long, default_value_t = false)]
        confirm: bool,
    },
    /// Call a loona-mcp (:11069) tool (loona_probe, loona_protocol, loona_shell, ...). Active TX needs --confirm.
    Loona {
        tool: String,
        #[arg(default_value = "")]
        operation: String,
        #[arg(long)]
        host: Option<String>,
        #[arg(long)]
        payload_hex: Option<String>,
        #[arg(long, default_value_t = false)]
        confirm: bool,
    },
    /// Read vla-mcp status, weights, and fleet bridge
    Vla,
    /// Whitelisted vla-mcp control call (health, infer_prepare, list_models, ...)
    VlaCall {
        tool: String,
        operation: String,
        #[arg(long)]
        task_hint: Option<String>,
        #[arg(long)]
        target: Option<String>,
        #[arg(long)]
        model_key: Option<String>,
        #[arg(long, default_value_t = false)]
        confirm: bool,
    },
    /// Pose the Nori URDF (or --path) and print link frames
    Urdf {
        #[arg(long, default_value = "")]
        path: String,
    },
    /// isaac-mcp health and scene list
    Isaac,
    /// Start an Isaac job. Requires --confirm.
    IsaacStart {
        #[arg(long)]
        scene: String,
        #[arg(long, default_value_t = false)]
        confirm: bool,
    },
    /// Return the 2D Vienna Altbau Apartment Floorplan Digital Twin
    Floorplan,
    /// Simulate a 360-degree 2D LIDAR raycast scan in the apartment floorplan
    LidarScan {
        #[arg(long, default_value_t = 2.5)]
        x: f32,
        #[arg(long, default_value_t = 3.7)]
        y: f32,
        #[arg(long, default_value_t = 0.0)]
        yaw_deg: f32,
        #[arg(long, default_value_t = 72)]
        rays: usize,
        #[arg(long, default_value_t = 10.0)]
        max_range_m: f32,
    },
    /// Plan an A* patrol route across the apartment floorplan
    PlanPatrol {
        #[arg(long, default_value = "saschibot")]
        robot: String,
        #[arg(long, default_value_t = 1.5)]
        start_x: f32,
        #[arg(long, default_value_t = 3.7)]
        start_y: f32,
        #[arg(long, default_value_t = 8.0)]
        goal_x: f32,
        #[arg(long, default_value_t = 3.2)]
        goal_y: f32,
    },
    /// Check apartment doorway clearances for a robot footprint
    Doorways {
        #[arg(long, default_value = "saschibot")]
        robot: String,
    },
    /// IDEAI (Intent-Driven Embodied AI) explicit commitment lifecycle
    Intent {
        #[command(subcommand)]
        cmd: IntentCli,
    },
    /// Probe a USB YDLIDAR puck directly (model, firmware, health, port); no peer server
    PuckStatus {
        #[arg(long, default_value = "")]
        port: String,
    },
    /// One 360-degree scan from a USB YDLIDAR puck (degrees, millimetres)
    PuckScan {
        #[arg(long, default_value_t = 3.0)]
        timeout_s: f32,
        #[arg(long, default_value = "")]
        port: String,
    },
    /// Watch a USB YDLIDAR puck zone until it changes relative to the baseline rotation
    PuckWatch {
        #[arg(long, default_value = "zone")]
        zone: String,
        #[arg(long, default_value_t = 0.0)]
        angle_min: f32,
        #[arg(long, default_value_t = 360.0)]
        angle_max: f32,
        #[arg(long, default_value_t = 0.0)]
        dist_min_mm: f32,
        #[arg(long, default_value_t = 0.0)]
        dist_max_mm: f32,
        #[arg(long, default_value_t = 10.0)]
        timeout_s: f32,
        #[arg(long, default_value_t = 150.0)]
        tolerance_mm: f32,
        #[arg(long, default_value = "")]
        port: String,
    },
    /// OpenSCAD + BOSL2 parametric CAD toolchain (status, list, check, render)
    Scad {
        #[command(subcommand)]
        cmd: ScadCli,
    },
}

#[derive(Subcommand)]
enum ScadCli {
    /// Probe OpenSCAD CLI and BOSL2 library availability plus discovered .scad parts
    Status,
    /// List parametric .scad parts in assets/ with BOSL2 includes and parsed parameters
    List {
        #[arg(long)]
        robot: Option<String>,
    },
    /// Validate a .scad file and its BOSL2 includes via temporary CSG evaluation
    Check {
        source: String,
        /// Parameter overrides in key=value form (repeatable)
        #[arg(short = 'D', long = "param")]
        param: Vec<String>,
    },
    /// Plan or render a .scad part to STL/3MF/DXF/SVG/PNG/OFF/CSG (needs --confirm to write)
    Render {
        source: String,
        #[arg(short, long)]
        output: Option<String>,
        #[arg(short, long, default_value = "stl")]
        format: String,
        /// Parameter overrides in key=value form (repeatable)
        #[arg(short = 'D', long = "param")]
        param: Vec<String>,
        #[arg(long, default_value_t = false)]
        confirm: bool,
    },
}

fn parse_kv_params(items: &[String]) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for item in items {
        if let Some((k, v)) = item.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            if !key.is_empty() && !val.is_empty() {
                map.insert(key.to_string(), val.to_string());
            }
        }
    }
    map
}

fn parse_json_params(val: &Value) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    if let Some(obj) = val.as_object() {
        for (k, v) in obj {
            let rendered = match v {
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                Value::Bool(b) => b.to_string(),
                other => other.to_string(),
            };
            map.insert(k.clone(), rendered);
        }
    }
    map
}

fn opt_port(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

#[derive(Subcommand)]
enum IntentCli {
    /// List persisted intent commitments
    List {
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        robot: Option<String>,
    },
    /// Show one intent commitment and its recent revision history
    Show { intent_id: String },
    /// Create and evaluate a new explicit intent commitment
    Commit {
        #[arg(long, default_value = "saschibot")]
        robot: String,
        #[arg(long)]
        purpose: String,
        #[arg(long)]
        parent_id: Option<String>,
        /// Optional JSON array of PlannedStep objects
        #[arg(long)]
        plan_json: Option<String>,
        /// Optional JSON array of Assumption objects
        #[arg(long)]
        assumptions_json: Option<String>,
    },
    /// Re-evaluate an intent commitment against Layer 1 grounding and Layer 4 value invariants
    Evaluate { intent_id: String },
    /// Explicitly revise an intent's plan or assumptions with a mandatory rationale
    Revise {
        intent_id: String,
        #[arg(long)]
        rationale: String,
        #[arg(long)]
        plan_json: Option<String>,
        #[arg(long)]
        assumptions_json: Option<String>,
    },
    /// Execute the next planned step (hardware_move/sim_step require --confirm)
    Step {
        intent_id: String,
        #[arg(long, default_value_t = false)]
        confirm: bool,
    },
    /// Pause an active commitment
    Suspend {
        intent_id: String,
        #[arg(long, default_value = "operator suspend")]
        reason: String,
    },
    /// Explicitly abandon an intent commitment with rationale
    Abandon {
        intent_id: String,
        #[arg(long, default_value = "operator abandon")]
        reason: String,
    },
    /// Show revision history for an intent commitment
    History {
        intent_id: String,
        #[arg(long, default_value_t = 25)]
        limit: usize,
    },
}

fn main() {
    let cli = Cli::parse();
    let rt = Runtime::new().unwrap_or_else(|e| {
        eprintln!("Failed to create tokio runtime: {e}");
        std::process::exit(1);
    });

    robotcraft_core::audit::set_surface(if cli.mcp { "mcp" } else { "cli" });
    let (store, store_warning) = robotcraft_core::audit::open_store();
    if let Some(warning) = store_warning {
        eprintln!("[robotcraft] audit log kept in memory only: {warning}");
    }

    if cli.mcp {
        run_mcp_stdio(&rt, &store);
        return;
    }

    match cli.command {
        Some(Commands::Status) => {
            let res = rt.block_on(dispatch(Command::Status, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Robots) => {
            let res = rt.block_on(dispatch(Command::ListRobots, &store));
            println!(
                "{}",
                serde_json::to_string_pretty(&res["available_robots"]).unwrap_or_default()
            );
        }
        Some(Commands::Telemetry { robot_id }) => {
            let res = rt.block_on(dispatch(Command::GetTelemetry { robot_id }, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Teleop {
            x,
            y,
            z,
            robot,
            confirm,
        }) => {
            let res = rt.block_on(dispatch(
                Command::TeleopTwist {
                    linear_x: x,
                    linear_y: y,
                    angular_z: z,
                    robot_id: robot,
                    confirm,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Model) => {
            let res = rt.block_on(dispatch(Command::GetRobotModel, &store));
            println!(
                "{}",
                serde_json::to_string_pretty(&res["model"]).unwrap_or_default()
            );
        }
        Some(Commands::Fk { angles }) => {
            let res = rt.block_on(dispatch(
                Command::CalculateFk {
                    joint_angles: angles,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Estop { reason }) => {
            let res = rt.block_on(dispatch(Command::EmergencyStop { reason }, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Peers) => {
            let res = rt.block_on(dispatch(Command::ProbePeers, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Peer { id }) => {
            let res = rt.block_on(dispatch(Command::PeerDetail { id }, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PeerGet { id, read }) => {
            let res = rt.block_on(dispatch(Command::PeerGet { id, read }, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::HilBoomy { speed, seconds }) => {
            let code = run_hil_boomy(&rt, &store, speed, seconds);
            std::process::exit(code);
        }
        Some(Commands::SimStep {
            robot,
            seconds,
            confirm,
        }) => {
            let res = rt.block_on(dispatch(
                Command::SimStep {
                    robot,
                    seconds,
                    confirm,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::SaschibotSpec { subsystem }) => {
            let res = rt.block_on(dispatch(Command::SaschibotSpec { subsystem }, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Audit { limit }) => {
            let res = rt.block_on(dispatch(Command::AuditLog { limit }, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Yahboom {
            operation,
            param1,
            confirm,
        }) => {
            let res = rt.block_on(dispatch(
                Command::YahboomCall {
                    operation,
                    param1,
                    confirm,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Vla) => {
            let res = rt.block_on(dispatch(Command::VlaSnapshot, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Loona {
            tool,
            operation,
            host,
            payload_hex,
            confirm,
        }) => {
            let res = rt.block_on(dispatch(
                Command::LoonaCall {
                    tool,
                    operation,
                    host,
                    payload_hex,
                    confirm,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::VlaCall {
            tool,
            operation,
            task_hint,
            target,
            model_key,
            confirm,
        }) => {
            let res = rt.block_on(dispatch(
                Command::VlaCall {
                    tool,
                    operation,
                    task_hint,
                    target,
                    model_key,
                    confirm,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Urdf { path }) => {
            let res = rt.block_on(dispatch(
                Command::UrdfPose {
                    path,
                    joints: Vec::new(),
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Isaac) => {
            let res = rt.block_on(dispatch(Command::IsaacSnapshot, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::IsaacStart { scene, confirm }) => {
            let res = rt.block_on(dispatch(
                Command::IsaacStart {
                    scene_name: scene,
                    confirm,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Floorplan) => {
            let res = rt.block_on(dispatch(Command::FloorplanTwin, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::LidarScan {
            x,
            y,
            yaw_deg,
            rays,
            max_range_m,
        }) => {
            let res = rt.block_on(dispatch(
                Command::SimulateLidarScan {
                    x,
                    y,
                    yaw_deg,
                    rays,
                    max_range_m,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PlanPatrol {
            robot,
            start_x,
            start_y,
            goal_x,
            goal_y,
        }) => {
            let res = rt.block_on(dispatch(
                Command::PlanPatrolPath {
                    robot_id: robot,
                    start_x,
                    start_y,
                    goal_x,
                    goal_y,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Doorways { robot }) => {
            let res = rt.block_on(dispatch(
                Command::CheckDoorwayClearance { robot_id: robot },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PuckStatus { port }) => {
            let res = rt.block_on(dispatch(
                Command::LidarStatus {
                    port: opt_port(&port),
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PuckScan { timeout_s, port }) => {
            let res = rt.block_on(dispatch(
                Command::LidarScan {
                    port: opt_port(&port),
                    timeout_s,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PuckWatch {
            zone,
            angle_min,
            angle_max,
            dist_min_mm,
            dist_max_mm,
            timeout_s,
            tolerance_mm,
            port,
        }) => {
            let res = rt.block_on(dispatch(
                Command::LidarWatch {
                    port: opt_port(&port),
                    zone,
                    angle_min,
                    angle_max,
                    dist_min_mm,
                    dist_max_mm,
                    timeout_s,
                    tolerance_mm,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Intent { cmd }) => {
            let action = match cmd {
                IntentCli::List { status, robot } => {
                    robotcraft_core::intent::model::IntentAction::List {
                        status,
                        robot_id: robot,
                    }
                }
                IntentCli::Show { intent_id } => {
                    robotcraft_core::intent::model::IntentAction::Show { intent_id }
                }
                IntentCli::Commit {
                    robot,
                    purpose,
                    parent_id,
                    plan_json,
                    assumptions_json,
                } => {
                    let active_plan = plan_json
                        .as_deref()
                        .and_then(|s| serde_json::from_str(s).ok())
                        .unwrap_or_default();
                    let assumptions = assumptions_json
                        .as_deref()
                        .and_then(|s| serde_json::from_str(s).ok())
                        .unwrap_or_default();
                    robotcraft_core::intent::model::IntentAction::Commit {
                        robot_id: robot,
                        purpose,
                        parent_id,
                        assumptions,
                        value_invariants: None,
                        active_plan,
                        max_revisions: None,
                        grounding: None,
                    }
                }
                IntentCli::Evaluate { intent_id } => {
                    robotcraft_core::intent::model::IntentAction::Evaluate {
                        intent_id,
                        grounding: None,
                    }
                }
                IntentCli::Revise {
                    intent_id,
                    rationale,
                    plan_json,
                    assumptions_json,
                } => {
                    let active_plan = plan_json
                        .as_deref()
                        .and_then(|s| serde_json::from_str(s).ok());
                    let assumptions = assumptions_json
                        .as_deref()
                        .and_then(|s| serde_json::from_str(s).ok());
                    robotcraft_core::intent::model::IntentAction::Revise {
                        intent_id,
                        rationale,
                        active_plan,
                        assumptions,
                        grounding: None,
                    }
                }
                IntentCli::Step { intent_id, confirm } => {
                    robotcraft_core::intent::model::IntentAction::Step {
                        intent_id,
                        confirm,
                        grounding: None,
                    }
                }
                IntentCli::Suspend { intent_id, reason } => {
                    robotcraft_core::intent::model::IntentAction::Suspend { intent_id, reason }
                }
                IntentCli::Abandon { intent_id, reason } => {
                    robotcraft_core::intent::model::IntentAction::Abandon { intent_id, reason }
                }
                IntentCli::History { intent_id, limit } => {
                    robotcraft_core::intent::model::IntentAction::History {
                        intent_id,
                        limit: Some(limit),
                    }
                }
            };
            let res = rt.block_on(dispatch(Command::Intent { action }, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Scad { cmd }) => {
            let command = match cmd {
                ScadCli::Status => Command::ScadStatus,
                ScadCli::List { robot } => Command::ScadList { robot_id: robot },
                ScadCli::Check { source, param } => Command::ScadCheck {
                    source,
                    params: parse_kv_params(&param),
                },
                ScadCli::Render {
                    source,
                    output,
                    format,
                    param,
                    confirm,
                } => Command::ScadRender {
                    source,
                    output,
                    format: Some(format),
                    params: parse_kv_params(&param),
                    confirm,
                },
            };
            let res = rt.block_on(dispatch(command, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        None => {
            println!("RobotCraft CLI v{APP_VERSION} on Port {CONTROL_PORT}");
            println!("Use --help to view available commands or --mcp to start JSON-RPC server.");
        }
    }
}

/// Interactive Boomy check. Exit 0 = drove and stopped; 2 = refused before moving;
/// 3 = a step failed (stop and e-stop were sent).
fn run_hil_boomy(rt: &Runtime, store: &DatabaseStore, speed: f32, seconds: f32) -> i32 {
    use robotcraft_core::hil;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    let speed = hil::clamp_speed(speed);
    let seconds = hil::clamp_seconds(seconds);
    let telemetry = |rt: &Runtime| {
        rt.block_on(dispatch(
            Command::GetTelemetry {
                robot_id: "boomy".to_string(),
            },
            store,
        ))
    };
    let stop = |rt: &Runtime| {
        rt.block_on(dispatch(
            Command::TeleopTwist {
                linear_x: 0.0,
                linear_y: 0.0,
                angular_z: 0.0,
                robot_id: "boomy".to_string(),
                confirm: false,
            },
            store,
        ))
    };
    let estop = |rt: &Runtime, why: &str| {
        rt.block_on(dispatch(
            Command::EmergencyStop {
                reason: format!("hil-boomy: {why}"),
            },
            store,
        ))
    };

    eprintln!("Boomy HIL check: forward {speed:.2} m/s for {seconds:.1} s, then stop.");
    eprintln!(
        "Clear about {:.2} m in front of the robot. Ctrl+C stops it.",
        speed * seconds + 0.1
    );
    let before = telemetry(rt);
    if let Err(why) = hil::preflight(&before) {
        eprintln!("Refused, nothing was sent: {why}");
        return 2;
    }

    eprint!(
        "Type {} to drive (anything else aborts): ",
        hil::CONFIRM_WORD
    );
    let mut typed = String::new();
    if std::io::stdin().read_line(&mut typed).is_err() || !hil::confirmed(&typed) {
        eprintln!("Aborted, nothing was sent.");
        return 2;
    }

    let interrupted = Arc::new(AtomicBool::new(false));
    {
        let flag = Arc::clone(&interrupted);
        let _ = ctrlc::set_handler(move || flag.store(true, Ordering::SeqCst));
    }

    let go = rt.block_on(dispatch(
        Command::TeleopTwist {
            linear_x: speed,
            linear_y: 0.0,
            angular_z: 0.0,
            robot_id: "boomy".to_string(),
            confirm: true,
        },
        store,
    ));
    if go["success"] != json!(true) {
        let stopped = stop(rt);
        let e = estop(rt, "move command failed");
        eprintln!("Move failed; stop and e-stop sent.");
        println!(
            "{}",
            serde_json::to_string_pretty(
                &json!({ "success": false, "move": go, "stop": stopped, "estop": e })
            )
            .unwrap_or_default()
        );
        return 3;
    }

    let started = std::time::Instant::now();
    while started.elapsed().as_secs_f32() < seconds && !interrupted.load(Ordering::SeqCst) {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let driven = started.elapsed().as_secs_f32();
    let stopped = stop(rt);
    let mut code = 0;
    let mut estop_result = Value::Null;
    if stopped["success"] != json!(true) || interrupted.load(Ordering::SeqCst) {
        estop_result = estop(
            rt,
            if interrupted.load(Ordering::SeqCst) {
                "operator Ctrl+C"
            } else {
                "stop not acknowledged"
            },
        );
        if stopped["success"] != json!(true) {
            code = 3;
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(500));
    let after = telemetry(rt);

    eprintln!("{}", hil::render_table(&hil::compare(&before, &after)));
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "success": code == 0,
            "speed_mps": speed,
            "driven_s": driven,
            "interrupted": interrupted.load(Ordering::SeqCst),
            "move": go,
            "stop": stopped,
            "estop": estop_result,
            "telemetry_before": before,
            "telemetry_after": after
        }))
        .unwrap_or_default()
    );
    code
}

fn run_mcp_stdio(rt: &Runtime, store: &DatabaseStore) {
    eprintln!("[robotcraft-mcp] Starting MCP stdio loop on port {CONTROL_PORT}");
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        // PowerShell 5.1 pipes a UTF-8 BOM before the first line; without this the
        // initialize request was dropped silently.
        let trimmed = line.trim().trim_start_matches('\u{feff}');
        if trimmed.is_empty() {
            continue;
        }

        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(_) => continue,
        };

        if let Some(resp) = handle_request(rt, store, &req) {
            let _ = writeln!(stdout, "{resp}");
            let _ = stdout.flush();
        }
    }
}

/// Newest MCP revision this server speaks.
const PROTOCOL_VERSION: &str = "2026-07-28";
/// Revisions this server can answer in. On `initialize` the client's requested version is
/// echoed when listed, else [`PROTOCOL_VERSION`] (MCP version negotiation, as in devcraft).
/// Claude Code rejected a fixed 2026-07-28 reply ("protocol version is not supported"), BUG-098.
const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &[
    PROTOCOL_VERSION,
    "2025-11-25",
    "2025-06-18",
    "2025-03-26",
    "2024-11-05",
];

fn negotiate_protocol(params: Option<&serde_json::Value>) -> &'static str {
    let asked = params
        .and_then(|p| p.get("protocolVersion"))
        .and_then(serde_json::Value::as_str);
    SUPPORTED_PROTOCOL_VERSIONS
        .iter()
        .copied()
        .find(|v| Some(*v) == asked)
        .unwrap_or(PROTOCOL_VERSION)
}

/// One JSON-RPC message in, at most one response out. Notifications (no `id`) get none.
fn handle_request(rt: &Runtime, store: &DatabaseStore, req: &Value) -> Option<Value> {
    let id = req.get("id").cloned()?;
    let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");

    let resp = match method {
        "initialize" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": negotiate_protocol(req.get("params")),
                "capabilities": { "tools": {}, "resources": {} },
                "serverInfo": { "name": "robotcraft-mcp", "version": APP_VERSION }
            }
        }),
        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "tools": [
                    { "name": "robot_status", "description": "Check RobotCraft status and active drivers", "inputSchema": { "type": "object", "properties": {} } },
                    {
                        "name": "peer_detail",
                        "description": "One fleet peer from the registry: spec, live probe state (disabled, offline, up, degraded, simulated, live), read names, recent state changes. Read-only.",
                        "inputSchema": { "type": "object", "properties": { "id": { "type": "string", "description": "Registry id or server name, e.g. mujoco or mujoco-mcp" } }, "required": ["id"] }
                    },
                    {
                        "name": "peer_get",
                        "description": "GET one whitelisted read path of a fleet peer (names from peer_detail). Never posts; other names return not_implemented.",
                        "inputSchema": { "type": "object", "properties": { "id": { "type": "string" }, "read": { "type": "string" } }, "required": ["id", "read"] }
                    },
                    {
                        "name": "sim_step",
                        "description": "Run a simulated robot in mujoco-mcp (same machine) for a few seconds, return its pose, and stop the job. saschibot stands; unitree_go2 walks a fixed trot and also returns distance, speed and whether it is still upright. Starting a simulation needs confirm=true.",
                        "inputSchema": { "type": "object", "properties": { "robot": { "type": "string", "enum": ["saschibot", "unitree_go2"] }, "seconds": { "type": "number", "minimum": 0.2, "maximum": 10 }, "confirm": { "type": "boolean" } } }
                    },
                    {
                        "name": "saschibot_spec",
                        "description": "Saschibot design data (not telemetry; no hardware exists yet): arm, lift, base, head, dock, gripper, bom, makerspace or all.",
                        "inputSchema": { "type": "object", "properties": { "subsystem": { "type": "string", "enum": ["all", "arm", "lift", "base", "head", "dock", "gripper", "bom", "makerspace"] } } }
                    },
                    {
                        "name": "audit_log",
                        "description": "Newest entries of the persistent audit log: every gated or stop command, including ones a gate held.",
                        "inputSchema": { "type": "object", "properties": { "limit": { "type": "integer", "minimum": 1, "maximum": 500 } } }
                    },
                    { "name": "robot_list", "description": "List supported robot hardware platforms", "inputSchema": { "type": "object", "properties": {} } },
                    {
                        "name": "robot_telemetry",
                        "description": "Fetch real-time robot battery, motors, and velocity metrics",
                        "inputSchema": {
                            "type": "object",
                            "properties": { "robot_id": { "type": "string" } },
                            "required": ["robot_id"]
                        }
                    },
                    {
                        "name": "robot_teleop",
                        "description": "Dispatch linear and angular twist velocities to robot base",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "linear_x": { "type": "number" },
                                "linear_y": { "type": "number" },
                                "angular_z": { "type": "number" },
                                "robot_id": { "type": "string", "description": "yahboom_rover routes to yahboom-mcp. Other ids stay simulated." },
                                "confirm": { "type": "boolean", "description": "Required before Yahboom motion is posted." }
                            }
                        }
                    },
                    {
                        "name": "robot_estop",
                        "description": "Activate emergency stop. Also posts yahboom-mcp /api/v1/stop_all when that server is enabled.",
                        "inputSchema": {
                            "type": "object",
                            "properties": { "reason": { "type": "string" } },
                            "required": ["reason"]
                        }
                    },
                    { "name": "robot_peers", "description": "Probe yahboom-mcp (:10892) and vla-mcp (:11024). Does not move hardware.", "inputSchema": { "type": "object", "properties": {} } },
                    {
                        "name": "yahboom_call",
                        "description": "Call yahboom_tool on yahboom-mcp. Motion verbs require confirm=true.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "operation": { "type": "string" },
                                "param1": { "type": "string" },
                                "confirm": { "type": "boolean" }
                            },
                            "required": ["operation"]
                        }
                    },
                    {
                        "name": "loona_call",
                        "description": "Call a whitelisted tool on loona-mcp (:11069). Active TX ops (send_binary_frame, mtls_request, shell, push) require confirm=true.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "tool": { "type": "string", "description": "loona_status, loona_probe, loona_protocol, loona_shell, or loona_hardware" },
                                "operation": { "type": "string" },
                                "host": { "type": "string" },
                                "payload_hex": { "type": "string" },
                                "confirm": { "type": "boolean" }
                            },
                            "required": ["tool"]
                        }
                    },
                    { "name": "vla_snapshot", "description": "Read vla-mcp status, weight catalog, tool list, and fleet bridge.", "inputSchema": { "type": "object", "properties": {} } },
                    {
                        "name": "vla_call",
                        "description": "Whitelisted vla-mcp control call. download requires confirm=true.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "tool": { "type": "string" },
                                "operation": { "type": "string" },
                                "task_hint": { "type": "string" },
                                "target": { "type": "string" },
                                "model_key": { "type": "string" },
                                "confirm": { "type": "boolean" }
                            },
                            "required": ["tool", "operation"]
                        }
                    },
                    {
                        "name": "urdf_pose",
                        "description": "Pose links from a URDF file. Empty path loads the Nori expanded URDF. Does not move hardware.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "path": { "type": "string" },
                                "joints": { "type": "array", "items": { "type": "object" } }
                            }
                        }
                    },
                    { "name": "isaac_snapshot", "description": "Read isaac-mcp health and scenes. Does not start a simulation.", "inputSchema": { "type": "object", "properties": {} } },
                    {
                        "name": "isaac_start",
                        "description": "POST isaac-mcp /api/jobs/start. Requires confirm=true.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "scene_name": { "type": "string" },
                                "confirm": { "type": "boolean" }
                            },
                            "required": ["scene_name"]
                        }
                    },
                    {
                        "name": "robotcraft_skill_read",
                        "description": "Read a bundled RobotCraft skill (SKILL.md) by id or robotcraft://skills/ URI.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "id": {
                                    "type": "string",
                                    "description": "Skill id (e.g. 'robotcraft-workflow', 'robotcraft-urdf-kinematics', 'robotcraft-safety') or URI."
                                }
                            },
                            "required": ["id"]
                        }
                    },
                    {
                        "name": "floorplan_twin",
                        "description": "Get the 2D Vienna Altbau Apartment Floorplan Digital Twin (walls, doorways, obstacles).",
                        "inputSchema": { "type": "object", "properties": {} }
                    },
                    {
                        "name": "simulate_lidar_scan",
                        "description": "Cast 360-degree 2D LIDAR rays from (x, y, yaw_deg) against the apartment floorplan walls and furniture.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "x": { "type": "number", "description": "Robot X coordinate in meters (0..12)" },
                                "y": { "type": "number", "description": "Robot Y coordinate in meters (0..8)" },
                                "yaw_deg": { "type": "number", "description": "Heading in degrees" },
                                "rays": { "type": "integer", "description": "Number of LIDAR rays (8..360)" },
                                "max_range_m": { "type": "number", "description": "Max LIDAR range in meters" }
                            }
                        }
                    },
                    {
                        "name": "plan_patrol_path",
                        "description": "Occupancy-grid A* patrol path planner with robot footprint clearance.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "robot_id": { "type": "string" },
                                "start_x": { "type": "number" },
                                "start_y": { "type": "number" },
                                "goal_x": { "type": "number" },
                                "goal_y": { "type": "number" }
                            }
                        }
                    },
                    {
                        "name": "check_doorway_clearance",
                        "description": "Check all apartment doorways against a robot's physical footprint width.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "robot_id": { "type": "string" }
                            }
                        }
                    },
                    {
                        "name": "lidar_status",
                        "description": "Probe a USB YDLIDAR puck directly (in-process Rust driver, no peer server): port, baud, model, firmware, hardware, serial, health. Optional port.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "port": { "type": "string", "description": "Optional serial port (e.g. COM9); auto-discovers CP210x/CH340 when omitted" }
                            }
                        }
                    },
                    {
                        "name": "lidar_scan",
                        "description": "Direct USB YDLIDAR single 360-degree scan: points with angle_deg, distance_mm, quality, is_valid. No peer server needed.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "port": { "type": "string" },
                                "timeout_s": { "type": "number", "description": "Capture window in seconds (0.5..30, default 3)" }
                            }
                        }
                    },
                    {
                        "name": "lidar_watch",
                        "description": "Direct USB YDLIDAR zone watch: baseline is the first rotation; returns when the zone flips present/clear or its nearest distance shifts beyond tolerance_mm on 2 consecutive rotations, or on timeout.",
                        "inputSchema": {
                            "type": "object",
                            "required": ["angle_min", "angle_max"],
                            "properties": {
                                "port": { "type": "string" },
                                "zone": { "type": "string", "description": "Zone name (default 'zone')" },
                                "angle_min": { "type": "number", "description": "Wedge start in degrees (wraps across 0)" },
                                "angle_max": { "type": "number", "description": "Wedge end in degrees (0..360 = full circle)" },
                                "dist_min_mm": { "type": "number" },
                                "dist_max_mm": { "type": "number", "description": "0 = unbounded" },
                                "timeout_s": { "type": "number", "description": "Watch window 1..120 s (default 10)" },
                                "tolerance_mm": { "type": "number", "description": "Distance delta threshold (default 150)" }
                            }
                        }
                    },
                    {
                        "name": "robot_intent",
                        "description": "IDEAI (Intent-Driven Embodied AI) commitment kernel: commit, evaluate, revise, step, suspend, abandon, show, list, or inspect history of explicit revisable robot commitments.",
                        "inputSchema": {
                            "type": "object",
                            "required": ["action"],
                            "properties": {
                                "action": {
                                    "type": "string",
                                    "enum": ["list", "show", "commit", "evaluate", "revise", "step", "suspend", "abandon", "history"]
                                },
                                "intent_id": { "type": "string" },
                                "robot_id": { "type": "string" },
                                "purpose": { "type": "string" },
                                "parent_id": { "type": "string" },
                                "rationale": { "type": "string" },
                                "reason": { "type": "string" },
                                "status": { "type": "string" },
                                "confirm": { "type": "boolean" },
                                "limit": { "type": "integer" },
                                "max_revisions": { "type": "integer" },
                                "assumptions": { "type": "array" },
                                "value_invariants": { "type": "array" },
                                "active_plan": { "type": "array" },
                                "grounding": { "type": "object" }
                            }
                        }
                    },
                    {
                        "name": "scad_status",
                        "description": "Probe local OpenSCAD CLI and BOSL2 library availability plus discovered parametric .scad part counts.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {}
                        }
                    },
                    {
                        "name": "scad_list",
                        "description": "List parametric OpenSCAD / BOSL2 .scad parts in assets/ with their BOSL2 includes and customizable parameters.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "robot_id": { "type": "string", "description": "Optional robot folder filter (e.g. 'saschibot')" }
                            }
                        }
                    },
                    {
                        "name": "scad_check",
                        "description": "Validate a .scad file and its BOSL2 includes via read-only CSG evaluation without writing project outputs.",
                        "inputSchema": {
                            "type": "object",
                            "required": ["source"],
                            "properties": {
                                "source": { "type": "string", "description": "Repo-relative path to the .scad file" },
                                "params": { "type": "object", "description": "Optional OpenSCAD -D key/value overrides" }
                            }
                        }
                    },
                    {
                        "name": "scad_render",
                        "description": "Plan or render a parametric OpenSCAD / BOSL2 .scad part to stl, 3mf, dxf, svg, png, off, or csg. Dry-run unless confirm=true.",
                        "inputSchema": {
                            "type": "object",
                            "required": ["source"],
                            "properties": {
                                "source": { "type": "string", "description": "Repo-relative path to the .scad file" },
                                "output": { "type": "string", "description": "Optional repo-relative output file path" },
                                "format": { "type": "string", "enum": ["stl", "3mf", "dxf", "svg", "png", "off", "csg"] },
                                "params": { "type": "object", "description": "Optional OpenSCAD -D key/value overrides" },
                                "confirm": { "type": "boolean", "description": "Set true to execute OpenSCAD and write output" }
                            }
                        }
                    }
                ]
            }
        }),
        "tools/call" => {
            let params = req.get("params").cloned().unwrap_or(Value::Null);
            let tool_name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));

            let tool_res = match tool_name {
                "robot_status" => rt.block_on(dispatch(Command::Status, store)),
                "peer_detail" => {
                    let id = args["id"].as_str().unwrap_or("").to_string();
                    rt.block_on(dispatch(Command::PeerDetail { id }, store))
                }
                "peer_get" => {
                    let id = args["id"].as_str().unwrap_or("").to_string();
                    let read = args["read"].as_str().unwrap_or("").to_string();
                    rt.block_on(dispatch(Command::PeerGet { id, read }, store))
                }
                "audit_log" => {
                    let limit = args["limit"].as_u64().unwrap_or(20) as usize;
                    rt.block_on(dispatch(Command::AuditLog { limit }, store))
                }
                "sim_step" => {
                    let seconds = args["seconds"].as_f64().unwrap_or(1.0) as f32;
                    let confirm = args["confirm"].as_bool().unwrap_or(false);
                    let robot = args["robot"].as_str().unwrap_or("saschibot").to_string();
                    rt.block_on(dispatch(
                        Command::SimStep {
                            robot,
                            seconds,
                            confirm,
                        },
                        store,
                    ))
                }
                "saschibot_spec" => {
                    let subsystem = args["subsystem"].as_str().unwrap_or("all").to_string();
                    rt.block_on(dispatch(Command::SaschibotSpec { subsystem }, store))
                }
                "robot_list" => rt.block_on(dispatch(Command::ListRobots, store)),
                "robot_telemetry" => {
                    let id = args["robot_id"]
                        .as_str()
                        .unwrap_or("unitree_go2")
                        .to_string();
                    rt.block_on(dispatch(Command::GetTelemetry { robot_id: id }, store))
                }
                "robot_teleop" => {
                    let lx = args["linear_x"].as_f64().unwrap_or(0.0) as f32;
                    let ly = args["linear_y"].as_f64().unwrap_or(0.0) as f32;
                    let az = args["angular_z"].as_f64().unwrap_or(0.0) as f32;
                    let robot_id = args["robot_id"].as_str().unwrap_or("studio").to_string();
                    let confirm = args["confirm"].as_bool().unwrap_or(false);
                    rt.block_on(dispatch(
                        Command::TeleopTwist {
                            linear_x: lx,
                            linear_y: ly,
                            angular_z: az,
                            robot_id,
                            confirm,
                        },
                        store,
                    ))
                }
                "robot_estop" => {
                    let r = args["reason"]
                        .as_str()
                        .unwrap_or("MCP emergency stop")
                        .to_string();
                    rt.block_on(dispatch(Command::EmergencyStop { reason: r }, store))
                }
                "robot_peers" => rt.block_on(dispatch(Command::ProbePeers, store)),
                "yahboom_call" => {
                    let operation = args["operation"]
                        .as_str()
                        .unwrap_or("health_check")
                        .to_string();
                    let param1 = args["param1"].as_str().map(str::to_string);
                    let confirm = args["confirm"].as_bool().unwrap_or(false);
                    rt.block_on(dispatch(
                        Command::YahboomCall {
                            operation,
                            param1,
                            confirm,
                        },
                        store,
                    ))
                }
                "loona_call" => {
                    let tool = args["tool"].as_str().unwrap_or("loona_status").to_string();
                    let operation = args["operation"].as_str().unwrap_or("").to_string();
                    let host = args["host"].as_str().map(str::to_string);
                    let payload_hex = args["payload_hex"].as_str().map(str::to_string);
                    let confirm = args["confirm"].as_bool().unwrap_or(false);
                    rt.block_on(dispatch(
                        Command::LoonaCall {
                            tool,
                            operation,
                            host,
                            payload_hex,
                            confirm,
                        },
                        store,
                    ))
                }
                "vla_snapshot" => rt.block_on(dispatch(Command::VlaSnapshot, store)),
                "urdf_pose" => {
                    let path = args["path"].as_str().unwrap_or("").to_string();
                    let joints = args["joints"]
                        .as_array()
                        .map(|rows| {
                            rows.iter()
                                .filter_map(|row| {
                                    let name = row.get("name")?.as_str()?.to_string();
                                    let angle = row.get("angle")?.as_f64()? as f32;
                                    Some((name, angle))
                                })
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_default();
                    rt.block_on(dispatch(Command::UrdfPose { path, joints }, store))
                }
                "isaac_snapshot" => rt.block_on(dispatch(Command::IsaacSnapshot, store)),
                "isaac_start" => {
                    let scene_name = args["scene_name"].as_str().unwrap_or("").to_string();
                    let confirm = args["confirm"].as_bool().unwrap_or(false);
                    rt.block_on(dispatch(
                        Command::IsaacStart {
                            scene_name,
                            confirm,
                        },
                        store,
                    ))
                }
                "vla_call" => {
                    let tool = args["tool"].as_str().unwrap_or("").to_string();
                    let operation = args["operation"].as_str().unwrap_or("").to_string();
                    let task_hint = args["task_hint"].as_str().map(str::to_string);
                    let target = args["target"].as_str().map(str::to_string);
                    let model_key = args["model_key"].as_str().map(str::to_string);
                    let confirm = args["confirm"].as_bool().unwrap_or(false);
                    rt.block_on(dispatch(
                        Command::VlaCall {
                            tool,
                            operation,
                            task_hint,
                            target,
                            model_key,
                            confirm,
                        },
                        store,
                    ))
                }
                "robotcraft_skill_read" => {
                    let key = args["id"].as_str().unwrap_or("");
                    match get_skill(key) {
                        Some(skill) => json!({
                            "success": true,
                            "id": skill.id,
                            "title": skill.title,
                            "uri": skill.uri,
                            "content": skill.content
                        }),
                        None => {
                            let available: Vec<&str> =
                                bundled_skills().iter().map(|s| s.id).collect();
                            json!({
                                "success": false,
                                "error": format!("Unknown skill '{key}'"),
                                "available": available
                            })
                        }
                    }
                }
                "floorplan_twin" => rt.block_on(dispatch(Command::FloorplanTwin, store)),
                "simulate_lidar_scan" => {
                    let x = args["x"].as_f64().unwrap_or(2.5) as f32;
                    let y = args["y"].as_f64().unwrap_or(3.7) as f32;
                    let yaw_deg = args["yaw_deg"].as_f64().unwrap_or(0.0) as f32;
                    let rays = args["rays"].as_u64().unwrap_or(72) as usize;
                    let max_range_m = args["max_range_m"].as_f64().unwrap_or(10.0) as f32;
                    rt.block_on(dispatch(
                        Command::SimulateLidarScan {
                            x,
                            y,
                            yaw_deg,
                            rays,
                            max_range_m,
                        },
                        store,
                    ))
                }
                "plan_patrol_path" => {
                    let robot_id = args["robot_id"].as_str().unwrap_or("saschibot").to_string();
                    let start_x = args["start_x"].as_f64().unwrap_or(1.5) as f32;
                    let start_y = args["start_y"].as_f64().unwrap_or(3.7) as f32;
                    let goal_x = args["goal_x"].as_f64().unwrap_or(8.0) as f32;
                    let goal_y = args["goal_y"].as_f64().unwrap_or(3.2) as f32;
                    rt.block_on(dispatch(
                        Command::PlanPatrolPath {
                            robot_id,
                            start_x,
                            start_y,
                            goal_x,
                            goal_y,
                        },
                        store,
                    ))
                }
                "check_doorway_clearance" => {
                    let robot_id = args["robot_id"].as_str().unwrap_or("saschibot").to_string();
                    rt.block_on(dispatch(Command::CheckDoorwayClearance { robot_id }, store))
                }
                "lidar_status" => {
                    let port = args["port"]
                        .as_str()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string);
                    rt.block_on(dispatch(Command::LidarStatus { port }, store))
                }
                "lidar_scan" => {
                    let port = args["port"]
                        .as_str()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string);
                    let timeout_s = args["timeout_s"].as_f64().unwrap_or(3.0) as f32;
                    rt.block_on(dispatch(Command::LidarScan { port, timeout_s }, store))
                }
                "lidar_watch" => {
                    let port = args["port"]
                        .as_str()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string);
                    let zone = args["zone"].as_str().unwrap_or("zone").to_string();
                    let angle_min = args["angle_min"].as_f64().unwrap_or(0.0) as f32;
                    let angle_max = args["angle_max"].as_f64().unwrap_or(360.0) as f32;
                    let dist_min_mm = args["dist_min_mm"].as_f64().unwrap_or(0.0) as f32;
                    let dist_max_mm = args["dist_max_mm"].as_f64().unwrap_or(0.0) as f32;
                    let timeout_s = args["timeout_s"].as_f64().unwrap_or(10.0) as f32;
                    let tolerance_mm = args["tolerance_mm"].as_f64().unwrap_or(150.0) as f32;
                    rt.block_on(dispatch(
                        Command::LidarWatch {
                            port,
                            zone,
                            angle_min,
                            angle_max,
                            dist_min_mm,
                            dist_max_mm,
                            timeout_s,
                            tolerance_mm,
                        },
                        store,
                    ))
                }
                "robot_intent" => {
                    match serde_json::from_value::<robotcraft_core::intent::model::IntentAction>(
                        args.clone(),
                    ) {
                        Ok(action) => rt.block_on(dispatch(Command::Intent { action }, store)),
                        Err(err) => json!({
                            "success": false,
                            "error": format!("Invalid robot_intent arguments: {err}")
                        }),
                    }
                }
                "scad_status" => rt.block_on(dispatch(Command::ScadStatus, store)),
                "scad_list" => {
                    let robot_id = args["robot_id"]
                        .as_str()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string);
                    rt.block_on(dispatch(Command::ScadList { robot_id }, store))
                }
                "scad_check" => {
                    let source = args["source"].as_str().unwrap_or("").to_string();
                    let params = parse_json_params(&args["params"]);
                    rt.block_on(dispatch(Command::ScadCheck { source, params }, store))
                }
                "scad_render" => {
                    let source = args["source"].as_str().unwrap_or("").to_string();
                    let output = args["output"]
                        .as_str()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string);
                    let format = args["format"]
                        .as_str()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string);
                    let params = parse_json_params(&args["params"]);
                    let confirm = args["confirm"].as_bool().unwrap_or(false);
                    rt.block_on(dispatch(
                        Command::ScadRender {
                            source,
                            output,
                            format,
                            params,
                            confirm,
                        },
                        store,
                    ))
                }
                unknown => {
                    json!({ "success": false, "error": format!("Unknown tool '{unknown}'") })
                }
            };

            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "content": [{ "type": "text", "text": tool_res.to_string() }] }
            })
        }
        "resources/list" => {
            let resources: Vec<Value> = bundled_skills()
                .iter()
                .map(|skill| {
                    json!({
                        "uri": skill.uri,
                        "name": skill.title,
                        "description": skill.summary,
                        "mimeType": "text/markdown"
                    })
                })
                .collect();
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "resources": resources }
            })
        }
        "resources/read" => {
            let uri = req
                .pointer("/params/uri")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            match get_skill(uri) {
                Some(skill) => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "contents": [{
                            "uri": skill.uri,
                            "mimeType": "text/markdown",
                            "text": skill.content
                        }]
                    }
                }),
                None => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32602, "message": format!("Unknown resource URI '{uri}'") }
                }),
            }
        }
        _ => {
            json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": "Method not found" } })
        }
    };
    Some(resp)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rt_and_store() -> (Runtime, DatabaseStore) {
        let rt = Runtime::new().unwrap_or_else(|_| std::process::exit(1));
        let store = DatabaseStore::open_in_memory().unwrap_or_else(|_| std::process::exit(1));
        (rt, store)
    }

    #[test]
    fn tools_list_has_the_documented_twenty_three() {
        let (rt, store) = rt_and_store();
        let resp = handle_request(
            &rt,
            &store,
            &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
        );
        let tools = resp
            .as_ref()
            .and_then(|r| r.pointer("/result/tools"))
            .and_then(|t| t.as_array())
            .cloned()
            .unwrap_or_default();
        let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
        assert_eq!(names.len(), 31, "{names:?}");
        for expected in [
            "lidar_status",
            "lidar_scan",
            "lidar_watch",
            "robot_status",
            "robot_teleop",
            "robot_estop",
            "yahboom_call",
            "loona_call",
            "vla_call",
            "isaac_start",
            "urdf_pose",
            "robotcraft_skill_read",
            "peer_detail",
            "peer_get",
            "audit_log",
            "saschibot_spec",
            "sim_step",
            "robot_intent",
            "scad_status",
            "scad_list",
            "scad_check",
            "scad_render",
        ] {
            assert!(names.contains(&expected), "missing {expected}");
        }
    }

    #[test]
    fn lidar_watch_rejects_invalid_zone_without_touching_hardware() {
        let (rt, store) = rt_and_store();
        let resp = handle_request(
            &rt,
            &store,
            &json!({
                "jsonrpc": "2.0",
                "id": 5,
                "method": "tools/call",
                "params": {
                    "name": "lidar_watch",
                    "arguments": { "angle_min": 10.0, "angle_max": 10.0 }
                }
            }),
        );
        let text = resp
            .as_ref()
            .and_then(|r| r.pointer("/result/content/0/text"))
            .and_then(|t| t.as_str())
            .unwrap_or("");
        assert!(
            text.contains("angle_min and angle_max must differ"),
            "unexpected lidar_watch response: {text}"
        );
    }

    #[test]
    fn robot_intent_mcp_commit_and_list_roundtrip() {
        let (rt, store) = rt_and_store();
        let commit_req = json!({
            "jsonrpc": "2.0",
            "id": 99,
            "method": "tools/call",
            "params": {
                "name": "robot_intent",
                "arguments": {
                    "action": "commit",
                    "robot_id": "saschibot",
                    "purpose": "Verify MCP intent roundtrip"
                }
            }
        });
        let resp = handle_request(&rt, &store, &commit_req);
        let text = resp
            .as_ref()
            .and_then(|r| r.pointer("/result/content/0/text"))
            .and_then(|t| t.as_str())
            .unwrap_or("");
        let parsed: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        assert_eq!(parsed["success"], true);
        assert_eq!(parsed["commitment"]["status"], "committed");
    }

    #[test]
    fn notifications_get_no_response_and_unknown_methods_error() {
        let (rt, store) = rt_and_store();
        let note = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
        assert!(handle_request(&rt, &store, &note).is_none());
        let unknown = handle_request(
            &rt,
            &store,
            &json!({ "jsonrpc": "2.0", "id": 7, "method": "no/such" }),
        );
        assert_eq!(
            unknown.as_ref().and_then(|r| r.pointer("/error/code")),
            Some(&json!(-32601))
        );
    }

    #[test]
    fn initialize_reports_protocol_and_version() {
        let (rt, store) = rt_and_store();
        let resp = handle_request(
            &rt,
            &store,
            &json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize" }),
        );
        let result = resp.as_ref().and_then(|r| r.get("result")).cloned();
        assert_eq!(
            result.as_ref().and_then(|r| r.get("protocolVersion")),
            Some(&json!("2026-07-28"))
        );
        assert_eq!(
            result
                .as_ref()
                .and_then(|r| r.pointer("/serverInfo/version")),
            Some(&json!(APP_VERSION))
        );
    }

    #[test]
    fn teleop_tool_call_without_confirm_is_held() {
        let (rt, store) = rt_and_store();
        let resp = handle_request(
            &rt,
            &store,
            &json!({
                "jsonrpc": "2.0", "id": 3, "method": "tools/call",
                "params": { "name": "robot_teleop", "arguments": { "robot_id": "boomy", "linear_x": 0.3 } }
            }),
        );
        let text = resp
            .as_ref()
            .and_then(|r| r.pointer("/result/content/0/text"))
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string();
        assert!(text.contains("confirm_required"), "{text}");
        assert!(!text.contains("\"dispatched\":true"), "{text}");
    }

    #[test]
    fn hil_boomy_parses_with_safe_defaults() {
        let cli = Cli::try_parse_from(["robotcraft-cli", "hil-boomy"]);
        assert!(cli.is_ok());
        if let Ok(Cli {
            command: Some(Commands::HilBoomy { speed, seconds }),
            ..
        }) = cli
        {
            assert!(speed <= robotcraft_core::hil::MAX_SPEED_MPS);
            assert!(seconds <= robotcraft_core::hil::MAX_SECONDS);
        }
    }

    #[test]
    fn cli_parses_lidar_and_patrol_subcommands() {
        let cli = Cli::try_parse_from([
            "robotcraft-cli",
            "lidar-scan",
            "--x",
            "2.5",
            "--y",
            "3.7",
            "--rays",
            "72",
        ]);
        assert!(cli.is_ok());

        let cli_patrol = Cli::try_parse_from([
            "robotcraft-cli",
            "plan-patrol",
            "--robot",
            "saschibot",
            "--start-x",
            "1.5",
            "--goal-x",
            "8.0",
        ]);
        assert!(cli_patrol.is_ok());
    }

    #[test]
    fn bundled_skills_exist_for_mcp_resources() {
        let skills = bundled_skills();
        assert!(!skills.is_empty());
        assert!(get_skill(skills[0].id).is_some());
    }
}

#[cfg(test)]
mod bug098_negotiate_tests {
    use super::*;

    #[test]
    fn initialize_echoes_a_supported_client_version() {
        let p = |v: &str| serde_json::json!({ "protocolVersion": v });
        assert_eq!(negotiate_protocol(Some(&p("2024-11-05"))), "2024-11-05");
        assert_eq!(negotiate_protocol(Some(&p("2025-06-18"))), "2025-06-18");
        assert_eq!(negotiate_protocol(Some(&p("1999-01-01"))), PROTOCOL_VERSION);
        assert_eq!(negotiate_protocol(None), PROTOCOL_VERSION);
    }
}
