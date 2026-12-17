# RobotCraft - Operator & Developer Help Guide

**Version:** `0.4.0`  
**Control Port Label:** `14116` (status identifier; RobotCraft does not bind a listening TCP socket on `14116`)  
**Architecture:** 4-crate Rust workspace (`robotcraft-core`, `robotcraft-hal`, `robotcraft-mcp`, `robotcraft-app`)  
**License:** MIT OR Apache-2.0  

---

## Get Started

**RobotCraft** is the robotics studio and cockpit in front of the `sandraschi` robotics MCP fleet. Rather than reimplementing hardware drivers inside the studio, RobotCraft sits in front of sibling fleet servers and unifies:

- **Live & Fixture Telemetry** across 8 robot platforms (`saschibot`, `nori_a3`, `noetix_bumi`, `loona_petbot`, `unitree_go2`, `yahboom_rover`, `craftarm_6dof`, `tello_class_aerial`).
- **URDF Link Posing** (`robotcraft-core::urdf`) for any URDF: pass a path, set `ROBOTCRAFT_NORI_URDF`, or choose one with File > Open URDF... (stored as the `nori_urdf` user setting).
- **Planar Forward Kinematics & Reachability Sphere** (`robotcraft-core::kinematics`).
- **IDEAI (Intent-Driven Embodied AI) Commitment Kernel** (`robotcraft-core::intent`): explicit, revisable, value-constrained commitments stored in `robotcraft.db`, with deterministic grounding checks, Layer 4 safety invariants, anti-thrashing revision caps, and atomic e-stop suspension.
- **Confirm-Gated Actuation & Simulation Bridges** (`robotcraft-hal::peers`) to `yahboom-mcp` (`:10892`), `loona-mcp` (`:11069`), `vla-mcp` (`:11024`), and `isaac-mcp` (`:11049`), plus a health probe of `open-drone-mcp` (`:11222`).

### 5-Step First-Run Tour

1. **Launch & Smoke Check:** Start the desktop studio with `.\start.ps1` (or `cargo run -p robotcraft-app -- --smoke` for a headless `Command::Status` check).
2. **Probe Fleet Peers:** Open the **Yahboom Deck** or **Fleet Status** workspace (or run `robotcraft-cli peers` / MCP `robot_peers`) to check reachability of `yahboom-mcp`, `vla-mcp`, and `isaac-mcp` without moving hardware.
3. **Select a Robot & Pose URDF:** Use the **Robots** menu to pick `NoriRobotics A3` or `Yahboom ROSMASTER`. In the 3D Viewport, drag joint sliders to re-pose Nori's URDF link frames, or inspect CAD/BOM plans in **CAD Plans & BOM**.
4. **Validate Kinematics & Dry-Run Teleop:** In **Kinematics Studio**, test planar forward kinematics and target reachability (`0.10 m` to `0.85 m`). In **Teleop Joystick** or **Yahboom Deck**, leave **Confirm** unchecked first to verify the `confirm_required` gate.
5. **Automate via CLI or MCP:** Run `robotcraft-cli --mcp` for stdio JSON-RPC `2026-07-28` integration with Cursor, Claude, Antigravity, or OpenCode, or press `Ctrl+J` in the studio to open the local-first AI Chat Dock.

### Optional Hardware: the YDLIDAR LiDAR Puck (Buy and Install)

RobotCraft needs **no hardware to install or run**: the 3D viewport, URDF posing, kinematics, IDEAI commitments, fleet fixtures, and the 2D LIDAR Patrol Dojo in **Simulated floorplan** mode all work without a single device attached. In that state it is a capable **visualizer**. It comes into its own once at least one real device is attached; the cheapest first step is a USB LiDAR puck, which RobotCraft drives directly through the bundled `robotcraft-lidar` crate (no Python, no second MCP server).

