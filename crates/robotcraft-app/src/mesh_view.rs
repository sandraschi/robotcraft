//! Shaded triangle view of a URDF model in the 3D viewport.
//!
//! Triangles come posed from `robotcraft_core::model3d`, get the mobile-base pose, are
//! projected with the same camera as the grid, sorted far to near (painter's algorithm) and
//! drawn as one `egui::Mesh`. Shading is two-sided Lambert from a light over the camera's
//! shoulder, so decimated meshes with mixed winding still read correctly.

use eframe::egui::{self, Color32, Pos2};
use robotcraft_core::model3d::{RobotModel, WorldTri};

/// Screen position and view depth (larger is farther) of a world point. The studio's
/// `project_3d_point` is this without the depth.
pub fn project(p: [f32; 3], yaw: f32, pitch: f32, zoom: f32, center: Pos2) -> (Pos2, f32) {
    let v = view(p, yaw, pitch);
    let scale = 150.0 * zoom;
    let depth = (1.0 + v[1] * 0.20).max(0.15);
    (
        egui::pos2(
            center.x + (v[0] / depth) * scale,
            center.y - (v[2] / depth) * scale,
        ),
        v[1],
    )
}

/// World to view: turn by yaw about z, then tilt by pitch about x. y is depth.
fn view(p: [f32; 3], yaw: f32, pitch: f32) -> [f32; 3] {
    let (sy, cy) = yaw.sin_cos();
    let x1 = p[0] * cy - p[1] * sy;
    let y1 = p[0] * sy + p[1] * cy;
    let (sp, cp) = pitch.sin_cos();
    [x1, y1 * cp - p[2] * sp, y1 * sp + p[2] * cp]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Brightness 0.35..1.0 for a triangle given in view space.
pub fn shade(v: &[[f32; 3]; 3]) -> f32 {
    let n = cross(sub(v[1], v[0]), sub(v[2], v[0]));
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len < 1.0e-12 {
        return 0.6;
    }
    // Light from the viewer, a little up and to the left.
    let l = [-0.35_f32, -0.80, 0.49];
    let lambert = ((n[0] * l[0] + n[1] * l[1] + n[2] * l[2]) / len).abs();
    0.35 + 0.65 * lambert
}

fn based(p: [f32; 3], base: [f32; 3]) -> [f32; 3] {
    let (s, c) = base[2].sin_cos();
    [
        c * p[0] - s * p[1] + base[0],
        s * p[0] + c * p[1] + base[1],
        p[2],
    ]
}

/// Build the sorted, shaded mesh. Separate from drawing so it can be tested.
#[allow(clippy::too_many_arguments)]
pub fn build_mesh(
    tris: &[WorldTri],
    base: [f32; 3],
    yaw: f32,
    pitch: f32,
    zoom: f32,
    center: Pos2,
) -> egui::Mesh {
    let mut staged: Vec<(f32, [Pos2; 3], Color32)> = tris
        .iter()
        .map(|t| {
            let w = [
                based(t.v[0], base),
                based(t.v[1], base),
                based(t.v[2], base),
            ];
            let v = [
                view(w[0], yaw, pitch),
                view(w[1], yaw, pitch),
                view(w[2], yaw, pitch),
            ];
            let k = shade(&v);
            let color = Color32::from_rgba_unmultiplied(
                (t.color[0].clamp(0.0, 1.0) * k * 255.0) as u8,
                (t.color[1].clamp(0.0, 1.0) * k * 255.0) as u8,
                (t.color[2].clamp(0.0, 1.0) * k * 255.0) as u8,
                (t.color[3].clamp(0.15, 1.0) * 255.0) as u8,
            );
            let p = [
                project(w[0], yaw, pitch, zoom, center).0,
                project(w[1], yaw, pitch, zoom, center).0,
                project(w[2], yaw, pitch, zoom, center).0,
            ];
            ((v[0][1] + v[1][1] + v[2][1]) / 3.0, p, color)
        })
        .collect();
    // Far first.
    staged.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut mesh = egui::Mesh::default();
    for (_, p, color) in staged {
        let i = mesh.vertices.len() as u32;
        for q in p {
            mesh.colored_vertex(q, color);
        }
        mesh.add_triangle(i, i + 1, i + 2);
    }
    mesh
}

/// Draw the model. With `wireframe` only triangle edges are drawn, thin and bright.
#[allow(clippy::too_many_arguments)]
pub fn draw_model(
    painter: &egui::Painter,
    model: &RobotModel,
    angles: &[(String, f32)],
    base: [f32; 3],
    yaw: f32,
    pitch: f32,
    zoom: f32,
    center: Pos2,
    wireframe: bool,
) -> usize {
    let tris = model.world_triangles(angles);
    if wireframe {
        let stroke = egui::Stroke::new(0.6, Color32::from_rgb(56, 189, 248));
        for t in &tris {
            let p: Vec<Pos2> =
                t.v.iter()
                    .map(|v| project(based(*v, base), yaw, pitch, zoom, center).0)
                    .collect();
            painter.line_segment([p[0], p[1]], stroke);
            painter.line_segment([p[1], p[2]], stroke);
            painter.line_segment([p[2], p[0]], stroke);
        }
    } else {
        painter.add(egui::Shape::mesh(build_mesh(
            &tris, base, yaw, pitch, zoom, center,
        )));
    }
    tris.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tri(z: f32, y: f32) -> WorldTri {
        WorldTri {
            v: [[0.0, y, z], [0.1, y, z], [0.0, y, z + 0.1]],
            color: [1.0, 1.0, 1.0, 1.0],
        }
    }

    #[test]
    fn far_triangles_are_drawn_first() {
        // yaw 0, pitch 0: view depth is world y.
        let mesh = build_mesh(
            &[tri(0.0, -0.5), tri(0.0, 0.5)],
            [0.0; 3],
            0.0,
            0.0,
            1.0,
            egui::pos2(0.0, 0.0),
        );
        assert_eq!(mesh.vertices.len(), 6);
        assert_eq!(mesh.indices.len(), 6);
        // The y = 0.5 (far) triangle is smaller on screen and comes first.
        let first = mesh.vertices[1].pos.x - mesh.vertices[0].pos.x;
        let second = mesh.vertices[4].pos.x - mesh.vertices[3].pos.x;
        assert!(first < second, "{first} vs {second}");
    }

    #[test]
    fn shading_is_two_sided_and_bounded() {
        let a = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
        let b = [[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]];
        assert!((shade(&a) - shade(&b)).abs() < 1e-6);
        assert!(shade(&a) >= 0.35 && shade(&a) <= 1.0);
    }

    #[test]
    fn projection_matches_the_grid_camera() {
        let (p, d) = project([0.0, 0.0, 0.5], 0.3, 0.4, 1.0, egui::pos2(100.0, 100.0));
        assert!(p.y < 100.0, "points above the ground draw above the centre");
        assert!(d.is_finite());
    }
}
