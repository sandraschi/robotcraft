# RobotCraft - Product Requirements Document (PRD)

**Document Identifier:** `CRAFT-PRD-2026-ROBOT-001`  
**Version:** 1.3.0  
**Status:** Active  
**App version:** 0.4.0 (pre-release; last release v0.3.0)  
**Domain:** Embodied Intelligence, Kinematics, URDF/SDF Robotics Studio  
**Standard Port:** 14116  
**Parent Standard:** [`RUST_ARTCRAFT_STANDARD.md`](../../mcp-central-docs/standards/RUST_ARTCRAFT_STANDARD.md)  
**Menu Bar Standard:** [`CRAFT_MENU_BAR_STANDARD.md`](../../mcp-central-docs/standards/rust-artcraft/CRAFT_MENU_BAR_STANDARD.md)  

---

## 1. Executive Summary & Problem Statement

Robotics development currently suffers from extreme fragmentation: kinematics tools, ROS topic bridges, physics simulators (Gazebo, MuJoCo, Isaac Sim), and hardware drivers (Unitree quadrupeds, Yahboom rovers, LimX bipeds, 6-DOF arms) operate as detached silos.

**The RobotCraft Solution (current main, after the 0.3.0 release):**
RobotCraft is the workstation in front of the fleet, not a second driver for every robot.
- Command bus for CLI, stdio MCP, and the egui studio.
- HTTP peers: `yahboom-mcp` (`:10892`), `vla-mcp` (`:11024`), `isaac-mcp` (`:11049`), `loona-mcp` (`:11069`), `open-drone-mcp` (`:11222`, health probe only).
- Confirm gate before Yahboom motion, active Loona TX, a VLA weight download, and an Isaac job start.
- Nori URDF loaded from disk: `ROBOTCRAFT_NORI_URDF`, else the `nori_urdf` user setting (File > Open URDF...). No built-in path. The 3D view and joint sliders use that pose. Its STL meshes are loaded from beside the URDF and drawn shaded (Phase 3.5).
- 2D LIDAR floorplan patrol dojo (`dojo2d.rs`): simulated ray-cast, A* patrol path, doorway clearance.
- IDEAI (Intent-Driven Embodied AI) Commitment Kernel (`crates/robotcraft-core/src/intent/`): explicit, revisable, value-constrained commitments stored in `robotcraft.db`, exposed via CLI (`intent ...`), MCP (`robot_intent`, 24th tool), and the egui **IDEAI Commitments** workspace.
- 8-menu craft bar, Help center with bundled skills, `Ctrl+J` chat dock, `Ctrl+Wheel` zoom.
- Next: data-driven peer registry for the whole robotics fleet. See [docs/plans/ROBOTCRAFT_OVERHAUL_PLAN_2026-12-07.md](plans/ROBOTCRAFT_OVERHAUL_PLAN_2026-12-07.md).
- VLA studio lists dataset episodes and marks rows whose source matches the selected robot.
- Studio fixtures for Saschibot, Bumi, Unitree, CraftArm, and for Nori when the URDF file is missing. Fixtures are labeled `studio-fixture`.

Numerical IK, RRT*, Gazebo, and MuJoCo are not in this build. Isaac is a probe plus a confirmed job start, not a rendered twin.

---

## 2. Core Functional Requirements

1. **Kinematics (`robotcraft-core`):**
   - URDF file loader in `urdf.rs`. Default file is the Nori expanded URDF. Link frames come from joint origins plus the slider angles.
   - Hardcoded joint tables remain for CraftArm, Saschibot, Bumi, and the Yahboom rover.
   - Planar forward kinematics and a reach sphere (`0.10 m` to `0.85 m`) remain for the kinematics studio.
   - Numerical IK and RRT* are not implemented.
2. **Peers (`robotcraft-hal::peers`):**
   - `yahboom-mcp` health, telemetry, tool, move, and stop.
   - `vla-mcp` status, tool list, fleet bridge, episode list, and the whitelist in the README.
   - `isaac-mcp` health, scene list, and `POST /api/jobs/start`.
   - `loona-mcp` health, status, and tool calls (active TX confirm-gated). `open-drone-mcp` health probe.
   - `ROBOTCRAFT_YAHBOOM_URL`, `ROBOTCRAFT_VLA_URL`, `ROBOTCRAFT_ISAAC_URL`, `ROBOTCRAFT_LOONA_URL`, `ROBOTCRAFT_OPEN_DRONE_URL`, `ROBOTCRAFT_NORI_URDF`. `off` disables a peer.
3. **Safety fences:**
   - Yahboom motion verbs, VLA `download`, and Isaac job start require `confirm`.
   - Stop, zero twist, and e-stop may post `POST /api/v1/stop_all` with no confirm flag.
   - Tests cover the hold paths. The Nori URDF file test is `#[ignore]` and needs `ROBOTCRAFT_NORI_URDF`; the dispatch test poses a bundled fixture URDF. Peer hold tests do not call the servers.
   - E-stop reports success only when a peer acknowledged it. Fixtures and canned workflows never claim a measured state or an executed motion.
4. **Command bus:**
   - CLI, MCP `tools/call`, and the studio go through `robotcraft_core::dispatch`.
