//! RobotCraft Hardware Abstraction Layer (HAL).
//!
//! RobotCraft is the cockpit in front of the robotics MCP fleet, not a robot driver. This crate
//! talks to sibling fleet servers over HTTP (`peers`) and holds studio fixtures for robots that
//! have no live peer. It has no ROS, serial, zenoh, UDP or websocket transport, by design: live
//! hardware stays in the peer servers.
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(clippy::unimplemented)]
#![deny(clippy::todo)]

pub mod peers;
pub mod registry;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum HardwareKind {
    UnitreeQuadruped,
    YahboomRover,
    LoonaPetbot,
    SaschibotService,
    NoriRoboticsA3,
    NoetixBumiHumanoid,
    AerialDrone,
    /// A robot id RobotCraft does not know.
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TwistVelocity {
    pub linear_x: f32,
    pub linear_y: f32,
    pub angular_z: f32,
}

/// Telemetry card body. A fixture carries `fixture: true`, no battery, no temperatures,
/// zero velocity and `is_armed: false`: it describes the robot's shape, not a state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub hardware_id: String,
    pub kind: HardwareKind,
    pub fixture: bool,
    /// Actuated joints or motors in the robot model.
    pub motor_count: usize,
    pub battery_percentage: Option<f32>,
    pub is_armed: bool,
    pub emergency_stopped: bool,
    pub motor_temperatures_c: Vec<f32>,
    pub current_velocity: TwistVelocity,
    /// `None` for a fixture: it was never measured.
    pub timestamp_ms: Option<u64>,
}

pub struct HardwareAdapter;

impl HardwareAdapter {
    /// Studio fixture for a robot with no live peer. Nothing in it is a measurement.
    pub fn fixture_telemetry(kind: HardwareKind) -> TelemetrySnapshot {
        let (hardware_id, motor_count) = match kind {
            HardwareKind::UnitreeQuadruped => ("FIXTURE-UNITREE-GO2", 12),
            HardwareKind::YahboomRover => ("FIXTURE-YAHBOOM-RASPBOT", 4),
            HardwareKind::LoonaPetbot => ("FIXTURE-KEYI-LOONA-KY004", 6),
            HardwareKind::SaschibotService => ("FIXTURE-SASCHIBOT", 14),
            HardwareKind::NoriRoboticsA3 => ("FIXTURE-NORI-A3", 16),
            HardwareKind::NoetixBumiHumanoid => ("FIXTURE-NOETIX-BUMI", 21),
            HardwareKind::AerialDrone => ("FIXTURE-TELLO-CLASS-AERIAL", 4),
            HardwareKind::Unknown => ("FIXTURE-UNKNOWN-ROBOT", 0),
        };
        TelemetrySnapshot {
            hardware_id: hardware_id.to_string(),
            kind,
            fixture: true,
            motor_count,
            battery_percentage: None,
            is_armed: false,
            emergency_stopped: false,
            motor_temperatures_c: Vec::new(),
            current_velocity: TwistVelocity {
                linear_x: 0.0,
                linear_y: 0.0,
                angular_z: 0.0,
            },
            timestamp_ms: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [HardwareKind; 8] = [
        HardwareKind::UnitreeQuadruped,
        HardwareKind::YahboomRover,
        HardwareKind::LoonaPetbot,
        HardwareKind::SaschibotService,
        HardwareKind::NoriRoboticsA3,
        HardwareKind::NoetixBumiHumanoid,
        HardwareKind::AerialDrone,
        HardwareKind::Unknown,
    ];

    #[test]
    fn fixtures_claim_no_state() {
        for kind in ALL {
            let snap = HardwareAdapter::fixture_telemetry(kind.clone());
            assert!(snap.fixture, "{kind:?}");
            assert!(snap.hardware_id.starts_with("FIXTURE-"), "{kind:?}");
            assert!(snap.battery_percentage.is_none(), "{kind:?}");
            assert!(!snap.is_armed, "{kind:?}");
            assert!(snap.motor_temperatures_c.is_empty(), "{kind:?}");
            assert!(snap.timestamp_ms.is_none(), "{kind:?}");
            assert_eq!(snap.current_velocity.linear_x, 0.0, "{kind:?}");
            assert_eq!(snap.current_velocity.linear_y, 0.0, "{kind:?}");
            assert_eq!(snap.current_velocity.angular_z, 0.0, "{kind:?}");
        }
    }

    #[test]
    fn fixture_motor_counts_match_the_models() {
        assert_eq!(
            HardwareAdapter::fixture_telemetry(HardwareKind::NoetixBumiHumanoid).motor_count,
            21
        );
        assert_eq!(
            HardwareAdapter::fixture_telemetry(HardwareKind::UnitreeQuadruped).motor_count,
            12
        );
    }
}
