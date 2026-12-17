//! Direct USB YDLIDAR support for RobotCraft (no Python sidecar, no peer server).
//!
//! The YDLIDAR SDK protocol is implemented in `protocol` and verified against a
//! capture taken from a real Tmini Plus (tests/fixtures/tminiplus_capture.json):
//! 2-byte commands, 7-byte A5 5A answer headers, AA 55 scan packets with XOR
//! checksum and 2/3/4-byte node width auto-detection. `device` owns the serial
//! connection (CP210x/CH340 discovery, status, scan, live frames, clip
//! recording); `zones` evaluates alert wedges and detects changes.
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(clippy::unimplemented)]
#![deny(clippy::todo)]

pub mod device;
pub mod protocol;
pub mod zones;

pub use device::{candidate_ports, ClipSummary, DeviceInfo, Frame, Health, Lidar, ScanSummary};
pub use protocol::{model_name, ScanPoint};
pub use zones::{
    angle_in_zone, evaluate_zone, evaluate_zones, validate_zone, zones_changed, Zone, ZoneChange,
    ZoneState,
};

use std::time::{Duration, Instant};

/// Result of `watch`: a zone changed relative to the baseline rotation, or not.
#[derive(Debug, Clone)]
pub enum WatchOutcome {
    Changed {
        event: ZoneChange,
        zones: Vec<ZoneState>,
        baseline: Vec<ZoneState>,
        frames_seen: usize,
    },
    NoChange {
        zones: Vec<ZoneState>,
        baseline: Vec<ZoneState>,
        frames_seen: usize,
    },
}

/// Continuously scan and return when a zone changes relative to the first
/// rotation (clear/present flip or nearest-distance delta beyond tolerance),
/// confirmed on 2 consecutive rotations. Never blocks past `timeout`.
pub fn watch(
    lidar: &mut Lidar,
    zones: &[Zone],
    timeout: Duration,
    tolerance_mm: f32,
) -> Result<WatchOutcome, String> {
    lidar.start_stream()?;
    let deadline = Instant::now() + timeout;
    let mut baseline: Option<Vec<ZoneState>> = None;
    let mut last_zones: Vec<ZoneState> = Vec::new();
    let mut frames_seen = 0usize;
    let mut pending_sig = String::new();
    let mut pending_count = 0usize;

    loop {
        if Instant::now() >= deadline {
            break;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        let frame = match lidar.next_frame(remaining.max(Duration::from_millis(200))) {
            Ok(f) => f,
            Err(_) => {
                if Instant::now() >= deadline {
                    break;
                }
                continue;
            }
        };
        frames_seen += 1;
        let states = evaluate_zones(&frame.points, zones);
        last_zones = states.clone();

        match &baseline {
            None => {
                baseline = Some(states);
            }
            Some(base) => {
                let changes = zones_changed(base, &states, tolerance_mm);
                if changes.is_empty() {
                    pending_sig.clear();
                    pending_count = 0;
                    continue;
                }
                let mut names: Vec<&str> = changes.iter().map(|c| c.name.as_str()).collect();
                names.sort_unstable();
                let sig = names.join("|");
                if sig == pending_sig {
                    pending_count += 1;
                } else {
                    pending_sig = sig;
                    pending_count = 1;
                }
                if pending_count >= 2 {
                    if let Some(event) = changes.into_iter().next() {
                        let base_clone = base.clone();
                        lidar.stop_stream();
                        return Ok(WatchOutcome::Changed {
                            event,
                            zones: states,
                            baseline: base_clone,
                            frames_seen,
                        });
                    }
                }
            }
        }
    }

    lidar.stop_stream();
    Ok(WatchOutcome::NoChange {
        zones: last_zones,
        baseline: baseline.unwrap_or_default(),
        frames_seen,
    })
}