- **What to buy:** a **YDLIDAR Tmini Plus** (model 151, 230400 baud). This is the unit the direct driver was verified against. Other YDLIDAR SDK-protocol models (X2, X4, G1, G4, S2, S4, S2B, S4B) are expected to work (baud and packet width auto-detect) but are not yet tested on real hardware in RobotCraft.
- **Where to buy:** AliExpress or Amazon - search **"YDLIDAR Tmini Plus"** and prefer official YDLIDAR store listings. Budget sensor class, listings vary from roughly USD 30 to 80 depending on model and cable; prices change, check the listing at purchase time. The box carries the sensor head, a USB-to-UART adapter board (CP2102 on the tested unit) and a USB cable. It is bus powered; use a direct port or a powered hub.
- **Install on Windows:** plug the puck into USB. Open Device Manager -> Ports. You want **"Silicon Labs CP210x USB to UART Bridge (COMx)"**. If you see **"CP2102 USB to UART Bridge Controller"** with a warning triangle, the driver is missing: right-click -> Update driver, let Windows search (Windows Update optional drivers), or install the Silicon Labs CP210x driver from the Microsoft Update Catalog and run `pnputil /add-driver silabser.inf /install` elevated. Bluetooth COM ports are a false lead; the adapter is a USB port.
- **Verify:** `robotcraft-cli puck-status` prints `success: true`, port, model `TminiPlus`, firmware, hardware, serial, health `good`.
- **Use it:** 2D LIDAR Patrol Dojo -> **Scan source** -> **Live YDLIDAR puck (USB)**. The panel connects automatically, draws one frame per rotation (points, closest return, rpm), has **Reconnect**, and **Simulated floorplan** returns to the twin. CLI: `puck-status`, `puck-scan [--timeout-s 3]`, `puck-watch --zone doorway --angle-min 150 --angle-max 210 --timeout-s 30`. MCP: `lidar_status`, `lidar_scan`, `lidar_watch`.
- **No puck?** Simulated floorplan mode and `robotcraft-cli lidar-scan --x 2.5 --y 3.7 --rays 72` need no hardware. Full guide: [docs/HARDWARE_ONBOARDING.md](docs/HARDWARE_ONBOARDING.md).

---

## Functions

### Core Kinematics & URDF (`robotcraft-core`)

| Module / Function | Behavior & Exact Bounds |
|---|---|
| `urdf::load_urdf_file` / `pose_links` | Parses with `urdf-rs` and poses with `k` (`model3d.rs`): `revolute`, `continuous` and `prismatic` joints move, angles clamp to `[lower, upper]` (or `[-pi, pi]` for `continuous`/unbounded joints), and each link gets a position and an orientation quaternion. No built-in default path: with no path given it uses `ROBOTCRAFT_NORI_URDF`, then the `nori_urdf` user setting, else returns `not_configured: true`. STL meshes load (via `mesh-loader`) relative to the URDF folder or through `package://`, reduced to at most 2500 triangles each; an unreadable mesh is a warning and is left out. GLB is not read. |
| `KinematicsSolver::forward_kinematics` | Planar 4-link forward kinematics starting at base height `z = 0.20 m` with link lengths `[0.25, 0.25, 0.15, 0.10]` m. Joint 0 applies base yaw (`0.05 m` offset); joints 1..3 accumulate pitch in `(x, z)`. |
| `KinematicsSolver::validate_target_pose` | Evaluates Euclidean distance `d = sqrt(x^2 + y^2 + z^2)`. Rejects `d < 0.10 m` (self-collision zone) and `d > 0.85 m` (maximum arm reach). |
| Hardcoded Kinematic Models | `Yahboom-ROSMASTER-X3` (4-DOF), `CraftArm-6DOF` (6-DOF), `Saschibot-Mobile-P6` (14-DOF), `NoriRobotics A3` (16-DOF), and `Noetix Bumi` (21-DOF). |
| `Command::dispatch` | Single async command bus shared by `robotcraft-app`, `robotcraft-cli`, and `robotcraft-mcp`. |
| `robotcraft-lidar` (`protocol`, `device`, `zones`, `watch`) | Direct USB YDLIDAR over serial: CP210x/CH340 port discovery, baud probe (230400/115200/500000), A5 5A answer headers, AA 55 scan packets with XOR checksum and 2/3/4-byte node auto-detect, angle interpolation, ring-start CT rpm, scan, live frames, zone wedges (wrap, full circle) with 2-rotation debounced change detection, JSONL clip recording. Verified against a real Tmini Plus fixture (`tests/fixtures/tminiplus_capture.json`); ignored hardware smoke `cargo test -p robotcraft-lidar --test hardware_smoke -- --ignored`. No Python, no peer server. |
| `intent::dispatch_intent` | IDEAI Commitment Kernel (`proposed`, `committed`, `revising`, `suspended`, `blocked_by_value`, `satisfied`, `abandoned`). Evaluates Layer 4 value invariants (`NoFixtureIllusion`, `TeleopUnclaimed`, `RequireOperatorConfirm`, `MaxStepBudget`) before Layer 1/2 world assumptions (`DoorwayClearanceOk`, `PathReachable`, `BatteryAtLeast`, `PeerLive`). Persists commitments, evaluations, and causal revision timelines in `robotcraft.db`. |

