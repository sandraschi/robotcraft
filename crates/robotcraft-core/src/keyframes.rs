//! Linear sampling of canned keyframes for the studio preview.
//!
//! A keyframe is a JSON object with `t_sec` and numeric channels: URDF joint names (radians
//! or metres) and the base channels `base_x`, `base_y`, `base_yaw`. Non-numeric fields
//! (frame hex strings, notes) are ignored. Sampling never invents a channel that no
//! keyframe carries.

use serde_json::Value;

pub const BASE_CHANNELS: &[&str] = &["base_x", "base_y", "base_yaw"];

fn time_of(frame: &Value) -> f32 {
    frame.get("t_sec").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32
}

/// Last keyframe time, 0 for an empty list.
pub fn duration(keyframes: &[Value]) -> f32 {
    keyframes.iter().map(time_of).fold(0.0, f32::max)
}

/// Channel values at time `t` (clamped to the keyframe range), sorted by name.
pub fn sample(keyframes: &[Value], t: f32) -> Vec<(String, f32)> {
    let mut frames: Vec<&Value> = keyframes.iter().filter(|f| f.is_object()).collect();
    frames.sort_by(|a, b| time_of(a).total_cmp(&time_of(b)));
    let (Some(first), Some(last)) = (frames.first(), frames.last()) else {
        return Vec::new();
    };
    let t = t.clamp(time_of(first), time_of(last));
    let next_idx = frames
        .iter()
        .position(|f| time_of(f) >= t)
        .unwrap_or(frames.len() - 1);
    let prev_idx = next_idx.saturating_sub(1);
    let (a, b) = (frames[prev_idx], frames[next_idx]);
    let (ta, tb) = (time_of(a), time_of(b));
    let alpha = if tb > ta { (t - ta) / (tb - ta) } else { 1.0 };

    let mut names: Vec<String> = frames
        .iter()
        .filter_map(|f| f.as_object())
        .flat_map(|o| o.iter())
        .filter(|(k, v)| k.as_str() != "t_sec" && v.is_number())
        .map(|(k, _)| k.clone())
        .collect();
    names.sort();
    names.dedup();

    names
        .into_iter()
        .filter_map(|name| {
            let value_at = |f: &Value| f.get(&name).and_then(|v| v.as_f64()).map(|v| v as f32);
            // Hold the nearest known value when one side lacks the channel.
            let va =
                value_at(a).or_else(|| frames[..=prev_idx].iter().rev().find_map(|f| value_at(f)));
            let vb = value_at(b).or(va);
            let va = va.or(vb)?;
            let vb = vb.unwrap_or(va);
            Some((name, va + (vb - va) * alpha))
        })
        .collect()
}

/// Split a sample into URDF joint values and the base pose `(x, y, yaw)`.
pub fn split_base(sample: &[(String, f32)]) -> (Vec<(String, f32)>, [f32; 3]) {
    let mut base = [0.0_f32; 3];
    let mut joints = Vec::new();
    for (name, value) in sample {
        match name.as_str() {
            "base_x" => base[0] = *value,
            "base_y" => base[1] = *value,
            "base_yaw" => base[2] = *value,
            _ => joints.push((name.clone(), *value)),
        }
    }
    (joints, base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn frames() -> Vec<Value> {
        vec![
            json!({ "t_sec": 0.0, "lift_stage3": 0.0, "base_yaw": 0.0, "note": "start" }),
            json!({ "t_sec": 2.0, "lift_stage3": 0.7, "base_yaw": 1.0 }),
            json!({ "t_sec": 4.0, "lift_stage3": 0.0 }),
        ]
    }

    fn get(s: &[(String, f32)], name: &str) -> Option<f32> {
        s.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }

    #[test]
    fn interpolates_between_frames_and_clamps() {
        let f = frames();
        assert_eq!(duration(&f), 4.0);
        let mid = sample(&f, 1.0);
        assert!((get(&mid, "lift_stage3").unwrap_or(-1.0) - 0.35).abs() < 1e-5);
        assert!((get(&mid, "base_yaw").unwrap_or(-1.0) - 0.5).abs() < 1e-5);
        let after = sample(&f, 99.0);
        assert!(get(&after, "lift_stage3").unwrap_or(-1.0).abs() < 1e-5);
        let before = sample(&f, -5.0);
        assert!(get(&before, "lift_stage3").unwrap_or(-1.0).abs() < 1e-5);
    }

    #[test]
    fn missing_channel_holds_and_text_is_ignored() {
        let f = frames();
        let late = sample(&f, 3.0);
        assert!((get(&late, "base_yaw").unwrap_or(-1.0) - 1.0).abs() < 1e-5);
        assert!(get(&late, "note").is_none());
        assert!(sample(&[], 1.0).is_empty());
    }

    #[test]
    fn split_separates_base_from_joints() {
        let (joints, base) = split_base(&sample(&frames(), 2.0));
        assert_eq!(base[2], 1.0);
        assert_eq!(joints.len(), 1);
        assert_eq!(joints[0].0, "lift_stage3");
    }
}
