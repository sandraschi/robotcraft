//! Robot geometry from a URDF: `urdf-rs` parses, `k` does the kinematics, `mesh-loader`
//! reads STL meshes. Primitives (box, cylinder, sphere, capsule) become small triangle meshes
//! so the studio draws everything the same way, with each part's full orientation.
//!
//! Mesh files resolve relative to the URDF's folder (`../meshes/x.stl`) or through
//! `package://<pkg>/...` by looking for a folder named `<pkg>` above the URDF. A mesh that
//! cannot be read is listed in `mesh_warnings` and drawn as its bounding box is unknown, so
//! it is skipped rather than invented.

use k::nalgebra as na;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Triangles per mesh after reduction. Nori's STLs run up to about 10k each.
pub const DEFAULT_MAX_TRIANGLES: usize = 2500;

#[derive(Debug, Clone, Default)]
pub struct TriMesh {
    pub positions: Vec<[f32; 3]>,
    pub triangles: Vec<[u32; 3]>,
}

impl TriMesh {
    pub fn bbox(&self) -> Option<([f32; 3], [f32; 3])> {
        let first = *self.positions.first()?;
        let mut lo = first;
        let mut hi = first;
        for p in &self.positions {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        Some((lo, hi))
    }

    /// Vertex clustering on a grid that grows until the triangle count fits. Keeps the shape
    /// recognisable; thin details merge first.
    pub fn reduced(&self, max_triangles: usize) -> TriMesh {
        if self.triangles.len() <= max_triangles || max_triangles == 0 {
            return self.clone();
        }
        let Some((lo, hi)) = self.bbox() else {
            return self.clone();
        };
        let diag = ((hi[0] - lo[0]).powi(2) + (hi[1] - lo[1]).powi(2) + (hi[2] - lo[2]).powi(2))
            .sqrt()
            .max(1.0e-6);
        let mut cells = 120.0_f32;
        let mut best = self.clone();
        for _ in 0..12 {
            let cell = diag / cells;
            let mut index: HashMap<(i32, i32, i32), u32> = HashMap::new();
            let mut sums: Vec<([f32; 3], f32)> = Vec::new();
            let mut remap = Vec::with_capacity(self.positions.len());
            for p in &self.positions {
                let key = (
                    ((p[0] - lo[0]) / cell) as i32,
                    ((p[1] - lo[1]) / cell) as i32,
                    ((p[2] - lo[2]) / cell) as i32,
                );
                let id = *index.entry(key).or_insert_with(|| {
                    sums.push(([0.0; 3], 0.0));
                    (sums.len() - 1) as u32
                });
                let s = &mut sums[id as usize];
                s.0[0] += p[0];
                s.0[1] += p[1];
                s.0[2] += p[2];
                s.1 += 1.0;
                remap.push(id);
            }
            let positions: Vec<[f32; 3]> = sums
                .iter()
                .map(|(s, n)| [s[0] / n, s[1] / n, s[2] / n])
                .collect();
            let mut seen = std::collections::HashSet::new();
            let triangles: Vec<[u32; 3]> = self
                .triangles
                .iter()
                .filter_map(|t| {
                    let a = *remap.get(t[0] as usize)?;
                    let b = *remap.get(t[1] as usize)?;
                    let c = *remap.get(t[2] as usize)?;
                    if a == b || b == c || a == c {
                        return None;
                    }
                    let mut key = [a, b, c];
                    key.sort_unstable();
                    seen.insert(key).then_some([a, b, c])
                })
                .collect();
            best = TriMesh {
                positions,
                triangles,
            };
            if best.triangles.len() <= max_triangles {
                break;
            }
            cells *= 0.75;
        }
        best
    }
}

/// Box centred on the origin.
pub fn box_mesh(size: [f32; 3]) -> TriMesh {
    let [x, y, z] = [size[0] * 0.5, size[1] * 0.5, size[2] * 0.5];
    let positions = vec![
        [-x, -y, -z],
        [x, -y, -z],
        [x, y, -z],
        [-x, y, -z],
        [-x, -y, z],
        [x, -y, z],
        [x, y, z],
        [-x, y, z],
    ];
    let triangles = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [1, 2, 6],
        [1, 6, 5],
        [2, 3, 7],
        [2, 7, 6],
        [3, 0, 4],
        [3, 4, 7],
    ];
    TriMesh {
        positions,
        triangles,
    }
}

