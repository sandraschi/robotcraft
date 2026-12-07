# Nori URDF Posing, Forward Kinematics & Reachability

RobotCraft includes built-in kinematics solvers and URDF link-frame inspection for offline testing and joint-limit verification.

## Nori URDF Loader

- Loads the URDF from `ROBOTCRAFT_NORI_URDF`, else the `nori_urdf` user setting (studio: File > Open URDF...). There is no built-in default path. The Nori A3 file is `models/nori_description/urdf/nori.expanded.urdf` in the norirobotics-mcp repo.
- Draws link frames in the local 3D viewport when Nori is selected; interactive joint sliders re-pose the kinematic tree live.
- Links with mesh-only geometry fall back cleanly to their collision bounding box (or a 4 cm reference cube) so posing works without external STL dependencies.

## Kinematics & Reachability (`robotcraft-core`)

- Planar forward kinematics (`urdf_pose`) and workspace reachability sphere validation covered by unit tests.
- Pairs with `dojo2d.rs` floorplan twins and doorway-width clearance checks before deploying a robot into a tight corridor.