### Understanding IDEAI (Educational Primer)

Unlike reward-maximizing policies or one-shot LLM prompt scripts, **IDEAI (Intent-Driven Embodied AI)** treats *intent* as an explicit, inspectable, revisable commitment to *why* the robot is acting:

1. **Purpose vs. Plan:** A *purpose* (e.g., *"Patrol Altbau hallway to balcony"*) stays stable while the *active plan* (the current A* route or step list) can be revised whenever an assumption breaks (e.g., a doorway narrows or a peer disconnects).
2. **Value Alignment Supremacy (Layer 4):** Safety and honesty invariants always override task completion. Attempting `hardware_move` on a `studio-fixture` robot transitions the commitment to `blocked_by_value`; an active `teleoperator-mcp` claim or global `EmergencyStop` immediately transitions active commitments to `suspended`.
3. **Anti-Thrashing Guard:** Each commitment enforces `max_revisions` (default `3`) so an LLM agent cannot loop infinitely against a broken physical world; hitting the cap suspends the commitment for human escalation.
4. **Full Guide:** See [docs/05_ideai_intent_commitments.md](docs/05_ideai_intent_commitments.md) for architecture diagrams, walkthroughs, and complete schema reference.

### Fleet HTTP Peers (`robotcraft-hal::peers`)

| Peer | Default URL | Env Override | Endpoints Called |
|---|---|---|---|
| `yahboom-mcp` | `http://127.0.0.1:10892` | `ROBOTCRAFT_YAHBOOM_URL` | `GET /api/v1/health`, `GET /api/v1/telemetry`, `POST /api/v1/control/tool`, `POST /api/v1/control/move`, `POST /api/v1/stop_all` |
| `vla-mcp` | `http://127.0.0.1:11024` | `ROBOTCRAFT_VLA_URL` | `GET /api/health`, `GET /api/v1/status`, `GET /api/v1/tools`, `GET /api/v1/fleet`, `GET /api/v1/dataset/episodes`, `POST /api/v1/control/{tool}` |
| `isaac-mcp` | `http://127.0.0.1:11049` | `ROBOTCRAFT_ISAAC_URL` | `GET /api/health`, `GET /api/scenes`, `POST /api/jobs/start` |
| `loona-mcp` | `http://127.0.0.1:11069` | `ROBOTCRAFT_LOONA_URL` | `GET /health`, `GET /api/status`, `POST /api/tools/{tool}/call` |
| `open-drone-mcp` | `http://127.0.0.1:11222` | `ROBOTCRAFT_OPEN_DRONE_URL` | `GET /api/health` |

Set any `ROBOTCRAFT_*_URL=off` (or empty string) to disable that peer immediately.

### Live Telemetry vs. Studio Fixtures

- **Live Telemetry:** Only `yahboom_rover` (aliases: `yahboom`, `raspbot`, `boomy`, `rosmaster`) queries `yahboom-mcp`. Responses are live **only** when `yahboom-mcp` returns `"status": "live"` (`"live": true`, `"source": "yahboom-mcp"`).
- **Studio Fixtures:** `saschibot`, `nori_a3`, `noetix_bumi`, `unitree_go2`, `craftarm_6dof`, and `yahboom_rover` when the bridge or server is offline return `"live": false` and `"source": "studio-fixture"`. A fixture carries a `FIXTURE-` id and the motor count only: no battery, `is_armed: false`, zero velocity, no timestamp.
- **AI Motion Workflows:** canned keyframes, returned with `"mode": "canned"` and `"executed": false`. Nothing is sent to a robot or simulator.

