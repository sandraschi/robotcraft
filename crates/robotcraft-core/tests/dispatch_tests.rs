//! Integration and dispatch verification tests for RobotCraft.
use databasecraft_store::DatabaseStore;
use robotcraft_core::{dispatch, Command};

#[tokio::test]
async fn test_robotcraft_status_and_control_port() -> Result<(), Box<dyn std::error::Error>> {
    let store = DatabaseStore::open_in_memory()?;
    let res = dispatch(Command::Status, &store).await;
    assert_eq!(res["success"], true);
    assert_eq!(res["app"], "robotcraft");
    assert_eq!(res["control_port"], 14116);
    Ok(())
}

#[tokio::test]
async fn test_robotcraft_telemetry_and_kinematics() -> Result<(), Box<dyn std::error::Error>> {
    let store = DatabaseStore::open_in_memory()?;

    // 1. Query telemetry for Unitree quadruped
    let telem_res = dispatch(
        Command::GetTelemetry {
            robot_id: "unitree_go2".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(telem_res["success"], true);
    assert_eq!(telem_res["live"], false);
    assert_eq!(telem_res["source"], "studio-fixture");
    assert_eq!(telem_res["telemetry"]["hardware_id"], "FIXTURE-UNITREE-GO2");
    assert_eq!(telem_res["telemetry"]["fixture"], true);
    assert!(telem_res["telemetry"]["battery_percentage"].is_null());

    // 2. Query 6-DOF Robot Model
    let model_res = dispatch(Command::GetRobotModel, &store).await;
    assert_eq!(model_res["success"], true);
    assert_eq!(model_res["model"]["dof"], 6);

    // 3. Forward Kinematics calculation
    let fk_res = dispatch(
        Command::CalculateFk {
            joint_angles: vec![0.0, 0.35, 1.20, -0.45, 0.0, 0.10],
        },
        &store,
    )
    .await;
    assert_eq!(fk_res["success"], true);
    let xyz = fk_res["end_effector_xyz"].as_array().ok_or("missing xyz")?;
    assert_eq!(xyz.len(), 3);

    // 4. Reachability boundary test
    let reach_ok = dispatch(
        Command::ValidatePose {
            x: 0.3,
            y: 0.2,
            z: 0.4,
        },
        &store,
    )
    .await;
    assert_eq!(reach_ok["reachable"], true);
    let ik_joints = reach_ok["ik_solution"]["joint_angles"]
        .as_array()
        .ok_or("missing ik_solution.joint_angles")?;
    assert_eq!(ik_joints.len(), 4);
    assert!(reach_ok["ik_solution"]["residual_error_m"].is_number());

    let reach_exceed = dispatch(
        Command::ValidatePose {
            x: 2.5,
            y: 3.0,
            z: 1.0,
        },
        &store,
    )
    .await;
    assert_eq!(reach_exceed["reachable"], false);

    // 5. Emergency Stop
    let estop = dispatch(
        Command::EmergencyStop {
            reason: "Safety perimeter breached".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(estop["emergency_stop"], "requested");
    assert!(estop.get("motors_disabled").is_none());
    // success must mirror an actual acknowledgement, whatever peers run on this machine.
    let acked = estop["acknowledged_by"]
        .as_array()
        .ok_or("acknowledged_by")?;
    assert_eq!(estop["success"], !acked.is_empty());

    // 6. Test Saschibot, Nori A3, and Noetix Bumi CAD plans and models
    let saschi_cad = dispatch(
        Command::GetRobotCadPlan {
            robot_id: "saschibot".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(saschi_cad["success"], true);
    assert_eq!(saschi_cad["cad_type"], "URDF_DXF_SVG_STL");

    let nori_cad = dispatch(
        Command::GetRobotCadPlan {
            robot_id: "nori_a3".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(nori_cad["success"], true);
    assert_eq!(nori_cad["cad_type"], "URDF_STEP_STL_GLB");

    let bumi_cad = dispatch(
        Command::GetRobotCadPlan {
            robot_id: "noetix_bumi".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(bumi_cad["success"], true);
    assert_eq!(bumi_cad["cad_type"], "VENDOR_SPEC_KINEMATIC_TOPOLOGY");

    // 7. Test AI Behavior Workflows
    let wf_wave = dispatch(
        Command::RunAiBehaviorWorkflow {
            robot_id: "saschibot".to_string(),
            workflow_type: "wave_and_greet".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(wf_wave["success"], true);
    assert_eq!(wf_wave["mode"], "canned");
    assert_eq!(wf_wave["executed"], false);
    assert!(wf_wave["trajectory"]["summary"]
        .as_str()
        .unwrap_or("")
        .contains("Not executed"));

    let wf_explore = dispatch(
        Command::RunAiBehaviorWorkflow {
            robot_id: "nori_a3".to_string(),
            workflow_type: "explore_and_map".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(wf_explore["success"], true);

    let wf_stand = dispatch(
        Command::RunAiBehaviorWorkflow {
            robot_id: "noetix_bumi".to_string(),
            workflow_type: "stand_and_balance".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(wf_stand["success"], true);

    // 8. Test KEYi Loona (KY004) Petbot in the RobotCraft stable
    let robots_res = dispatch(Command::ListRobots, &store).await;
    let robots_arr = robots_res["available_robots"]
        .as_array()
        .ok_or("missing robots")?;
    assert!(robots_arr.iter().any(|r| r["id"] == "loona_petbot"));

    let loona_model = dispatch(
        Command::GetRobotModelById {
            robot_id: "loona_petbot".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(loona_model["success"], true);
    assert_eq!(loona_model["model"]["name"], "KEYi-Loona-KY004");
    assert_eq!(loona_model["model"]["dof"], 6);

    let loona_cad = dispatch(
        Command::GetRobotCadPlan {
            robot_id: "loona_petbot".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(loona_cad["success"], true);
    assert_eq!(loona_cad["cad_type"], "TEARDOWN_PCB_PINOUT_6DOF_TOPOLOGY");

    let loona_wf = dispatch(
        Command::RunAiBehaviorWorkflow {
            robot_id: "loona_petbot".to_string(),
            workflow_type: "wave_and_greet".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(loona_wf["success"], true);
    assert_eq!(
        loona_wf["trajectory"]["greeting_frame_hex"],
        "ff 00 00 00 00 00 00 00 01 7f"
    );

    Ok(())
}

#[tokio::test]
async fn yahboom_and_vla_gates_do_not_call_peers() -> Result<(), Box<dyn std::error::Error>> {
    let store = DatabaseStore::open_in_memory()?;

    let held = dispatch(
        Command::TeleopTwist {
            linear_x: 0.2,
            linear_y: 0.0,
            angular_z: 0.0,
            robot_id: "yahboom_rover".to_string(),
            confirm: false,
        },
        &store,
    )
    .await;
    assert_eq!(held["dispatched"], false);
    assert_eq!(held["confirm_required"], true);
    assert_eq!(held["source"], "yahboom-mcp");

    let blocked = dispatch(
        Command::YahboomCall {
            operation: "forward".to_string(),
            param1: None,
            confirm: false,
        },
        &store,
    )
    .await;
    assert_eq!(blocked["confirm_required"], true);
    assert_eq!(blocked["dispatched"], false);

    let sim = dispatch(
        Command::TeleopTwist {
            linear_x: 0.2,
            linear_y: 0.0,
            angular_z: 0.0,
            robot_id: "saschibot".to_string(),
            confirm: true,
        },
        &store,
    )
    .await;
    // A robot without a motion peer gets an honest not_implemented, not a fake simulation.
    assert!(sim.get("simulated").is_none());
    assert_eq!(sim["success"], false);
    assert_eq!(sim["dispatched"], false);
    assert!(sim["error"]
        .as_str()
        .unwrap_or("")
        .starts_with("not_implemented"));

    let rejected = dispatch(
        Command::VlaCall {
            tool: "vla_training".to_string(),
            operation: "launch_co_train".to_string(),
            task_hint: None,
            target: None,
            model_key: None,
            confirm: true,
        },
        &store,
    )
    .await;
    assert_eq!(rejected["success"], false);
    assert_eq!(rejected["dispatched"], false);

    let download = dispatch(
        Command::VlaCall {
            tool: "vla_weights".to_string(),
            operation: "download".to_string(),
            task_hint: None,
            target: None,
            model_key: Some("smolvla".to_string()),
            confirm: false,
        },
        &store,
    )
    .await;
    assert_eq!(download["confirm_required"], true);

    let model = dispatch(
        Command::GetRobotModelById {
            robot_id: "yahboom_rover".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(model["model"]["dof"], 4);
    assert_eq!(model["model"]["name"], "Yahboom-ROSMASTER-X3");

    let held_isaac = dispatch(
        Command::IsaacStart {
            scene_name: "do_not_start".to_string(),
            confirm: false,
        },
        &store,
    )
    .await;
    assert_eq!(held_isaac["confirm_required"], true);
    assert_eq!(held_isaac["dispatched"], false);

    let held_loona = dispatch(
        Command::LoonaCall {
            tool: "loona_protocol".to_string(),
            operation: "send_binary_frame".to_string(),
            host: Some("192.168.1.50".to_string()),
            payload_hex: Some("ff 00 00 00 00 00 00 00 01 7f".to_string()),
            confirm: false,
        },
        &store,
    )
    .await;
    assert_eq!(held_loona["confirm_required"], true);
    assert_eq!(held_loona["dispatched"], false);
    assert_eq!(held_loona["source"], "loona-mcp");

    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("planar_arm.urdf");
    let posed = dispatch(
        Command::UrdfPose {
            path: fixture.to_string_lossy().to_string(),
            joints: vec![("shoulder".to_string(), 0.4)],
        },
        &store,
    )
    .await;
    assert_eq!(posed["success"], true);
    assert_eq!(posed["robot"], "fixture_arm");
    assert_eq!(posed["link_count"].as_u64().unwrap_or(0), 3);

    Ok(())
}

#[tokio::test]
async fn test_floorplan_twin_and_lidar_scan_dispatch() -> Result<(), Box<dyn std::error::Error>> {
    let store = DatabaseStore::open_in_memory()?;

    let fp = dispatch(Command::FloorplanTwin, &store).await;
    assert_eq!(fp["success"], true);
    assert_eq!(fp["floorplan"]["width_m"], 12.0);
    assert_eq!(fp["floorplan"]["height_m"], 8.0);

    let scan = dispatch(
        Command::SimulateLidarScan {
            x: 2.5,
            y: 3.7,
            yaw_deg: 0.0,
            rays: 72,
            max_range_m: 10.0,
        },
        &store,
    )
    .await;
    assert_eq!(scan["success"], true);
    assert_eq!(scan["scan"]["ray_count"], 72);
    assert!(scan["scan"]["min_clearance_m"].as_f64().unwrap_or(0.0) > 0.2);

    Ok(())
}

#[tokio::test]
async fn test_patrol_planner_and_doorway_clearances_dispatch(
) -> Result<(), Box<dyn std::error::Error>> {
    let store = DatabaseStore::open_in_memory()?;

    let plan = dispatch(
        Command::PlanPatrolPath {
            robot_id: "saschibot".to_string(),
            start_x: 1.5,
            start_y: 3.7,
            goal_x: 8.0,
            goal_y: 3.2,
        },
        &store,
    )
    .await;
    assert_eq!(plan["success"], true);
    assert_eq!(plan["plan"]["reachable"], true);
    assert!(plan["plan"]["total_distance_m"].as_f64().unwrap_or(0.0) > 5.0);

    let doors = dispatch(
        Command::CheckDoorwayClearance {
            robot_id: "yahboom_rover".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(doors["success"], true);
    let arr = doors["doorways"].as_array().ok_or("missing doorways")?;
    assert_eq!(arr.len(), 3);
    assert!(arr.iter().all(|d| d["status"] == "passable"));

    Ok(())
}
