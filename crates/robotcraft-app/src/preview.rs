//! Viewport preview of canned workflow keyframes.
//!
//! The keyframes from `RunAiBehaviorWorkflow` are sampled every frame and applied to the
//! robot's URDF joints (Saschibot built in, Nori from its configured file) and to a base
//! pose. Nothing is sent anywhere: the banner says "preview, not executed" the whole time.

use crate::RobotCraftGui;
use eframe::egui::{self, Color32, RichText};
use robotcraft_core::keyframes;
use robotcraft_core::urdf::{self, ParsedUrdf};
use serde_json::Value;
use std::time::Instant;

pub struct Preview {
    pub robot: String,
    pub workflow: String,
    pub keyframes: Vec<Value>,
    pub started: Instant,
    pub looping: bool,
}

impl Preview {
    pub fn duration(&self) -> f32 {
        keyframes::duration(&self.keyframes).max(0.001)
    }

    pub fn time(&self) -> f32 {
        let t = self.started.elapsed().as_secs_f32();
        if self.looping {
            t % self.duration()
        } else {
            t.min(self.duration())
        }
    }

    pub fn finished(&self) -> bool {
        !self.looping && self.started.elapsed().as_secs_f32() >= self.duration()
    }
}

/// `UrdfPose.path` for robots whose URDF the studio can pose.
pub fn urdf_path_for(robot: &str) -> Option<&'static str> {
    match robot {
        "saschibot" => Some(robotcraft_core::saschibot::BUILTIN_URDF_PATH),
        // Empty path: ROBOTCRAFT_NORI_URDF or the nori_urdf setting.
        "nori_a3" => Some(""),
        _ => None,
    }
}

/// Parsed URDF for the preview, so sampling does not re-read files every frame.
pub fn load_model(robot: &str) -> Option<ParsedUrdf> {
    match robot {
        "saschibot" => urdf::parse_urdf(robotcraft_core::saschibot::URDF).ok(),
        "nori_a3" => urdf::default_nori_urdf().and_then(|p| urdf::load_urdf_file(&p).ok()),
        _ => None,
    }
}

/// Keyframes from a workflow result, if it has any.
pub fn keyframes_of(result: &Value) -> Vec<Value> {
    result["trajectory"]["keyframes"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

pub fn start(app: &mut RobotCraftGui, looping: bool) {
    let Some(result) = app.workflow_result.as_ref() else {
        return;
    };
    let frames = keyframes_of(result);
    if frames.is_empty() {
        app.status_message = "This workflow has no keyframes to preview.".to_string();
        return;
    }
    let workflow = result["workflow"]
        .as_str()
        .unwrap_or("workflow")
        .to_string();
    let robot = result["robot_id"]
        .as_str()
        .unwrap_or(&app.selected_robot)
        .to_string();
    app.selected_robot = robot.clone();
    app.urdf_joint_values.clear();
    if urdf_path_for(&robot).is_some() {
        app.reload_urdf();
    }
    app.preview = Some(Preview {
        robot,
        workflow,
        keyframes: frames,
        started: Instant::now(),
        looping,
    });
    app.active_workspace = crate::ActiveWorkspace::ThreeJsViewer;
}

/// Advance the preview: pose URDF links and the base. Call once per frame before drawing.
pub fn tick(app: &mut RobotCraftGui, ctx: &egui::Context) {
    let Some(preview) = app.preview.as_ref() else {
        return;
    };
    if preview.robot != app.selected_robot {
        app.preview = None;
        return;
    }
    let sample = keyframes::sample(&preview.keyframes, preview.time());
    let (joints, base) = keyframes::split_base(&sample);
    app.virtual_x = base[0];
    app.virtual_y = base[1];
    app.virtual_yaw = base[2];
    if let Some(model) = app.urdf_model.as_ref() {
        for (name, value) in &joints {
            match app.urdf_joint_values.iter_mut().find(|(n, _)| n == name) {
                Some((_, v)) => *v = *value,
                None => app.urdf_joint_values.push((name.clone(), *value)),
            }
        }
        let links = base_transform(&urdf::pose_links(model, &app.urdf_joint_values), base);
        if let Some(pose) = app.urdf_pose.as_mut() {
            if let Some(obj) = pose.as_object_mut() {
                obj.insert(
                    "links".to_string(),
                    serde_json::to_value(links).unwrap_or(Value::Null),
                );
            }
        }
    }
    if app.preview.as_ref().is_some_and(Preview::finished) {
        app.preview = None;
        app.status_message = "Preview finished.".to_string();
    }
    ctx.request_repaint();
}

/// Rotate link positions by the base yaw and shift by the base translation.
pub fn base_transform(links: &[urdf::LinkPose], base: [f32; 3]) -> Vec<urdf::LinkPose> {
    let (s, c) = base[2].sin_cos();
    links
        .iter()
        .map(|l| {
            let mut out = l.clone();
            out.x = c * l.x - s * l.y + base[0];
            out.y = s * l.x + c * l.y + base[1];
            out
        })
        .collect()
}

/// Banner and controls above the viewport.
pub fn controls(app: &mut RobotCraftGui, ui: &mut egui::Ui) {
    let dark = ui.visuals().dark_mode;
    let warn = if dark {
        Color32::from_rgb(251, 191, 36)
    } else {
        Color32::from_rgb(133, 77, 14)
    };
    let mut stop = false;
    if let Some(preview) = app.preview.as_mut() {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "PREVIEW of canned keyframes, not executed: {} on {}  {:.1} / {:.1} s",
                    preview.workflow,
                    preview.robot,
                    preview.time(),
                    preview.duration()
                ))
                .color(warn)
                .strong(),
            );
            ui.checkbox(&mut preview.looping, "Loop");
            if ui.button("Stop preview").clicked() {
                stop = true;
            }
        });
        if app.urdf_model.is_none() {
            ui.label("No URDF loaded for this robot: the preview moves the base only.");
        }
    }
    if stop {
        app.preview = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_transform_turns_and_shifts() {
        let link = urdf::LinkPose {
            name: "l".to_string(),
            x: 1.0,
            y: 0.0,
            z: 0.5,
            sx: 0.1,
            sy: 0.1,
            sz: 0.1,
        };
        let out = base_transform(&[link], [0.2, 0.0, std::f32::consts::FRAC_PI_2]);
        assert!((out[0].x - 0.2).abs() < 1e-5);
        assert!((out[0].y - 1.0).abs() < 1e-5);
        assert!((out[0].z - 0.5).abs() < 1e-5);
    }

    #[test]
    fn saschibot_has_a_builtin_model_and_bumi_has_none() {
        assert!(load_model("saschibot").is_some());
        assert!(urdf_path_for("noetix_bumi").is_none());
        assert!(load_model("noetix_bumi").is_none());
    }

    #[test]
    fn finished_only_when_not_looping() {
        let p = Preview {
            robot: "saschibot".to_string(),
            workflow: "w".to_string(),
            keyframes: vec![
                serde_json::json!({"t_sec": 0.0}),
                serde_json::json!({"t_sec": 0.0}),
            ],
            started: Instant::now(),
            looping: true,
        };
        assert!(!p.finished());
    }
}
