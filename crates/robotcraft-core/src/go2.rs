//! Go2-class robot dog for the MuJoCo run: the model, a fixed trot, and how far it got.
//!
//! The trot is open loop. It does not balance, steer or see; it is a test that the simulated dog
//! can be driven at all. Real gaits come from a trained policy, which RobotCraft does not have.

use serde_json::{json, Value};

/// `simulation/unitree_go2/go2_class.xml`, compiled in. Licence in `NOTICE.md` beside it.
pub const MJCF: &str = include_str!("../../../simulation/unitree_go2/go2_class.xml");
pub const MODEL_NAME: &str = "robotcraft_go2";

/// Each leg and where in the stride it starts. Diagonal legs share a phase: a trot.
const LEGS: [(&str, f64); 4] = [("FL", 0.0), ("FR", 0.5), ("RL", 0.5), ("RR", 0.0)];
/// Tuned in MuJoCo 3.9 on 2026-12-15: 1.16 m in 6 s, level, with commands 50 ms late.
const STRIDES_PER_S: f64 = 2.0;
const THIGH_SWING_RAD: f64 = 0.25;
const KNEE_LIFT_RAD: f64 = 0.5;
const RAMP_S: f64 = 1.0;

/// Servo targets at a simulation time, as offsets in radians from standing.
pub fn trot_offsets(sim_time_s: f64) -> Value {
    let t = sim_time_s.max(0.0);
    let ramp = (t / RAMP_S).min(1.0);
    let mut targets = serde_json::Map::new();
    for (leg, start) in LEGS {
        let phase = std::f64::consts::TAU * (STRIDES_PER_S * t + start);
        // The foot is off the ground while the thigh swings forward.
        let lift = (-phase.cos()).max(0.0);
        let thigh = THIGH_SWING_RAD * phase.sin() + 0.5 * KNEE_LIFT_RAD * lift;
        targets.insert(format!("{leg}_hip"), json!(0.0));
        targets.insert(format!("{leg}_thigh"), json!(ramp * thigh));
        targets.insert(format!("{leg}_calf"), json!(-(ramp * KNEE_LIFT_RAD * lift)));
    }
    Value::Object(targets)
}

fn free_base(state: &Value) -> Option<[f64; 7]> {
    let qpos = state["qpos"].as_array()?;
    let mut base = [0.0; 7];
    for (slot, value) in base.iter_mut().zip(qpos.get(..7)?) {
        *slot = value.as_f64()?;
    }
    Some(base)
}

/// What the dog did between two mujoco-mcp state bodies. Null when a pose is missing.
pub fn walk_summary(start: &Value, end: &Value) -> Value {
    let (Some(a), Some(b)) = (free_base(start), free_base(end)) else {
        return Value::Null;
    };
    let distance = (b[0] - a[0]).hypot(b[1] - a[1]);
    let elapsed = end["time"].as_f64().unwrap_or(0.0) - start["time"].as_f64().unwrap_or(0.0);
    // How much of the body's up axis still points up: 1 is level, 0 is on its side.
    let up = 1.0 - 2.0 * (b[4] * b[4] + b[5] * b[5]);
    json!({
        "distance_m": distance,
        "sim_seconds": elapsed,
        "speed_mps": if elapsed > 0.0 { distance / elapsed } else { 0.0 },
        "body_height_m": b[2],
        "upright": up > 0.8
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(t: f64, name: &str) -> f64 {
        trot_offsets(t)[name].as_f64().unwrap_or(f64::NAN)
    }

    #[test]
    fn the_model_is_one_self_contained_file() {
        assert!(MJCF.contains("<mujoco model=\"go2_class\">"));
        assert_eq!(MJCF.matches("<general name=").count(), 12);
        // mujoco-mcp copies only this file, so a mesh or include would fail to load.
        assert!(!MJCF.contains("<mesh"));
        assert!(!MJCF.contains("<include"));
    }

    #[test]
    fn the_trot_drives_every_actuator_of_the_model_and_nothing_else() {
        let targets = trot_offsets(2.0);
        let names = targets.as_object().cloned().unwrap_or_default();
        assert_eq!(names.len(), 12);
        for name in names.keys() {
            assert!(
                MJCF.contains(&format!("<general name=\"{name}\"")),
                "{name}"
            );
        }
    }

    #[test]
    fn the_dog_starts_from_standing_still() {
        for leg in ["FL", "FR", "RL", "RR"] {
            assert_eq!(at(0.0, &format!("{leg}_thigh")), 0.0, "{leg}");
            assert_eq!(at(0.0, &format!("{leg}_calf")), 0.0, "{leg}");
        }
    }

    #[test]
    fn diagonal_legs_move_together_and_the_pairs_alternate() {
        let t = 2.1;
        assert!((at(t, "FL_thigh") - at(t, "RR_thigh")).abs() < 1e-9);
        assert!((at(t, "FR_thigh") - at(t, "RL_thigh")).abs() < 1e-9);
        assert!((at(t, "FL_thigh") - at(t, "FR_thigh")).abs() > 0.1);
    }

    #[test]
    fn offsets_stay_small_and_knees_only_bend_further() {
        for i in 0..400 {
            let t = f64::from(i) * 0.025;
            for leg in ["FL", "FR", "RL", "RR"] {
                let calf = at(t, &format!("{leg}_calf"));
                assert!((-0.6..=0.0).contains(&calf), "{leg} calf {calf} at {t}");
                assert!(at(t, &format!("{leg}_thigh")).abs() <= 0.55, "{leg} at {t}");
            }
        }
    }

    #[test]
    fn the_summary_measures_ground_covered_and_notices_a_fall() {
        let start = json!({ "time": 0.5, "qpos": [0.0, 0.0, 0.27, 1.0, 0.0, 0.0, 0.0] });
        let end = json!({ "time": 4.5, "qpos": [0.3, 0.4, 0.25, 1.0, 0.0, 0.0, 0.0] });
        let walk = walk_summary(&start, &end);
        assert!((walk["distance_m"].as_f64().unwrap_or(0.0) - 0.5).abs() < 1e-9);
        assert!((walk["speed_mps"].as_f64().unwrap_or(0.0) - 0.125).abs() < 1e-9);
        assert_eq!(walk["upright"], true);

        // Rolled 90 degrees onto its side.
        let half = std::f64::consts::FRAC_1_SQRT_2;
        let side = json!({ "time": 4.5, "qpos": [0.3, 0.4, 0.1, half, half, 0.0, 0.0] });
        assert_eq!(walk_summary(&start, &side)["upright"], false);
        assert!(walk_summary(&start, &json!({ "qpos": [] })).is_null());
    }
}
