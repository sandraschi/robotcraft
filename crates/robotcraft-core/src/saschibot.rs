//! Saschibot: the URDF bundled into the binary and its design data.
//!
//! Ported from the archived rust-saschirob-mcp (`*_status_demo` oracles, commit a1a4d4c).
//! These are design figures, not telemetry: there is no Saschibot hardware yet, so every
//! answer says `source: design-spec`. The dock oracle's made-up battery and charge numbers
//! were left out.

use serde_json::{json, Value};

/// `assets/saschibot/models/saschirob.urdf`, compiled in so no file path is needed.
pub const URDF: &str = include_str!("../../../assets/saschibot/models/saschirob.urdf");
/// Value of `UrdfPose.path` that selects the bundled Saschibot URDF.
pub const BUILTIN_URDF_PATH: &str = "builtin:saschibot";
pub const URDF_REPO_PATH: &str = "assets/saschibot/models/saschirob.urdf";

pub const SUBSYSTEMS: &[&str] = &[
    "arm",
    "lift",
    "base",
    "head",
    "dock",
    "gripper",
    "bom",
    "makerspace",
];

/// Design data for one subsystem, or all of them for `all` or an empty name.
pub fn spec(subsystem: &str) -> Value {
    let name = subsystem.trim().to_ascii_lowercase();
    if name.is_empty() || name == "all" {
        let mut all = serde_json::Map::new();
        for s in SUBSYSTEMS {
            all.insert((*s).to_string(), one(s).unwrap_or(Value::Null));
        }
        return wrap(json!(all), "all");
    }
    match one(&name) {
        Some(body) => wrap(body, &name),
        None => json!({
            "success": false,
            "error": format!("unknown subsystem '{name}'"),
            "subsystems": SUBSYSTEMS
        }),
    }
}

fn wrap(body: Value, name: &str) -> Value {
    json!({
        "success": true,
        "robot": "saschibot",
        "subsystem": name,
        "source": "design-spec",
        "live": false,
        "note": "Design figures from the Saschibot plans. No hardware exists yet; nothing here was measured.",
        "spec": body
    })
}