---

## Usage (GUI, CLI & MCP)

### In the window

- **Workspaces:** 3D View, 2D LIDAR Patrol Dojo (Simulated floorplan or Live YDLIDAR puck source), IDEAI Commitments, AI Motion Workflows, CAD Plans & BOM, Live Telemetry, Teleop Joystick, Kinematics Studio, Fleet Status, Yahboom Deck, and VLA Studio.
- **Keyboard Accelerators:**
  - `Ctrl+Shift+P` or `Ctrl+K` - Open **Command Palette**
  - `Ctrl+/` or `F1` - Open **Keyboard Shortcuts**
  - `Ctrl+J` - Toggle local-first **AI Chat Dock**
- **Headless Smoke Test:** `robotcraft.exe --smoke` runs `Command::Status` and exits without creating a window.

### On the command line

Every CLI subcommand prints JSON to stdout:

```powershell
robotcraft-cli status
robotcraft-cli robots
robotcraft-cli telemetry yahboom_rover
robotcraft-cli peers
robotcraft-cli teleop --robot yahboom_rover --x 0.2 --confirm
robotcraft-cli yahboom read_all
robotcraft-cli yahboom forward --confirm
robotcraft-cli fk 0.0 0.35 1.20 -0.45
robotcraft-cli urdf
robotcraft-cli vla
robotcraft-cli vla-call vla_wall infer_prepare --task-hint "drive to the doorway and stop" --target raspbot
robotcraft-cli isaac
robotcraft-cli isaac-start --scene lab --confirm
robotcraft-cli estop --reason "operator halt"
robotcraft-cli intent list
robotcraft-cli intent commit --robot saschibot --purpose "Patrol Altbau hallway to balcony"
robotcraft-cli intent evaluate <intent_id>
robotcraft-cli intent revise <intent_id> --rationale "Reroute around obstacle"
robotcraft-cli intent step <intent_id> --confirm
robotcraft-cli intent history <intent_id>
```

### For agents (MCP)

Stdout is 100% JSON-RPC; diagnostics go to stderr.

- **Tools (27):** `robot_status`, `peer_detail`, `peer_get`, `audit_log`, `saschibot_spec`, `sim_step`, `robot_list`, `robot_telemetry`, `robot_teleop`, `robot_estop`, `robot_peers`, `yahboom_call`, `loona_call`, `vla_snapshot`, `vla_call`, `urdf_pose`, `isaac_snapshot`, `isaac_start`, `floorplan_twin`, `simulate_lidar_scan`, `plan_patrol_path`, `check_doorway_clearance`, `lidar_status`, `lidar_scan`, `lidar_watch`, `robot_intent`, `robotcraft_skill_read`.
- **Notifications** (requests without an `id`, such as `notifications/initialized`) get no response, as JSON-RPC requires.
- **Resources:** `resources/list` and `resources/read` expose the bundled skills under `robotcraft://skills/<id>` (`text/markdown`).

---

## Tips & Tricks

- **Non-Destructive Dry Runs:** Omit `--confirm` (CLI) or pass `confirm: false` (MCP) on `robot_teleop`, `yahboom_call`, `vla_call` (`download`), or `isaac_start`. RobotCraft returns `confirm_required: true` with the exact parsed payload without contacting hardware or starting jobs.
- **Skip Offline Peer Delays:** Each HTTP peer call has a `400 ms` connect timeout. When working offline or only testing URDF/kinematics, set `ROBOTCRAFT_YAHBOOM_URL=off`, `ROBOTCRAFT_VLA_URL=off`, and `ROBOTCRAFT_ISAAC_URL=off`.
- **Custom URDF Testing:** Point `ROBOTCRAFT_NORI_URDF` to any valid URDF file (or choose it with File > Open URDF...) to inspect its link frames and joint limits in both `urdf_pose` and the 3D Viewport.
- **Fast Navigation:** Press `Ctrl+K` to jump to any workspace, probe peers, or open any Help Center tab without touching the mouse.
- **Headless check:** `robotcraft.exe --smoke` runs the status command and exits without a
  window; use it after every build.

