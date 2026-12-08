//! URDF loader and posed link frames.
//!
//! Parsing is `urdf-rs`, kinematics is `k` (through [`crate::model3d`]). This module keeps
//! the small API the dispatcher and the studio use: parse, pose every link, list the
//! movable joints. Each posed link carries its centre, its box size and its orientation.
//! Mesh files load only through [`load_urdf_file`], which knows the URDF's folder.

use crate::model3d::{self, JointInfo, RobotModel};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub type UrdfJoint = JointInfo;

#[derive(Debug, Clone)]
pub struct ParsedUrdf {
    pub name: String,
    pub joints: Vec<UrdfJoint>,
    pub model: Arc<RobotModel>,
}

impl ParsedUrdf {
    fn from_model(model: RobotModel) -> Self {
        Self {
            name: model.name.clone(),
            joints: model.joints.clone(),
            model: Arc::new(model),
        }
    }

    pub fn links(&self) -> &[String] {
        &self.model.links
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct LinkPose {
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub sx: f32,
    pub sy: f32,
    pub sz: f32,
    /// Orientation as a quaternion (x, y, z, w); `sx/sy/sz` are along its axes.
    pub qx: f32,
    pub qy: f32,
    pub qz: f32,
    pub qw: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct MovableJoint {
    pub name: String,
    pub joint_type: String,
    pub lower: f32,
    pub upper: f32,
    pub value: f32,
}

/// The URDF to load when no path is given: `ROBOTCRAFT_NORI_URDF`, then the `nori_urdf`
/// user setting. `None` when neither is set; there is no built-in machine path.
pub fn default_nori_urdf() -> Option<PathBuf> {
    let env = std::env::var(crate::settings::NORI_URDF_ENV).ok();
    crate::settings::resolve_nori_urdf(env.as_deref(), &crate::settings::load())
}

/// Read a URDF and the meshes it names (relative to its folder or via `package://`).
pub fn load_urdf_file(path: &Path) -> Result<ParsedUrdf, String> {
    RobotModel::from_urdf_file(path, model3d::DEFAULT_MAX_TRIANGLES).map(ParsedUrdf::from_model)
}

/// Parse URDF text. Without a folder there is nowhere to find mesh files, so mesh visuals
/// are skipped (primitives still load).
pub fn parse_urdf(xml: &str) -> Result<ParsedUrdf, String> {
    RobotModel::from_urdf_str(xml, None, model3d::DEFAULT_MAX_TRIANGLES).map(ParsedUrdf::from_model)
}

pub fn pose_links(model: &ParsedUrdf, angles: &[(String, f32)]) -> Vec<LinkPose> {
    model
        .model
        .link_boxes(angles)
        .into_iter()
        .map(|b| LinkPose {
            name: b.name,
            x: b.center[0],
            y: b.center[1],
            z: b.center[2],
            sx: b.size[0],
            sy: b.size[1],
            sz: b.size[2],
            qx: b.rotation[0],
            qy: b.rotation[1],
            qz: b.rotation[2],
            qw: b.rotation[3],
        })
        .collect()
}

pub fn movable_joints(model: &ParsedUrdf, angles: &[(String, f32)]) -> Vec<MovableJoint> {
    model
        .joints
        .iter()
        .filter(|joint| {
            matches!(
                joint.joint_type.as_str(),
                "revolute" | "continuous" | "prismatic"
            )
        })
        .map(|joint| {
            let value = angles
                .iter()
                .find(|(name, _)| name == &joint.name)
                .map(|(_, value)| *value)
                .unwrap_or(0.0);
            let (lower, upper) = RobotModel::slider_limits(joint);
            MovableJoint {
                name: joint.name.clone(),
                joint_type: joint.joint_type.clone(),
                lower,
                upper,
                value: value.clamp(lower, upper),
            }
        })
        .collect()
}

/// Move posed links by a mobile-base pose `[x, y, yaw]`: position and orientation turn
/// about z by `yaw`, then shift by `x, y`.
pub fn apply_base(links: &[LinkPose], base: [f32; 3]) -> Vec<LinkPose> {
    let (s, c) = base[2].sin_cos();
    let (hs, hc) = (base[2] * 0.5).sin_cos();
    links
        .iter()
        .map(|l| {
            let mut out = l.clone();
            out.x = c * l.x - s * l.y + base[0];
            out.y = s * l.x + c * l.y + base[1];
            // (0, 0, hs, hc) * (qx, qy, qz, qw)
            out.qx = hc * l.qx - hs * l.qy;
            out.qy = hc * l.qy + hs * l.qx;
            out.qz = hc * l.qz + hs * l.qw;
            out.qw = hc * l.qw - hs * l.qz;
            out
        })
        .collect()
}

#[cfg(test)]
#[allow(clippy::panic)]
mod tests {
    use super::*;

    fn ok<T>(r: Result<T, String>) -> T {
        match r {
            Ok(v) => v,
            Err(err) => panic!("urdf parse failed: {err}"),
        }
    }

    fn find<'a>(poses: &'a [LinkPose], name: &str) -> &'a LinkPose {
        match poses.iter().find(|p| p.name == name) {
            Some(p) => p,
            None => panic!("missing link pose {name}"),
        }
    }

    const PLANAR: &str = r#"
        <robot name="fixture_arm">
          <link name="base"/>
          <link name="link1"/>
          <joint name="shoulder" type="revolute">
            <parent link="base"/>
            <child link="link1"/>
            <origin xyz="0 0 0.2" rpy="0 0 0"/>
            <axis xyz="0 1 0"/>
            <limit lower="-1.57" upper="1.57" effort="1" velocity="1"/>
          </joint>
          <link name="link2"/>
          <joint name="elbow" type="revolute">
            <parent link="link1"/>
            <child link="link2"/>
            <origin xyz="0.25 0 0" rpy="0 0 0"/>
            <axis xyz="0 1 0"/>
            <limit lower="-2" upper="2" effort="1" velocity="1"/>
          </joint>
        </robot>
    "#;

    #[test]
    fn zero_pose_places_elbow_along_x() {
        let model = ok(parse_urdf(PLANAR));
        let poses = pose_links(&model, &[]);
        let link2 = find(&poses, "link2");
        assert!((link2.x - 0.25).abs() < 1.0e-4, "x {}", link2.x);
        assert!(link2.y.abs() < 1.0e-4);
        assert!((link2.z - 0.2).abs() < 1.0e-4, "z {}", link2.z);
        assert!((link2.qw - 1.0).abs() < 1.0e-4);
    }

    #[test]
    fn shoulder_quarter_turn_drops_the_elbow_and_turns_it() {
        let model = ok(parse_urdf(PLANAR));
        let poses = pose_links(
            &model,
            &[("shoulder".to_string(), std::f32::consts::FRAC_PI_2)],
        );
        let link2 = find(&poses, "link2");
        assert!(link2.x.abs() < 1.0e-3, "x {}", link2.x);
        assert!((link2.z - (-0.05)).abs() < 1.0e-3, "z {}", link2.z);
        // 90 deg about y: (0, sin 45, 0, cos 45)
        assert!(
            (link2.qy - std::f32::consts::FRAC_1_SQRT_2).abs() < 1.0e-3,
            "qy {}",
            link2.qy
        );
    }

    #[test]
    fn movable_joints_report_limits_and_clamp() {
        let model = ok(parse_urdf(PLANAR));
        let joints = movable_joints(&model, &[("elbow".to_string(), 5.0)]);
        assert_eq!(joints.len(), 2);
        let elbow = joints.iter().find(|j| j.name == "elbow");
        assert!(elbow.is_some_and(|j| j.value == 2.0 && j.lower == -2.0));
    }

    #[test]
    fn base_yaw_turns_position_and_orientation() {
        let link = LinkPose {
            name: "l".to_string(),
            x: 1.0,
            y: 0.0,
            z: 0.5,
            sx: 0.1,
            sy: 0.1,
            sz: 0.1,
            qx: 0.0,
            qy: 0.0,
            qz: 0.0,
            qw: 1.0,
        };
        let out = apply_base(&[link], [0.2, 0.0, std::f32::consts::FRAC_PI_2]);
        assert!((out[0].x - 0.2).abs() < 1e-5);
        assert!((out[0].y - 1.0).abs() < 1e-5);
        assert!((out[0].qz - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5);
    }

    /// Needs the Nori URDF from norirobotics-mcp on this machine, via `ROBOTCRAFT_NORI_URDF`
    /// or the `nori_urdf` setting. Run with `cargo test -- --ignored`.
    #[test]
    #[ignore = "needs ROBOTCRAFT_NORI_URDF or the nori_urdf setting"]
    fn nori_expanded_urdf_has_the_shoulder() {
        let Some(path) = default_nori_urdf() else {
            panic!("no Nori URDF configured");
        };
        let model = ok(load_urdf_file(&path));
        assert_eq!(model.name, "nori");
        assert!(model
            .joints
            .iter()
            .any(|joint| joint.name == "left_shoulder_pitch_joint"));
        assert!(pose_links(&model, &[]).len() > 10);
    }
}