/// Cylinder along z, centred on the origin (URDF convention).
pub fn cylinder_mesh(radius: f32, length: f32, segments: u32) -> TriMesh {
    let n = segments.max(6);
    let h = length * 0.5;
    let mut positions = vec![[0.0, 0.0, -h], [0.0, 0.0, h]];
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        positions.push([radius * c, radius * s, -h]);
        positions.push([radius * c, radius * s, h]);
    }
    let mut triangles = Vec::new();
    for i in 0..n {
        let b0 = 2 + 2 * i;
        let t0 = b0 + 1;
        let b1 = 2 + 2 * ((i + 1) % n);
        let t1 = b1 + 1;
        triangles.push([0, b1, b0]);
        triangles.push([1, t0, t1]);
        triangles.push([b0, b1, t1]);
        triangles.push([b0, t1, t0]);
    }
    TriMesh {
        positions,
        triangles,
    }
}

pub fn sphere_mesh(radius: f32, rings: u32, sectors: u32) -> TriMesh {
    let rings = rings.max(3);
    let sectors = sectors.max(6);
    let mut positions = Vec::new();
    for r in 0..=rings {
        let phi = std::f32::consts::PI * r as f32 / rings as f32;
        for s in 0..sectors {
            let theta = std::f32::consts::TAU * s as f32 / sectors as f32;
            positions.push([
                radius * phi.sin() * theta.cos(),
                radius * phi.sin() * theta.sin(),
                radius * phi.cos(),
            ]);
        }
    }
    let mut triangles = Vec::new();
    for r in 0..rings {
        for s in 0..sectors {
            let a = r * sectors + s;
            let b = r * sectors + (s + 1) % sectors;
            let c = (r + 1) * sectors + s;
            let d = (r + 1) * sectors + (s + 1) % sectors;
            triangles.push([a, c, b]);
            triangles.push([b, c, d]);
        }
    }
    TriMesh {
        positions,
        triangles,
    }
}

#[derive(Debug, Clone)]
pub struct Part {
    pub link: String,
    pub local: na::Isometry3<f32>,
    pub scale: [f32; 3],
    pub mesh: Arc<TriMesh>,
    pub color: [f32; 4],
    /// `primitive` or the mesh file it came from.
    pub source: String,
}

#[derive(Debug, Clone)]
pub struct JointInfo {
    pub name: String,
    pub joint_type: String,
    pub parent: String,
    pub child: String,
    pub lower: f32,
    pub upper: f32,
}

#[derive(Debug, Clone)]
pub struct LinkBox {
    pub name: String,
    pub center: [f32; 3],
    pub size: [f32; 3],
    /// x, y, z, w
    pub rotation: [f32; 4],
}

fn quat(q: &na::UnitQuaternion<f32>) -> [f32; 4] {
    [q.i, q.j, q.k, q.w]
}

#[derive(Debug, Clone, Copy)]
pub struct WorldTri {
    pub v: [[f32; 3]; 3],
    pub color: [f32; 4],
}

pub struct RobotModel {
    pub name: String,
    chain: k::Chain<f32>,
    pub links: Vec<String>,
    pub joints: Vec<JointInfo>,
    pub parts: Vec<Part>,
    pub mesh_warnings: Vec<String>,
}

impl std::fmt::Debug for RobotModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RobotModel")
            .field("name", &self.name)
            .field("links", &self.links.len())
            .field("joints", &self.joints.len())
            .field("parts", &self.parts.len())
            .finish()
    }
}

fn joint_type_name(t: &urdf_rs::JointType) -> &'static str {
    match t {
        urdf_rs::JointType::Revolute => "revolute",
        urdf_rs::JointType::Continuous => "continuous",
        urdf_rs::JointType::Prismatic => "prismatic",
        urdf_rs::JointType::Fixed => "fixed",
        urdf_rs::JointType::Floating => "floating",
        urdf_rs::JointType::Planar => "planar",
        urdf_rs::JointType::Spherical => "spherical",
    }
}

fn f3(v: &[f64; 3]) -> [f32; 3] {
    [v[0] as f32, v[1] as f32, v[2] as f32]
}