5. **IDEAI Commitment Kernel (`robotcraft-core::intent`):**
   - **Organizing principle:** Explicit, revisable, value-constrained commitments (`IntentCommitment`) rather than static prompt scripts or opaque reward maximization (following Zheng et al., *National Science Review* `doi:10.1093/nsr/nwag476`, and Bratman/Rao-Georgeff BDI semantics).
   - **Persistence:** `intent_commitments`, `intent_revisions`, and `intent_evaluations` tables in `robotcraft.db` alongside `audit_log`. Mutating intent operations (`commit`, `revise`, `step`, `suspend`, `abandon`) are also audited in `audit_log`.
   - **Layer 4 Value Alignment supremacy:** `NoFixtureIllusion` (vetoes `hardware_move` on `studio-fixture` robots), `TeleopUnclaimed` (suspends on active `teleoperator-mcp` claim), `RequireOperatorConfirm` (holds `hardware_move` and `sim_step` until `confirm: true`), `MaxStepBudget`, anti-thrashing `max_revisions` cap, and atomic e-stop suspension of all active commitments (`suspended_intents`).
   - **Layer 1/2 Semantic Grounding & Revision:** Deterministic checks against `dojo2d` doorway clearances and A* reachability, battery floor, and peer liveness; external LLM/VLM agents perform semantic replanning over the `robot_intent` MCP portmanteau tool while `robotcraft-core` enforces safety invariants in Rust.
   - **Scope boundary:** Local VLA/VLM weights stay in `vla-mcp` or external MCP clients; 100 Hz closed-loop control stays in hardware/sim peers; unconfirmed physical actuation remains a hard non-goal. See [docs/05_ideai_intent_commitments.md](05_ideai_intent_commitments.md) for the full specification and bibliography.

---

## 3. UI/UX Architecture & Menu Bar Standard

In accordance with [`CRAFT_MENU_BAR_STANDARD.md`](../../mcp-central-docs/standards/rust-artcraft/CRAFT_MENU_BAR_STANDARD.md):
- **Pattern 2 (Viewport-Centric Robotics Workstation):** Persistent 3D robot model viewport (wgpu / egui) with joint angle sliders, trajectory visualizers, and sensor telemetry monitors. Top quick button row acts as accelerators into the `View` menu. To add a new robot actuator or sensor view:
  1. Register a visibility toggle in the `View` or `Window` menu.
  2. Add an entry in the sidebar Robot / Kinematics toolbox.
  3. Wire the action directly into the universal `Command::dispatch` bus.
- **Target menu bar (not shipped).** The list below is the craft standard. The running app uses the shorter bar described at the end of this section.
- **Top Menu Bar Hierarchy:**
  - `File`: New Scene (`Ctrl+N`), Open URDF / SDF Robot (`Ctrl+O`), Open Recent ▸, Save Configuration (`Ctrl+S`), Export Trajectory (`Ctrl+E`), Close (`Ctrl+W`), Quit (`Ctrl+Q`).
  - `Edit`: Undo (`Ctrl+Z`), Redo (`Ctrl+Y`), Cut, Copy, Paste, Select All, Preferences (`Ctrl+,`).
  - `View`: 3D Robot Viewport, Joint Angle HUD, Kinematics Hierarchy, Sensor Telemetry, Simulator Bridge Status, Theme (`Dark`/`Light`).
  - `Insert`: Add Robot Link, Add Joint Constraint, Insert Obstacle / Payload, Add Goal Waypoint.
  - `Modify`: Adjust Joint Angles, Tune PID Controllers, Set Velocity Ceilings, Update Home Position.
  - `Commands`: Solve Inverse Kinematics, Plan Collision-Free Path, Step Simulation, Probe Hardware Adapters, Emergency Stop (`Space`).
  - `Window`: Reset Layout, 3D Viewport, Joint Control Drawer, Telemetry Terminal.
  - `Help` (Mandatory 5-Dialog Suite): `Command Palette...` (`Ctrl+K`), `Keyboard Shortcuts...` (`F1`), `Project Files & Docs...`, `Licenses & Notices...`, `About RobotCraft`.
- **Shipped chrome (0.3.0 release):** File, Robots, View, Security, Help (About only). Sidebar workspaces include the 3D viewport, telemetry, teleop, kinematics, fleet list, Yahboom deck, and VLA studio. Nori in the viewport is the URDF pose, with joint sliders under the view. The fleet page probes Isaac.
- **Chrome on main since 0.3.0:** the 8-menu bar (`File`, `Edit`, `View`, `Insert`, `Modify`, `Commands`, `Window`, `Help`) and the Help center (command palette, shortcuts, docs, licenses, About, bundled skills) are built. File has Open URDF.... The 2D LIDAR patrol dojo is its own workspace. Pattern 2 viewport-centric navigation is still partial.
- **Behavioral Mechanics:** Dark theme by default. `--smoke` on the desktop binary runs `Command::Status` and exits without a window. The 3D viewport is a local drawing.

---

## 4. Operator notes

See the README for CLI verbs, MCP tool names, and the confirm rules. A green telemetry card is live only when `source` is `yahboom-mcp` and `live` is true. `14116` is a status label. The process does not listen on it.
