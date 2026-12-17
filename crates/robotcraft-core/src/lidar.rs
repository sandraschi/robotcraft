//! Direct USB YDLIDAR support (in-process Rust driver, no peer server needed).
//!
//! RobotCraft talks to a YDLIDAR puck through `robotcraft-lidar`: status, single
//! scan, live rotation frames for the 2D Dojo, and zone watch. `lidar-mcp` is
//! still supported as a fleet peer for its web console, but is no longer
//! required for live LiDAR in the studio.

use robotcraft_lidar as rl;
use serde_json::{json, Value};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

pub use rl::{model_name, ScanPoint, Zone, ZoneState};

#[derive(Debug, Clone)]
pub struct LiveFrame {
    pub rpm: f32,
    pub point_count: usize,
    pub valid_count: usize,
    /// (angle_deg, distance_mm, is_valid) per point.
    pub points: Vec<(f32, f32, bool)>,
}

#[derive(Debug)]
pub enum LidarLiveMsg {
    Status(String),
    Frame(LiveFrame),
    Error(String),
}

fn notify_err(e: String) -> Value {
    json!({
        "success": false,
        "error": e,
        "hint": "Plug a YDLIDAR USB adapter (CP210x or CH340). On Windows install the Silicon Labs CP210x driver (Windows Update or Microsoft Update Catalog) if no COM port appears. Simulated Dojo mode works without hardware."
    })
}

fn io_timeout() -> Duration {
    Duration::from_millis(300)
}

/// Spawn a background worker that opens the first answering YDLIDAR and sends
/// live rotation frames. Dropping the receiver ends the worker.
pub fn spawn_live_worker() -> Receiver<LidarLiveMsg> {
    let (tx, rx) = channel();
    let _ = std::thread::Builder::new()
        .name("robotcraft-lidar".to_string())
        .spawn(move || {
            let mut lidar = match rl::Lidar::open_auto(None, io_timeout()) {
                Ok(l) => l,
                Err(e) => {
                    let _ = tx.send(LidarLiveMsg::Error(e));
                    return;
                }
            };
            let _ = tx.send(LidarLiveMsg::Status(format!(
                "{} ({}) on {} @{} - fw v{}.{} - health {}",
                lidar.info.model_name(),
                lidar.info.model,
                lidar.port(),
                lidar.baud,
                lidar.info.firmware_major(),
                lidar.info.firmware_minor(),
                lidar.health.status_text()
            )));
            loop {
                if let Err(e) = lidar.start_stream() {
                    if tx.send(LidarLiveMsg::Error(e)).is_err() {
                        return;
                    }
                    std::thread::sleep(Duration::from_secs(2));
                    continue;
                }
                loop {
                    match lidar.next_frame(Duration::from_secs(3)) {
                        Ok(f) => {
                            let lf = LiveFrame {
                                rpm: f.rpm,
                                point_count: f.point_count,
                                valid_count: f.valid_count,
                                points: f
                                    .points
                                    .iter()
                                    .map(|p| (p.angle_deg, p.distance_mm, p.is_valid))
                                    .collect(),
                            };
                            if tx.send(LidarLiveMsg::Frame(lf)).is_err() {
                                return;
                            }
                        }
                        Err(e) => {
                            if tx.send(LidarLiveMsg::Error(e)).is_err() {
                                return;
                            }
                            break;
                        }
                    }
                }
            }
        });
    rx
}

/// Probe a YDLIDAR: port, baud, model, firmware, hardware, serial, health.
pub fn status_json(port: Option<String>) -> Value {
    match rl::Lidar::open_auto(port.as_deref(), io_timeout()) {
        Ok(l) => json!({
            "success": true,
            "port": l.port(),
            "baud": l.baud,
            "device": {
                "model": l.info.model,
                "model_name": l.info.model_name(),
                "firmware": format!("v{}.{}", l.info.firmware_major(), l.info.firmware_minor()),
                "hardware": l.info.hardware,
                "serial": l.info.serial_hex(),
            },
            "health": { "status": l.health.status_text(), "error_code": l.health.error_code }
        }),
        Err(e) => notify_err(e),
    }
}

/// Single 360-degree scan. Points carry angle_deg, distance_mm, quality, flags.
pub fn scan_json(port: Option<String>, timeout_s: f32) -> Value {
    let timeout = Duration::from_secs_f32(timeout_s.clamp(0.5, 30.0));
    match rl::Lidar::open_auto(port.as_deref(), io_timeout()) {
        Ok(mut l) => match l.scan_once(timeout) {
            Ok(s) => {
                let points: Vec<Value> = s
                    .points
                    .iter()
                    .map(|p| {
                        json!({
                            "angle_deg": (p.angle_deg * 100.0).round() / 100.0,
                            "distance_mm": (p.distance_mm * 10.0).round() / 10.0,
                            "quality": p.quality,
                            "is_valid": p.is_valid,
                            "is_sync": p.is_sync
                        })
                    })
                    .collect();
                json!({
                    "success": true,
                    "port": l.port(),
                    "model_name": l.info.model_name(),
                    "point_count": s.point_count,
                    "valid_count": s.valid_count,
                    "duration_ms": (s.duration_ms * 10.0).round() / 10.0,
                    "points": points
                })
            }
            Err(e) => notify_err(e),
        },
        Err(e) => notify_err(e),
    }
}

/// Wait until a zone changes relative to the baseline rotation (2-frame debounce).
#[allow(clippy::too_many_arguments)]
pub fn watch_json(
    port: Option<String>,
    name: &str,
    angle_min: f32,
    angle_max: f32,
    dist_min_mm: f32,
    dist_max_mm: f32,
    timeout_s: f32,
    tolerance_mm: f32,
) -> Value {
    let zone = match rl::validate_zone(name, angle_min, angle_max, dist_min_mm, dist_max_mm) {
        Ok(z) => z,
        Err(e) => return json!({ "success": false, "error": e }),
    };
    let timeout = Duration::from_secs_f32(timeout_s.clamp(1.0, 120.0));
    let mut lidar = match rl::Lidar::open_auto(port.as_deref(), io_timeout()) {
        Ok(l) => l,
        Err(e) => return notify_err(e),
    };
    match rl::watch(
        &mut lidar,
        std::slice::from_ref(&zone),
        timeout,
        tolerance_mm,
    ) {
        Ok(rl::WatchOutcome::Changed {
            event,
            zones,
            baseline,
            frames_seen,
        }) => json!({
            "success": true,
            "changed": true,
            "port": lidar.port(),
            "event": event,
            "zones": zones,
            "baseline": baseline,
            "frames_seen": frames_seen,
        }),
        Ok(rl::WatchOutcome::NoChange {
            zones,
            baseline,
            frames_seen,
        }) => json!({
            "success": true,
            "changed": false,
            "port": lidar.port(),
            "zones": zones,
            "baseline": baseline,
            "frames_seen": frames_seen,
        }),
        Err(e) => notify_err(e),
    }
}
