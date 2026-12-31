# Getting started

RobotCraft runs with zero hardware attached (3D URDF viewport, kinematics, IDEAI commitments, studio fixtures and the simulated 2D LiDAR Dojo), and connects seamlessly to USB YDLIDAR pucks and live fleet servers when ready.

## Install RobotCraft

- **Windows installer (recommended)**: download the per-user `setup.exe` from GitHub Releases (no administrator rights needed).
- **Scripted install from a checkout (Windows)**: run `scripts/install-craft.ps1` (add `-RegisterClients` for IDE MCP wiring or `-Mcpb` for Claude Desktop).

## 5-minute first-run tour

1. **Launch**: start `robotcraft` (or `.\start.ps1`; run `robotcraft.exe --smoke` for a headless status check).
2. **Probe fleet peers**: open **Fleet Status** or **Yahboom Deck** (or run `robotcraft-cli peers`) to inspect reachability of `yahboom-mcp`, `vla-mcp`, `isaac-mcp`, `loona-mcp` and `open-drone-mcp` without moving hardware.
3. **Pose a robot in 3D**: pick a robot in the **Robots** menu (or choose **File -> Open URDF...**) and drag joint sliders in the 3D Viewport.
4. **Test kinematics & confirm gate**: check target reachability (`0.10 m` to `0.85 m`) in **Kinematics Studio**, then try a move in **Teleop Joystick** with **Confirm** unchecked to verify that `confirm_required` blocks unconfirmed motion.
5. **Open Help or Chat**: press `Ctrl+K` for the Command Palette, `F1` for Keyboard Shortcuts or `Ctrl+J` for the local-first AI Chat Dock.
