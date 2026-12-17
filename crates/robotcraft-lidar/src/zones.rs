//! Alert zones (angular wedge + radial band), evaluation and change detection.

use crate::protocol::ScanPoint;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    pub name: String,
    pub angle_min: f32,
    pub angle_max: f32,
    #[serde(default)]
    pub dist_min_mm: f32,
    #[serde(default)]
    pub dist_max_mm: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ZoneState {
    pub name: String,
    pub state: String,
    pub distance_mm: Option<f32>,
    pub angle_deg: Option<f32>,
    pub points: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ZoneChange {
    pub name: String,
    pub reason: String,
    pub before_state: String,
    pub after_state: String,
    pub before_mm: Option<f32>,
    pub after_mm: Option<f32>,
    pub delta_mm: Option<f32>,
}

fn norm_angle(v: f32) -> f32 {
    let n = v.rem_euclid(360.0);
    (n * 100.0).round() / 100.0
}

/// Normalize + validate a zone definition. Angles wrap; 0..360 is the full circle.
pub fn validate_zone(
    name: &str,
    angle_min: f32,
    angle_max: f32,
    dist_min_mm: f32,
    dist_max_mm: f32,
) -> Result<Zone, String> {
    let name = name.trim();
    if name.is_empty() || name.len() > 40 {
        return Err("Zone name must be 1-40 characters".to_string());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '.' | '-'))
    {
        return Err(
            "Zone name may only use letters, digits, space, underscore, dot, hyphen".to_string(),
        );
    }
    if !angle_min.is_finite() || !angle_max.is_finite() {
        return Err("Zone angles must be finite numbers".to_string());
    }
    if !(-720.0..=720.0).contains(&angle_min) || !(-720.0..=720.0).contains(&angle_max) {
        return Err("Angles must be between -360 and 720 degrees".to_string());
    }
    if (angle_min - angle_max).abs() < 1e-6 {
        return Err(
            "angle_min and angle_max must differ (use 0 and 360 for the full circle)".to_string(),
        );
    }
    if dist_min_mm < 0.0 || dist_max_mm < 0.0 {
        return Err("Distances must be >= 0 (0 max means unbounded)".to_string());
    }
    if dist_max_mm > 0.0 && dist_min_mm >= dist_max_mm {
        return Err("dist_min_mm must be smaller than dist_max_mm".to_string());
    }
    let diff = angle_max - angle_min;
    let span = diff.rem_euclid(360.0);
    let (lo, hi) = if diff.abs() >= 360.0 - 1e-6 && (span < 1e-6 || diff.abs() > 360.0 - 1e-6) {
        (0.0, 360.0)
    } else {
        (norm_angle(angle_min), norm_angle(angle_max))
    };
    Ok(Zone {
        name: name.to_string(),
        angle_min: lo,
        angle_max: hi,
        dist_min_mm: dist_min_mm.round(),
        dist_max_mm: dist_max_mm.round(),
    })
}

/// True when `angle` falls inside the wedge. `lo=0, hi=360` is the full circle.
pub fn angle_in_zone(angle: f32, lo: f32, hi: f32) -> bool {
    if hi >= 360.0 && lo.rem_euclid(360.0) == 0.0 {
        return true;
    }
    let a = angle.rem_euclid(360.0);
    let l = lo.rem_euclid(360.0);
    let h = hi.rem_euclid(360.0);
    if l <= h {
        l <= a && a <= h
    } else {
        a >= l || a <= h
    }
}

/// Nearest valid return inside the wedge and radial band; no return = "clear".
pub fn evaluate_zone(points: &[ScanPoint], zone: &Zone) -> ZoneState {
    let mut nearest: Option<(f32, f32)> = None;
    let mut count = 0usize;
    for p in points {
        if !p.is_valid || p.distance_mm <= 0.0 {
            continue;
        }
        if !angle_in_zone(p.angle_deg, zone.angle_min, zone.angle_max) {
            continue;
        }
        if p.distance_mm < zone.dist_min_mm {
            continue;
        }
        if zone.dist_max_mm > 0.0 && p.distance_mm > zone.dist_max_mm {
            continue;
        }
        count += 1;
        if nearest.is_none_or(|(d, _)| p.distance_mm < d) {
            nearest = Some((p.distance_mm, p.angle_deg.rem_euclid(360.0)));
        }
    }
    match nearest {
        Some((d, a)) => ZoneState {
            name: zone.name.clone(),
            state: "present".to_string(),
            distance_mm: Some((d * 10.0).round() / 10.0),
            angle_deg: Some((a * 100.0).round() / 100.0),
            points: count,
        },
        None => ZoneState {
            name: zone.name.clone(),
            state: "clear".to_string(),
            distance_mm: None,
            angle_deg: None,
            points: 0,
        },
    }
}

pub fn evaluate_zones(points: &[ScanPoint], zones: &[Zone]) -> Vec<ZoneState> {
    zones.iter().map(|z| evaluate_zone(points, z)).collect()
}

/// Changes between two evaluations: state flip or distance delta beyond tolerance.
pub fn zones_changed(
    before: &[ZoneState],
    after: &[ZoneState],
    tolerance_mm: f32,
) -> Vec<ZoneChange> {
    let mut out = Vec::new();
    for zone in after {
        let Some(prev) = before.iter().find(|b| b.name == zone.name) else {
            continue;
        };
        let mut reason: Option<String> = None;
        if prev.state != zone.state {
            reason = Some(format!("{} -> {}", prev.state, zone.state));
        } else if zone.state == "present" {
            if let (Some(a), Some(b)) = (zone.distance_mm, prev.distance_mm) {
                let delta = a - b;
                if delta.abs() > tolerance_mm {
                    reason = Some(format!("distance delta {delta:+.0} mm"));
                }
            }
        }
        if let Some(reason) = reason {
            let delta_mm = match (zone.distance_mm, prev.distance_mm) {
                (Some(a), Some(b)) => Some(((a - b) * 10.0).round() / 10.0),
                _ => None,
            };
            out.push(ZoneChange {
                name: zone.name.clone(),
                reason,
                before_state: prev.state.clone(),
                after_state: zone.state.clone(),
                before_mm: prev.distance_mm,
                after_mm: zone.distance_mm,
                delta_mm,
            });
        }
    }
    out
}