---

## Common Pitfalls & Safety

1. **Actuator Tele-Op Confirm Gate:** `forward`, `backward`, `turn_left`, `turn_right`, `strafe_left`, `strafe_right`, and non-zero `TeleopTwist` commands for Yahboom **never** move hardware unless `confirm` is `true`.
2. **Emergency Stop Always Bypasses Confirm:** `robot_estop`, `robotcraft-cli estop`, the red **EMERGENCY STOP** button, `yahboom_call` with `stop`/`stop_all`, and a zero twist `(0, 0, 0)` immediately post `POST /api/v1/stop_all` to `yahboom-mcp` with no confirmation gate. `robot_estop` goes to every registry peer with an e-stop path (yahboom-mcp, open-drone-mcp, bumi-mcp, norirobotics-mcp, teleoperator-mcp) and reports `success: true` only when at least one acknowledged; check `acknowledged_by`. A drone is asked to **hover**, because cutting its motors would drop it. If it refuses (for example while returning home on its own), that is reported and nothing else is sent: land or cut power in open-drone-mcp.
3. **Teleoperator Claims:** while teleoperator-mcp reports a claim on Boomy, confirmed motion from RobotCraft is refused (`refused: claimed`, `claimed_by`).
4. **Audit Log:** every gated or stop command, including held ones, is written to `robotcraft.db` in the data dir (`robotcraft-cli audit`, MCP `audit_log`). `ROBOTCRAFT_DB` points it elsewhere.
3. **VLA Whitelist & Weight Downloads:** Only whitelisted `(tool, operation)` pairs are forwarded (`vla_wall`, `vla_xvla`, `vla_weights`, `vla_world_model`). `vla_training` and `vla_agentic_workflow` are rejected locally. `vla_weights` `download` requires `confirm: true` (sends `X-VLA-Confirm: 1`).
4. **Joint Limits & Reachability Sphere:** URDF sliders clamp values to `[lower, upper]` (or `[-pi, pi]`). Target coordinates outside `0.10 m <= d <= 0.85 m` fail `validate_target_pose` to prevent self-collision or over-extension.
5. **Peer Timeouts & Fixture Confusion:** `ureq` uses `400 ms` connect and `1500 ms` read timeouts. Always check `"live": true` and `"source": "yahboom-mcp"` before assuming telemetry comes from physical hardware; `"source": "studio-fixture"` is simulated fallback data.
6. **Port `14116`:** `CONTROL_PORT = 14116` is a status label only-do not expect a REST server listening on `localhost:14116`.

---

## Planned Extensions

Tracked in [TIERED_PLAN.md](docs/TIERED_PLAN.md):

- Numerical Inverse Kinematics (IK) solver and RRT* collision-free path planning with velocity limits (replacing canned AI workflow keyframes).
- Native Gazebo and MuJoCo simulation bridges (beyond `isaac-mcp` health/scene/start and the confirmed `sim_step` runs: Saschibot standing, a Go2-class robot dog walking).
- GLB meshes (STL renders since Phase 3.5) and `web/three_viewer.html` URDF loading.
- Full 8-menu Storytold Craft bar (`File`, `Edit`, `View`, `Insert`, `Modify`, `Commands`, `Window`, `Help`) across all workspaces. (Built on main since 0.3.0; Pattern 2 viewport navigation is still partial.)
- Data-driven peer registry for the whole robotics fleet, persistent audit log, MuJoCo step, Boomy hardware-in-the-loop check: see [the overhaul plan](docs/plans/ROBOTCRAFT_OVERHAUL_PLAN_2026-12-07.md).
- Workspace-wide `#![forbid(unsafe_code)]` attribute and Tofu Guard font-coverage verification.

---

## Other Crafts