/// Find a mesh file named in the URDF.
pub fn resolve_mesh_path(filename: &str, urdf_dir: Option<&Path>) -> Option<PathBuf> {
    let name = filename.trim();
    if let Some(rest) = name.strip_prefix("package://") {
        let (pkg, tail) = rest.split_once('/')?;
        let mut dir = urdf_dir?.to_path_buf();
        for _ in 0..6 {
            if dir.file_name().is_some_and(|n| n == pkg) {
                return Some(dir.join(tail));
            }
            let candidate = dir.join(pkg).join(tail);
            if candidate.is_file() {
                return Some(candidate);
            }
            dir = dir.parent()?.to_path_buf();
        }
        return None;
    }
    let plain = name.strip_prefix("file://").unwrap_or(name);
    let path = Path::new(plain);
    if path.is_absolute() {
        Some(path.to_path_buf())
    } else {
        urdf_dir.map(|d| d.join(path))
    }
}

fn load_mesh_file(path: &Path) -> Result<TriMesh, String> {
    let loader = mesh_loader::Loader::default().merge_meshes(true);
    let scene = loader
        .load(path)
        .map_err(|err| format!("{}: {err}", path.display()))?;
    let mut out = TriMesh::default();
    for mesh in scene.meshes {
        let offset = out.positions.len() as u32;
        out.positions.extend(mesh.vertices.iter().copied());
        out.triangles.extend(
            mesh.faces
                .iter()
                .map(|f| [f[0] + offset, f[1] + offset, f[2] + offset]),
        );
    }
    if out.triangles.is_empty() {
        return Err(format!("{}: no triangles", path.display()));
    }
    Ok(out)
}

impl RobotModel {
    /// Parse a URDF. `urdf_dir` is where relative mesh paths start; without it, mesh
    /// geometry is skipped (and listed in `mesh_warnings`).
    pub fn from_urdf_str(
        text: &str,
        urdf_dir: Option<&Path>,
        max_triangles: usize,
    ) -> Result<Self, String> {
        let robot = urdf_rs::read_from_string(text).map_err(|err| format!("urdf: {err}"))?;
        if robot.links.is_empty() {
            return Err("urdf has no links".to_string());
        }
        let chain = k::Chain::<f32>::from(&robot);
        let materials: HashMap<String, [f32; 4]> = robot
            .materials
            .iter()
            .filter_map(|m| {
                let c = m.color.as_ref()?.rgba;
                Some((
                    m.name.clone(),
                    [c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32],
                ))
            })
            .collect();

        let mut mesh_cache: HashMap<PathBuf, Arc<TriMesh>> = HashMap::new();
        let mut mesh_warnings = Vec::new();
        let mut parts = Vec::new();
        for link in &robot.links {
            // Visual geometry when present, else collision.
            let geoms: Vec<(&urdf_rs::Geometry, &urdf_rs::Pose, Option<[f32; 4]>)> =
                if !link.visual.is_empty() {
                    link.visual
                        .iter()
                        .map(|v| {
                            let color = v.material.as_ref().and_then(|m| {
                                m.color
                                    .as_ref()
                                    .map(|c| {
                                        [
                                            c.rgba[0] as f32,
                                            c.rgba[1] as f32,
                                            c.rgba[2] as f32,
                                            c.rgba[3] as f32,
                                        ]
                                    })
                                    .or_else(|| materials.get(&m.name).copied())
                            });
                            (&v.geometry, &v.origin, color)
                        })
                        .collect()
                } else {
                    link.collision
                        .iter()
                        .map(|c| (&c.geometry, &c.origin, None))
                        .collect()
                };
            for (geometry, origin, color) in geoms {
                let local = k::urdf::isometry_from::<f32>(origin);
                let (mesh, scale, source) = match geometry {
                    urdf_rs::Geometry::Box { size } => (
                        Arc::new(box_mesh(f3(size))),
                        [1.0; 3],
                        "primitive".to_string(),
                    ),
                    urdf_rs::Geometry::Cylinder { radius, length } => (
                        Arc::new(cylinder_mesh(*radius as f32, *length as f32, 18)),
                        [1.0; 3],
                        "primitive".to_string(),
                    ),
                    urdf_rs::Geometry::Capsule { radius, length } => (
                        Arc::new(cylinder_mesh(
                            *radius as f32,
                            (*length + 2.0 * *radius) as f32,
                            18,
                        )),
                        [1.0; 3],
                        "primitive".to_string(),
                    ),
                    urdf_rs::Geometry::Sphere { radius } => (
                        Arc::new(sphere_mesh(*radius as f32, 6, 10)),
                        [1.0; 3],
                        "primitive".to_string(),
                    ),
                    urdf_rs::Geometry::Mesh { filename, scale } => {
                        let scale = scale.map(|s| f3(&s)).unwrap_or([1.0; 3]);
                        let Some(path) = resolve_mesh_path(filename, urdf_dir) else {
                            mesh_warnings.push(format!("{}: cannot resolve {filename}", link.name));
                            continue;
                        };
                        let mesh = match mesh_cache.get(&path) {
                            Some(m) => Arc::clone(m),
                            None => match load_mesh_file(&path) {
                                Ok(m) => {
                                    let m = Arc::new(m.reduced(max_triangles));
                                    mesh_cache.insert(path.clone(), Arc::clone(&m));
                                    m
                                }
                                Err(err) => {
                                    mesh_warnings.push(format!("{}: {err}", link.name));
                                    continue;
                                }
                            },
                        };
                        (mesh, scale, path.to_string_lossy().to_string())
                    }
                };
                parts.push(Part {
                    link: link.name.clone(),
                    local,
                    scale,
                    mesh,
                    color: color.unwrap_or([0.62, 0.70, 0.80, 1.0]),
                    source,
                });
            }
        }

        let joints = robot
            .joints
            .iter()
            .map(|j| JointInfo {
                name: j.name.clone(),
                joint_type: joint_type_name(&j.joint_type).to_string(),
                parent: j.parent.link.clone(),
                child: j.child.link.clone(),
                lower: j.limit.lower as f32,
                upper: j.limit.upper as f32,
            })
            .collect();

        Ok(Self {
            name: robot.name.clone(),
            chain,
            links: robot.links.iter().map(|l| l.name.clone()).collect(),
            joints,
            parts,
            mesh_warnings,
        })
    }