fn one(name: &str) -> Option<Value> {
    Some(match name {
        "arm" => json!({
            "arms": "2x 6-DOF (SO-101 base)",
            "reach_m": 0.55,
            "payload_kg_per_arm": 1.5,
            "shoulder_target": "STS3095 9.3 N-m (Match) / QDD 17-27 N-m (Exceed)",
            "wrist_gripper_servo": "STS3215 2.9 N-m",
            "torque_note": "1.5 kg at 0.55 m is about 8.1 N-m static"
        }),
        "lift" => json!({
            "stages": 3,
            "travel_commanded_mm": 700,
            "travel_physical_mm": 720,
            "mimic_ratio_middle_stage": 0.5,
            "working_range_cm": "69-145",
            "mechanism": "standing-desk column category (what the Nori A3 ships)",
            "urdf_joints": ["lift_stage2", "lift_stage3"]
        }),
        "base" => json!({
            "drive": "front differential (2x 200mm wheels) + 2x 80mm rear casters + front anti-tip horns",
            "footprint_cm": "68x54",
            "wheel_stance_mm": 665,
            "support_polygon_mm": "540x440",
            "drive_axle_offset_mm": 170,
            "ballast_kg": 24.0,
            "anti_tip": "low-profile front horns (15mm ground clearance)",
            "motors": "2x 12V planetary geared DC w/ encoders",
            "holonomic_option": "Lekiwi 3x omni (Exceed, not v1)",
            "charging_dock": "planned from day one"
        }),
        "head" => json!({
            "shell_mm": "130x210x150 (landscape white shell + dark visor bezel + ear pods)",
            "cameras": "4x USB (2x OV9281 global-shutter wrist, 1x brow RGB-D, 1x visor)",
            "lidar": "RPLidar A1/C1 class, 12m, 8-12Hz (top turret)",
            "audio": "dual-mic (full-duplex check pending) + speaker",
            "screen": "3.5-5in status TFT + cyan LED eye/status bar",
            "compute": "Pi 5 8GB (I/O + 50Hz SYNC_WRITE loop), policy off-board (RTX 4090)"
        }),
        "dock" => json!({
            "station": "floor pad 0.6x0.6m + pylon + AprilTag 36h11 + IR 38kHz beacon",
            "homing": "planned: IR homing far-field, tag visual-servo near-field",
            "fabrication": "assets/saschibot/fabrication/dxf_svg/04_dock_pad_and_tag_plate_600x600mm.svg"
        }),
        "gripper" => json!({
            "stock": "geared 2-finger claw (servo + mimic idler)",
            "lab_path": "Robonine 84mm parallel jaw, STS3215, 120N / 0.5mm",
            "fingertips": "bolted, swappable",
            "upgrade": "underactuated 3-finger (Model O / RAMEL-ESPOL) when 2-point grip fails"
        }),
        "bom" => json!({
            "bom_doc": "assets/saschibot/models/BOM_SOURCING.md",
            "companion_repo": "prc-shopping-mcp",
            "wave_1_bench_eur": "EUR 28-40: 1x Feetech STS3215 (12V), FE-URT-1 USB/TTL adapter, MF106ZZ bearings",
            "wave_2": "STS3215 x12, STS3095 x4 or Damiao DM-J4340, RPLiDAR A1/C1, 2x OV9281; 3-stage 700mm column, 2x 200mm encoder gearmotors",
            "wave_3_local": "25.6V 20Ah LiFePO4 (DT) + steel ballast (24kg total), 40A ANL fuse, mushroom e-stop, 80mm casters, Pi 5 8GB"
        }),
        "makerspace" => json!({
            "city": "Vienna, Austria",
            "plan_doc": "assets/saschibot/models/MAKERSPACE_PLAN.md",
            "primary_free_site": "TMW techLAB (Mariahilfer Str. 212, 1140 Wien)",
            "heavy_chassis_site": "Happylab Wien (Schoenngasse 15-17, 1020 Wien)",
            "evening_electronics_site": "Metalab (Rathausstrasse 6, 1010 Wien)",
            "wood_backup_site": "Maker Austria (Schoenbrunner Str. 125, 1050 Wien)"
        }),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_subsystem_answers_as_design_data() {
        for s in SUBSYSTEMS {
            let v = spec(s);
            assert_eq!(v["success"], true, "{s}");
            assert_eq!(v["source"], "design-spec", "{s}");
            assert_eq!(v["live"], false, "{s}");
        }
        assert_eq!(spec("lift")["spec"]["travel_commanded_mm"], 700);
        assert_eq!(
            spec("")["spec"].as_object().map(|o| o.len()),
            Some(SUBSYSTEMS.len())
        );
        assert_eq!(spec("warp_drive")["success"], false);
    }

    #[test]
    fn dock_carries_no_invented_state() {
        let dock = spec("dock");
        assert!(dock["spec"].get("battery_pct").is_none());
        assert!(dock["spec"].get("docked").is_none());
    }

    #[test]
    fn bundled_urdf_has_the_telescoping_mast_and_both_arms() {
        let parsed = crate::urdf::parse_urdf(URDF);
        assert!(parsed.is_ok(), "{:?}", parsed.err());
        let Ok(model) = parsed else {
            return;
        };
        assert_eq!(model.name, "saschirob");
        for joint in [
            "lift_stage2",
            "lift_stage3",
            "left_shoulder_lift",
            "right_elbow",
        ] {
            assert!(
                model.joints.iter().any(|j| j.name == joint),
                "missing {joint}"
            );
        }
        let lift = model.joints.iter().find(|j| j.name == "lift_stage3");
        assert_eq!(lift.map(|j| j.joint_type.as_str()), Some("prismatic"));
    }
}
