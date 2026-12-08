# Nori URDF Posing, Forward Kinematics & Reachability

RobotCraft includes built-in kinematics solvers and URDF link-frame inspection for offline testing and joint-limit verification.

## Nori URDF Loader

- Loads the URDF from `ROBOTCRAFT_NORI_URDF`, else the `nori_urdf` user setting (studio: File > Open URDF...). There is no built-in default path. The Nori A3 file is `models/nori_description/urdf/nori.expanded.urdf` in the norirobotics-mcp repo.
- Draws link frames in the local 3D viewport when Nori is selected; interactive joint sliders re-pose the kinematic tree live.
- Parsing is `urdf-rs`, forward kinematics is `k` (crates.io), wrapped in `robotcraft-core/src/model3d.rs`. Every posed link has a position and an orientation (quaternion).
- Visual geometry (else collision) becomes triangle meshes: boxes, cylinders, capsules and spheres as small primitives; mesh files (STL via `mesh-loader`) resolved relative to the URDF's folder or through `package://<pkg>/` by finding a folder named `<pkg>` above the URDF. Meshes over 2500 triangles are reduced by vertex clustering (Nori: about 130k down to 45,902).
- A mesh file that cannot be found or read is listed as a warning and left out; nothing is drawn in its place. A link with no geometry at all shows as a 4 cm cube in the box view.
- The studio draws the triangles shaded (two-sided, sorted far to near) with the same camera as the grid; the wireframe toggle draws edges. Joint sliders re-pose the loaded model without re-reading files.

## Kinematics & Reachability (`robotcraft-core`)

- Planar forward kinematics (`urdf_pose`) and workspace reachability sphere validation covered by unit tests.
- Pairs with `dojo2d.rs` floorplan twins and doorway-width clearance checks before deploying a robot into a tight corridor.
