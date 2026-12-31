# 3D URDF posing, kinematics and 2D LiDAR Dojo

## URDF loading and STL meshes

- Load any URDF via **File -> Open URDF...** (saved as `nori_urdf` in `settings.toml`), `--path`, or `ROBOTCRAFT_NORI_URDF`.
- `revolute`, `continuous` and `prismatic` joints clamp to `[lower, upper]` (or `[-pi, pi]`). Adjacent STL meshes (`../meshes/visual/*.stl` or `package://`) render shaded (decimated to at most 2500 triangles per mesh; GLB is not read).

## Planar forward kinematics and reachability

- **Kinematics Studio**: 4-link planar forward kinematics (`z = 0.20 m` base, link lengths `[0.25, 0.25, 0.15, 0.10] m`) and Euclidean reachability validation rejecting self-collision (`< 0.10 m`) and out-of-reach (`> 0.85 m`) targets.
- Built-in kinematic models cover `Yahboom-ROSMASTER-X3` (4-DOF), `CraftArm-6DOF` (6-DOF), `Saschibot-Mobile-P6` (14-DOF), `NoriRobotics A3` (16-DOF) and `Noetix Bumi` (21-DOF).

## 2D LiDAR Patrol Dojo & live USB YDLIDAR puck

- **Simulated floorplan (no hardware)**: run A* navigation and 72-ray synthetic LiDAR scans (`robotcraft-cli lidar-scan --x 2.5 --y 3.7 --rays 72`).
- **Live USB YDLIDAR puck (`robotcraft-lidar`)**: plug in a **YDLIDAR Tmini Plus** (ensure Silicon Labs CP210x COM port is installed in Device Manager - ignore Bluetooth COM ports), verify with `robotcraft-cli puck-status`, and switch **2D Dojo -> Scan source -> Live YDLIDAR puck (USB)**. No Python sidecar or second MCP server is needed. Full checklist: [docs/HARDWARE_ONBOARDING.md](../HARDWARE_ONBOARDING.md).