    pub fn from_urdf_file(path: &Path, max_triangles: usize) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|err| format!("read {}: {err}", path.display()))?;
        Self::from_urdf_str(&text, path.parent(), max_triangles)
    }

    /// Slider range for a joint: continuous and unbounded joints get [-pi, pi].
    pub fn slider_limits(joint: &JointInfo) -> (f32, f32) {
        if joint.joint_type == "continuous" || joint.upper <= joint.lower {
            (-std::f32::consts::PI, std::f32::consts::PI)
        } else {
            (joint.lower, joint.upper)
        }
    }

    /// Set every movable joint (missing ones to 0, all clamped to their slider range) and
    /// return the world transform of each link.
    pub fn link_transforms(&self, angles: &[(String, f32)]) -> HashMap<String, na::Isometry3<f32>> {
        for j in &self.joints {
            if !matches!(
                j.joint_type.as_str(),
                "revolute" | "continuous" | "prismatic"
            ) {
                continue;
            }
            let (lo, hi) = Self::slider_limits(j);
            let value = angles
                .iter()
                .find(|(n, _)| n == &j.name)
                .map(|(_, v)| *v)
                .unwrap_or(0.0)
                .clamp(lo, hi);
            if let Some(node) = self.chain.find(&j.name) {
                // k enforces URDF limits itself for bounded joints; continuous ones are free.
                node.set_joint_position_clamped(value);
            }
        }
        self.chain.update_transforms();
        self.links
            .iter()
            .filter_map(|name| {
                let node = self.chain.find_link(name)?;
                Some((name.clone(), node.world_transform()?))
            })
            .collect()
    }

    /// World-space triangles for drawing.
    pub fn world_triangles(&self, angles: &[(String, f32)]) -> Vec<WorldTri> {
        let frames = self.link_transforms(angles);
        let mut out = Vec::new();
        for part in &self.parts {
            let Some(link_tf) = frames.get(&part.link) else {
                continue;
            };
            let tf = link_tf * part.local;
            let world: Vec<[f32; 3]> = part
                .mesh
                .positions
                .iter()
                .map(|p| {
                    let q = tf
                        * na::Point3::new(
                            p[0] * part.scale[0],
                            p[1] * part.scale[1],
                            p[2] * part.scale[2],
                        );
                    [q.x, q.y, q.z]
                })
                .collect();
            for t in &part.mesh.triangles {
                let (Some(a), Some(b), Some(c)) = (
                    world.get(t[0] as usize),
                    world.get(t[1] as usize),
                    world.get(t[2] as usize),
                ) else {
                    continue;
                };
                out.push(WorldTri {
                    v: [*a, *b, *c],
                    color: part.color,
                });
            }
        }
        out
    }

    /// Centre, size and orientation of each link's first part, for the box view and the
    /// `urdf_pose` output. The size is measured in the part's own frame; `rotation` turns
    /// that frame into the world (quaternion x, y, z, w).
    pub fn link_boxes(&self, angles: &[(String, f32)]) -> Vec<LinkBox> {
        let frames = self.link_transforms(angles);
        self.links
            .iter()
            .filter_map(|name| {
                let tf = frames.get(name)?;
                match self.parts.iter().find(|p| &p.link == name) {
                    Some(part) => {
                        let (lo, hi) = part.mesh.bbox()?;
                        let mid = na::Point3::new(
                            (lo[0] + hi[0]) * 0.5 * part.scale[0],
                            (lo[1] + hi[1]) * 0.5 * part.scale[1],
                            (lo[2] + hi[2]) * 0.5 * part.scale[2],
                        );
                        let world = tf * part.local;
                        let c = world * mid;
                        let size = [
                            ((hi[0] - lo[0]) * part.scale[0]).abs(),
                            ((hi[1] - lo[1]) * part.scale[1]).abs(),
                            ((hi[2] - lo[2]) * part.scale[2]).abs(),
                        ];
                        Some(LinkBox {
                            name: name.clone(),
                            center: [c.x, c.y, c.z],
                            size,
                            rotation: quat(&world.rotation),
                        })
                    }
                    None => {
                        let t = tf.translation.vector;
                        Some(LinkBox {
                            name: name.clone(),
                            center: [t.x, t.y, t.z],
                            size: [0.04, 0.04, 0.04],
                            rotation: quat(&tf.rotation),
                        })
                    }
                }
            })
            .collect()
    }

    pub fn triangle_count(&self) -> usize {
        self.parts.iter().map(|p| p.mesh.triangles.len()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLANAR: &str = r#"
        <robot name="fixture_arm">
          <link name="base"/>
          <link name="link1">
            <visual><origin xyz="0.125 0 0"/><geometry><box size="0.25 0.04 0.04"/></geometry></visual>
          </link>
          <joint name="shoulder" type="revolute">
            <parent link="base"/><child link="link1"/>
            <origin xyz="0 0 0.2" rpy="0 0 0"/><axis xyz="0 1 0"/>
            <limit lower="-1.57" upper="1.57" effort="1" velocity="1"/>
          </joint>
          <link name="link2"/>
          <joint name="elbow" type="revolute">
            <parent link="link1"/><child link="link2"/>
            <origin xyz="0.25 0 0" rpy="0 0 0"/><axis xyz="0 1 0"/>
            <limit lower="-2" upper="2" effort="1" velocity="1"/>
          </joint>
        </robot>
    "#;

    fn model() -> Option<RobotModel> {
        let m = RobotModel::from_urdf_str(PLANAR, None, DEFAULT_MAX_TRIANGLES);
        assert!(m.is_ok(), "{:?}", m.err());
        m.ok()
    }

    #[test]
    fn k_places_the_elbow_and_rotates_with_the_shoulder() {
        let Some(m) = model() else { return };
        let zero = m.link_transforms(&[]);
        let e = zero.get("link2").map(|t| t.translation.vector);
        assert!(e.is_some_and(|v| (v.x - 0.25).abs() < 1e-4 && (v.z - 0.2).abs() < 1e-4));
        let bent = m.link_transforms(&[("shoulder".to_string(), std::f32::consts::FRAC_PI_2)]);
        let e = bent.get("link2").map(|t| t.translation.vector);
        assert!(
            e.is_some_and(|v| v.x.abs() < 1e-3 && (v.z + 0.05).abs() < 1e-3),
            "{e:?}"
        );
    }

    #[test]
    fn limits_clamp_and_box_turns_with_its_link() {
        let Some(m) = model() else { return };
        let over = m.link_transforms(&[("shoulder".to_string(), 9.0)]);
        let lim = m.link_transforms(&[("shoulder".to_string(), 1.57)]);
        let a = over.get("link2").map(|t| t.translation.vector);
        let b = lim.get("link2").map(|t| t.translation.vector);
        assert!(matches!((a, b), (Some(a), Some(b)) if (a - b).norm() < 1e-4));
        let tris = m.world_triangles(&[("shoulder".to_string(), std::f32::consts::FRAC_PI_2)]);
        assert_eq!(tris.len(), 12);
        // Rotated about y by +90 deg, the bar now hangs along -z: every vertex has |x| <= 0.02.
        assert!(tris.iter().all(|t| t.v.iter().all(|p| p[0].abs() <= 0.021)));
    }

    #[test]
    fn primitives_and_reduction() {
        assert_eq!(box_mesh([1.0, 1.0, 1.0]).triangles.len(), 12);
        assert_eq!(cylinder_mesh(0.1, 0.2, 18).triangles.len(), 72);
        let sphere = sphere_mesh(1.0, 16, 32);
        let reduced = sphere.reduced(200);
        assert!(
            reduced.triangles.len() <= 200,
            "{}",
            reduced.triangles.len()
        );
        assert!(reduced.triangles.len() > 20);
        let (lo, hi) = reduced.bbox().unwrap_or(([0.0; 3], [0.0; 3]));
        assert!(hi[0] - lo[0] > 1.5, "shape kept its size");
    }

    #[test]
    fn mesh_paths_resolve_relative_and_package() {
        let dir = Path::new("/robots/nori_description/urdf");
        assert_eq!(
            resolve_mesh_path("../meshes/a.stl", Some(dir)),
            Some(PathBuf::from(
                "/robots/nori_description/urdf/../meshes/a.stl"
            ))
        );
        assert_eq!(
            resolve_mesh_path("package://nori_description/meshes/a.stl", Some(dir)),
            Some(PathBuf::from("/robots/nori_description/meshes/a.stl"))
        );
        assert_eq!(resolve_mesh_path("../meshes/a.stl", None), None);
    }

    #[test]
    fn missing_mesh_is_a_warning_not_a_shape() {
        let urdf = r#"<robot name="r"><link name="a"><visual><geometry><mesh filename="nope.stl"/></geometry></visual></link></robot>"#;
        let m = RobotModel::from_urdf_str(urdf, Some(Path::new(".")), 100);
        assert!(m.is_ok());
        if let Ok(m) = m {
            assert!(m.parts.is_empty());
            assert_eq!(m.mesh_warnings.len(), 1);
        }
    }

    #[test]
    fn saschibot_parts_are_all_primitives() {
        let m = RobotModel::from_urdf_str(crate::saschibot::URDF, None, DEFAULT_MAX_TRIANGLES);
        assert!(m.is_ok(), "{:?}", m.err());
        if let Ok(m) = m {
            assert!(m.parts.len() >= 30);
            assert!(m.parts.iter().all(|p| p.source == "primitive"));
            assert!(m.mesh_warnings.is_empty());
            let low = m.link_boxes(&[]);
            let high = m.link_boxes(&[
                ("lift_stage2".to_string(), 0.35),
                ("lift_stage3".to_string(), 0.7),
            ]);
            let top = |v: &[LinkBox]| v.iter().map(|l| l.center[2]).fold(f32::MIN, f32::max);
            assert!(top(&high) > top(&low) + 0.5);
        }
    }

    /// Needs the Nori URDF and its meshes (ROBOTCRAFT_NORI_URDF or the nori_urdf setting).
    #[test]
    #[ignore = "needs ROBOTCRAFT_NORI_URDF with meshes beside it"]
    fn nori_meshes_load_and_reduce() {
        let Some(path) = crate::urdf::default_nori_urdf() else {
            panic_free_fail("no Nori URDF configured");
            return;
        };
        let m = RobotModel::from_urdf_file(&path, DEFAULT_MAX_TRIANGLES);
        assert!(m.is_ok(), "{:?}", m.err());
        if let Ok(m) = m {
            assert!(m.mesh_warnings.is_empty(), "{:?}", m.mesh_warnings);
            assert!(
                m.parts
                    .iter()
                    .filter(|p| p.source.ends_with(".stl"))
                    .count()
                    >= 15
            );
            assert!(m
                .parts
                .iter()
                .all(|p| p.mesh.triangles.len() <= DEFAULT_MAX_TRIANGLES));
            // Millimetre STLs with scale 0.001 must come out robot-sized in metres.
            let tris = m.world_triangles(&[]);
            let mut lo = [f32::MAX; 3];
            let mut hi = [f32::MIN; 3];
            for p in tris.iter().flat_map(|t| t.v.iter()) {
                for i in 0..3 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
            eprintln!("nori: {} triangles, extent {lo:?} .. {hi:?}", tris.len());
            let height = hi[2] - lo[2];
            assert!((0.2..3.0).contains(&height), "height {height}");
        }
    }

    fn panic_free_fail(msg: &str) {
        assert!(msg.is_empty(), "{msg}");
    }
}
