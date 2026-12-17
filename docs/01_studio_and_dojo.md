# Robotics Studio, Local 3D Viewport & 2D LIDAR Patrol Dojo

RobotCraft is a local-first Rust embodied-intelligence workstation (`robotcraft-app`, `robotcraft-core`, `robotcraft-hal`, `robotcraft-mcp`) unifying telemetry, kinematics, URDF posing, and patrol simulation.

![RobotCraft Studio](screenshots/01_robotcraft_studio.png)

## Desktop Studio Workspaces

- **8-Menu Craft Bar & UX**: Universal menu bar, `Ctrl+Wheel` zoom / `Ctrl+0` reset, Help Center (`F1`) with 3 bundled skills, and local AI Chat Dock (`Ctrl+J`).
- **Local 3D Viewport**: Interactive local rendering for Saschibot, Nori A3, Noetix Bumi, KEYi Loona (`KY004`), and Yahboom rovers.
- **2D Vienna Altbau LIDAR Patrol Dojo (`dojo2d.rs`)**: Simulated 72-ray LIDAR scans (`simulate_lidar_scan`), A* patrol path planning (`plan_patrol_path`), and doorway clearance analysis (`check_doorway_clearance`).
- **2D Dojo scan source**: **Simulated floorplan (no hardware)** or **Live YDLIDAR puck (USB)**. Live mode uses the in-process `robotcraft-lidar` crate (no Python, no peer server): one frame per rotation, points, closest return, rpm, Reconnect, and a pointer to [HARDWARE_ONBOARDING.md](HARDWARE_ONBOARDING.md) when no puck is found. CLI: `puck-status`, `puck-scan`, `puck-watch`; MCP: `lidar_status`, `lidar_scan`, `lidar_watch`. The `lidar-mcp` peer remains optional for its web console.
- **Yahboom Deck & VLA Studio**: Dedicated live operator panels for rover motion and Vision-Language-Action model workflows.