| Sibling App / Repo | Role & Handoff | Boundary |
|---|---|---|
| `yahboom-mcp` (`:10892`) | Owns physical Raspbot / ROSMASTER X3 serial/ROS bridge, telemetry, and `stop_all`. | RobotCraft sends HTTP control/stop; never talks to serial directly. |
| `open-drone-mcp` (`:11222`) | Aerial MCP: Tello UDP, Crazyflie, MAVLink; safety harness + cognitive aerial docs (no ROS on thin drones). | RobotCraft probes `/api/health`; flight via MCP tools, not direct UDP. Set `ROBOTCRAFT_OPEN_DRONE_URL` or `off`. |
| `vla-mcp` (`:11024`) | Owns Wall-OSS, X-VLA, weight catalog, and dataset episodes. | RobotCraft reads snapshots & whitelisted prepare/download calls only. |
| `isaac-mcp` (`:11049`) | Owns Isaac Sim health, scene catalog, and headless job execution. | RobotCraft probes scenes and starts confirmed jobs; not a live 3D twin. |
| `norirobotics-mcp` | Provides Nori A3 `nori.expanded.urdf`, STEP/STL printables, and GLB assets. | Read-only URDF consumption via `ROBOTCRAFT_NORI_URDF` or the `nori_urdf` setting. |
| `rust-saschirob-mcp` | Archived 2026-12-04. Provided Saschibot P6 DXF/SVG/STL fabrication plans. | Referenced in `GetRobotCadPlan` metadata until the assets are copied into robotcraft. |
| `databasecraft` | Provides `databasecraft-store` (git dependency pinned to a commit). | Holds the audit log and peer state history in `robotcraft.db`. |
| Other robotics servers | robotics-mcp, ros-mcp, gazebo-mcp, mujoco-mcp, unitree-mcp, bumi-mcp, norirobotics-mcp, limx-robotics-mcp, teleoperator-mcp, lidar-mcp. | In the peer registry (`peers.toml`): health, whitelisted reads, e-stop where they have one. Fleet workspace, `robotcraft-cli peers`, MCP `peer_detail`. |
| `cadcraft` / `celcraft` | Sibling Storytold Craft workstations (CAD fabrication / 2D cel animation). | Share the Craft Menu Bar, Help Center, and CLI/MCP `--smoke` standard. |

---

## References & Bibliography

1. **Zheng, N., et al. (2026).** *Intent-driven embodied artificial intelligence.* National Science Review, Vol. 13, Issue 21, `nwag476`. DOI: `10.1093/nsr/nwag476`.
2. **Bratman, M. E. (1987).** *Intention, Plans, and Practical Reason.* Harvard University Press (reprinted CSLI Publications, 1999).
3. **Cohen, P. R., & Levesque, H. J. (1990).** *Intention is choice with commitment.* Artificial Intelligence, 42(2-3), 213-261. DOI: `10.1016/0004-3702(90)90055-5`.
4. **Rao, A. S., & Georgeff, M. P. (1995).** *BDI Agents: From Theory to Practice.* Proceedings of ICMAS-95, pp. 312-319.
5. **EmbodiedIntentBench.** *Benchmarking Intent-Driven Runtime Adaptation for Mobile Robotic Missions.* `https://github.com/rajatbh21/EmbodiedIntentBench-artifact`.
6. **IntentVLA (EMNLP).** *Short-Horizon Intent Modeling for Aliased Robot Manipulation.* `https://github.com/ZGC-EmbodyAI/IntentVLA`.
7. **REAL (ECCV).** *Exploratory, Communicative, and Deployable Vision-Driven Embodied Agents.* `https://github.com/Sage-PhysicalAI/REAL`.
8. **ROS2-BDI.** *A BDI Multi-Agent Framework for ROS 2.* `https://github.com/devis12/ROS2-BDI`.
9. **ROS2-BDI-ONLINE (RTI-BDI).** *Continual Temporal Planning and Projected-State Commitment Tracking for ROS 2.* `https://github.com/RTI-BDI/ROS2-BDI-ONLINE`.
10. **PlanSys2.** *ROS 2 Planning System.* `https://github.com/PlanSys2/ros2_planning_system`.
