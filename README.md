# RobotCraft

**Look at robots, pose them, and scan the room.** Load URDF models in 3D, move their joints, try a LiDAR patrol in simulation, or plug in a USB YDLIDAR for live scans. It runs without any hardware.

**[Download for Windows](https://github.com/sandraschi/robotcraft/releases/latest)** (free, open source, no account; the `setup.exe` needs no admin rights)

![RobotCraft 3D view with a wheeled two-arm robot model on a grid, joint sliders below](docs/screenshots/01_robotcraft_studio.png)

*The built-in Saschibot model, v0.5.0. A local 3D view, not a live robot.*

![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)
![Rust 1.90+](https://img.shields.io/badge/rust-1.90%2B-orange?logo=rust)
![MCP stdio](https://img.shields.io/badge/MCP-stdio-purple)
![ArtCraft harness](https://img.shields.io/badge/ArtCraft-harness-green)

**RobotCraft** is the robotics studio and cockpit in front of the sandraschi robotics MCP fleet: it shows peer telemetry, poses URDF models, runs planar forward kinematics and a 2D LIDAR patrol dojo, and sends confirm-gated tele-op to the fleet servers that own the hardware. It is not a second driver for every robot. One deliberate exception: a USB **YDLIDAR LiDAR puck** is read directly by the bundled `robotcraft-lidar` crate (real USB serial in Rust), so live LiDAR works on a fresh install with no Python sidecar and no second MCP server; `lidar-mcp` stays optional for its web console. Inverse kinematics and a Gazebo bridge are planned, not built; MuJoCo runs through the confirm-gated `sim_step` (see the feature matrix below).

> **User Guide & Owner's Manual**: Start with the task-oriented [**User Guide**](docs/guide/index.md), or download the offline [**EPUB 3 e-book**](https://github.com/sandraschi/robotcraft/releases/download/v0.5.0/robotcraft-manual-v0.5.0.epub) (Apple Books, Kindle, Kobo, Calibre) or [**Print-Ready A5 PDF**](https://github.com/sandraschi/robotcraft/releases/download/v0.5.0/robotcraft-manual-v0.5.0.pdf) ([source files](docs/booklet/)).
>
> **Sub-Guides**: [Studio & LIDAR Dojo](docs/01_studio_and_dojo.md) · [Fleet Peers & Confirm Gates](docs/02_fleet_peers_and_confirm.md) · [URDF & Kinematics](docs/03_urdf_and_kinematics.md) · [CLI & 24-Tool MCP](docs/04_cli_and_mcp.md) · [IDEAI Intent Commitments](docs/05_ideai_intent_commitments.md)

## Install

From a local checkout (Windows):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-craft.ps1
```

Installs the Windows app and the CLI (Start Menu shortcut, CLI on the user PATH). `-RegisterClients` also registers the MCP exe with the IDEs that are installed. `-Clients cursor,claude-desktop` limits that list. `-Mcpb` installs the Claude Desktop extension bundle.

### Optional hardware: the LiDAR puck

RobotCraft runs with no hardware at all (Simulated floorplan Dojo, URDF, kinematics, fixtures): in that state it is a capable visualizer. It comes into its own once at least one real device is attached. The cheapest first step is a USB **YDLIDAR Tmini Plus** puck (AliExpress/Amazon, budget sensor class). Plug it in, install the Silicon Labs CP210x driver if Device Manager shows a warning triangle and no COM port, then 2D Dojo -> **Scan source** -> **Live YDLIDAR puck (USB)**. No Python or second server is needed. Buying and install checklist: [docs/HARDWARE_ONBOARDING.md](docs/HARDWARE_ONBOARDING.md).

## Architecture

Version **0.4.0** (pre-release; the last published release is v0.3.0). Five crates. The studio does not bind port 14116; that number is a control id in status JSON. Live robot hardware and policies stay in the peer servers; the USB YDLIDAR puck is the one sensor read directly in-process.

| Crate | Role |
|---|---|
| `robotcraft-hal` | HTTP peers. Yahboom on `:10892`, Loona on `:11069`, VLA on `:11024`, Isaac on `:11049`, open-drone on `:11222`. Fixture telemetry for robots with no peer. No ROS, serial or UDP transport, by design (USB YDLIDAR sensors live in `robotcraft-lidar`, not the HAL). |
| `robotcraft-lidar` | Direct USB YDLIDAR driver: CP210x/CH340 port discovery, baud probe, A5 5A answer headers, AA 55 scan packets with XOR checksum and node-width auto-detect, scan, live rotation frames, zone wedges + watch, JSONL clip recording. Verified against a captured Tmini Plus fixture and a hardware smoke test. |
| `robotcraft-core` | `Command::dispatch`. URDF loading and posing on `urdf-rs` + `k` with STL meshes (`model3d.rs`), 2D Vienna Altbau LIDAR/A* patrol dojo (`dojo2d.rs`), direct LiDAR commands (`lidar.rs`), IDEAI explicit commitment kernel (`intent/`), planar forward kinematics, reachability sphere. |
| `robotcraft-mcp` | Stdio MCP `2026-07-28` (27 tools) and `robotcraft-cli`. |
| `robotcraft-app` | egui studio: 8-menu craft bar, local 3D viewport, 2D LIDAR Patrol Dojo, IDEAI Commitments studio, Yahboom deck, VLA studio, Help center & AI chat dock. |

`web/three_viewer.html` is a separate browser viewport. It does not call the peers.

The `lidar-mcp` peer in the registry stays optional: it serves its own web console and recorded sessions. Live LiDAR in RobotCraft uses the in-process `robotcraft-lidar` driver (Dojo **Live YDLIDAR puck** source, CLI `puck-status`/`puck-scan`/`puck-watch`, MCP `lidar_status`/`lidar_scan`/`lidar_watch`).

## Fleet peers

| Peer | Default | What RobotCraft calls |
|---|---|---|
| `yahboom-mcp` | `http://127.0.0.1:10892` | `GET /api/v1/health`, `GET /api/v1/telemetry`, `POST /api/v1/control/tool`, `POST /api/v1/control/move`, `POST /api/v1/stop_all` |
| `vla-mcp` | `http://127.0.0.1:11024` | `GET /api/health`, `GET /api/v1/status`, `GET /api/v1/tools`, `GET /api/v1/fleet`, `GET /api/v1/dataset/episodes`, `POST /api/v1/control/{tool}` |
| `isaac-mcp` | `http://127.0.0.1:11049` | `GET /api/health`, `GET /api/scenes`, `POST /api/jobs/start` (confirm) |
| `loona-mcp` | `http://127.0.0.1:11069` | `GET /health`, `GET /api/status`, `POST /api/tools/{tool}/call` |
| `open-drone-mcp` | `http://127.0.0.1:11222` | `GET /api/health`, whitelisted reads, `POST /api/flight` with `hover` (stop only; no other flight commands, and never the motor cut) |

These five have typed adapters. Ten more servers are in the registry (`crates/robotcraft-hal/peers.toml`) with health, whitelisted reads and, where they have one, e-stop: robotics-mcp `:11199`, ros-mcp `:11050`, gazebo-mcp `:10991`, mujoco-mcp `:11046`, unitree-mcp `:11052`, bumi-mcp `:10774`, norirobotics-mcp `:11970`, limx-robotics-mcp `:11044`, teleoperator-mcp `:10901`, lidar-mcp `:11228`. A user `peers.toml` (config dir, or `ROBOTCRAFT_PEERS_FILE`) replaces, adds or hides entries; `ROBOTCRAFT_<ID>_URL` overrides one base URL.

Disable a peer with `ROBOTCRAFT_YAHBOOM_URL=off`, `ROBOTCRAFT_VLA_URL=off`, `ROBOTCRAFT_ISAAC_URL=off`, `ROBOTCRAFT_LOONA_URL=off`, or `ROBOTCRAFT_OPEN_DRONE_URL=off`. Any other value replaces the base URL (no trailing slash required).

## Nori URDF

`urdf` with no `--path` loads `ROBOTCRAFT_NORI_URDF`, else the `nori_urdf` user setting (studio: File > Open URDF..., stored in `settings.toml` in the platform config dir). There is no built-in default path; with neither set the call returns `not_configured: true`. The Nori A3 file is `models/nori_description/urdf/nori.expanded.urdf` in the norirobotics-mcp repo. The studio draws those link frames when Nori is selected. Joint sliders re-pose the loaded model. The STL meshes next to the URDF (`../meshes/visual/*.stl`) load and draw shaded; a mesh that cannot be read is listed as a warning and left out.

**Confirm.** `forward`, `backward`, `turn_left`, `turn_right`, `strafe_left`, and `strafe_right` return `confirm_required` and do not post until `confirm` is true. A zero twist and `stop` / `stop_all` / e-stop post `stop_all` without that flag. VLA `download` is the only weight call that sends `X-VLA-Confirm: 1`, and only when `confirm` is true. `vla_training` and `vla_agentic_workflow` are rejected. Isaac `POST /api/jobs/start` also requires `confirm`.

**Fixtures.** Saschibot, Nori A3, Bumi, Unitree, and CraftArm telemetry is `source: studio-fixture`. A fixture describes the robot's shape only: `FIXTURE-` id, motor count, no battery, `is_armed: false`, zero velocity, no timestamp. The AI motion workflows return canned keyframes with `mode: canned` and `executed: false`; nothing is sent to a robot or simulator. E-stop reports `success: true` only when a peer acknowledged the stop. Yahboom telemetry is live only when `yahboom-mcp` returns `status: live`. If the server is up and the robot bridge is down, the response keeps the fixture body, sets `live: false`, and copies the server's note (for example "Robot bridge disconnected").

Allowed VLA calls: `vla_wall` `health` / `infer_prepare` / `list_tasks`; `vla_xvla` `health` / `list_targets` / `infer_prepare` / `peft_config_template`; `vla_weights` `list_models` / `local_status` / `download`; `vla_world_model` `health`.

## CLI

From `start.ps1 -Cli`, or `cargo run -p robotcraft-mcp --`:

```text
status
robots
telemetry yahboom_rover
teleop --robot yahboom_rover --x 0.2 --confirm
peers
peer mujoco
peer-get ros topics
audit --limit 20
saschibot-spec lift
sim-step --seconds 2 --confirm
sim-step --robot unitree_go2 --seconds 6 --confirm
hil-boomy
yahboom read_all
yahboom forward --confirm
loona loona_probe scan_lan
loona loona_protocol send_binary_frame --host 192.168.1.50 --payload-hex "ff 00 00 00 00 00 00 00 01 7f" --confirm
vla
vla-call vla_wall infer_prepare --task-hint "drive to the doorway and stop" --target raspbot
urdf
floorplan
lidar-scan --x 2.5 --y 3.7 --rays 72
plan-patrol --robot saschibot --start-x 1.5 --start-y 3.7 --goal-x 8.0 --goal-y 3.2
doorways --robot saschibot
isaac
isaac-start --scene lab --confirm
estop --reason "operator halt"
intent list
intent commit --robot saschibot --purpose "Patrol Altbau hallway to balcony"
intent evaluate <intent_id>
intent revise <intent_id> --rationale "Hallway obstacle; rerouting"
intent step <intent_id> [--confirm]
intent history <intent_id>
--mcp
```

## MCP tools

`robot_status`, `peer_detail`, `peer_get`, `audit_log`, `saschibot_spec`, `sim_step`, `robot_list`, `robot_telemetry`, `robot_teleop` (`robot_id`, `confirm`), `robot_estop`, `robot_peers`, `yahboom_call`, `loona_call`, `vla_snapshot`, `vla_call`, `urdf_pose`, `isaac_snapshot`, `isaac_start`, `floorplan_twin`, `simulate_lidar_scan`, `plan_patrol_path`, `check_doorway_clearance`, `robot_intent`, `robotcraft_skill_read`.

## IDEAI (Intent-Driven Embodied AI)

RobotCraft includes an **IDEAI Commitment Kernel** (`crates/robotcraft-core/src/intent/`) that shifts embodied orchestration from static prompt scripts or opaque reward functions to **explicit, revisable, value-constrained commitments** persisted in `robotcraft.db`.

- **Four-layer split:** Layer 1 (Semantic Grounding via `robotcraft-hal` + `dojo2d`), Layer 2 (Concept/World Model via `dojo2d` + `vla-mcp` + external LLM agents over MCP), Layer 3 (Intent Modeling state machine: `proposed -> committed -> revising / suspended / blocked_by_value -> satisfied / abandoned`), Layer 4 (Value Alignment invariants: `NoFixtureIllusion`, `TeleopUnclaimed`, `RequireOperatorConfirm`, `MaxStepBudget`, anti-thrashing `max_revisions`, and atomic e-stop suspension of all active commitments).
- **Full educational guide & bibliography:** [docs/05_ideai_intent_commitments.md](docs/05_ideai_intent_commitments.md) (Zheng et al. *National Science Review* `doi:10.1093/nsr/nwag476`, Bratman 1987, Cohen & Levesque 1990, Rao & Georgeff 1995, `EmbodiedIntentBench`, `IntentVLA`, `REAL`, `ROS2-BDI`, `PlanSys2`).

## Studio

`start.ps1` builds and opens the egui window with the 8-menu Craft bar, `Ctrl+Wheel` zoom / `Ctrl+0` reset, Help center (`F1`), and AI chat dock (`Ctrl+J`). Workspaces include the local 3D viewport (Saschibot, Nori A3, Noetix Bumi, KEYi Loona `KY004`, Yahboom), **2D LIDAR Floorplan Patrol Dojo**, **Yahboom deck**, and **VLA studio**. The 3D view is a local drawing, not a live twin.

## Feature matrix

| Feature | State | Notes |
|---|---|---|
| Command bus shared by CLI, MCP and studio | Implemented | `robotcraft_core::dispatch` |
| Yahboom (Boomy) telemetry, confirm-gated motion, stop | Implemented | live only when yahboom-mcp reports `status: live`; never run against hardware in CI |
| Loona, VLA, Isaac peers | Implemented | probe and whitelisted calls; Isaac is a confirmed job start, not a twin |
| open-drone peer | Partial | health, reads, stop as a hover; no other flight commands |
| E-stop | Implemented | sent to every registry peer with an e-stop path (yahboom, open-drone, bumi, nori, teleoperator); success only with an acknowledgement. A drone is asked to hover; its motors are never cut from here |
| Data-driven peer registry for the whole fleet | Implemented | 15 servers in `crates/robotcraft-hal/peers.toml`; states disabled, offline, up, degraded, simulated, live; health shapes for 13 read from source, not yet checked live |
| Fleet workspace (egui), `peers` / `peer` / `peer-get` (CLI), `peer_detail` / `peer_get` (MCP) | Implemented | reads are a whitelist of GETs; no generic POST |
| Teleoperator claim gate | Implemented | Boomy motion refused while teleoperator-mcp reports a claim |
| Persistent audit log | Implemented | `robotcraft.db` in the data dir; every gated or stop command, held ones too; peer state changes (30 days) |
| IDEAI Intent Commitment Kernel (core, CLI, MCP `robot_intent`, Studio panel) | Implemented | explicit revisable commitments in `robotcraft.db`, Layer 4 value invariants (`NoFixtureIllusion`, `TeleopUnclaimed`, `RequireOperatorConfirm`, `MaxStepBudget`), anti-thrashing cap, atomic e-stop suspension; see [docs/05_ideai_intent_commitments.md](docs/05_ideai_intent_commitments.md) |
| URDF loading and link posing | Implemented | any URDF by path; `urdf-rs` + `k`, positions and orientations |
| Saschibot URDF (built in) with telescoping mast, CAD plan on ingested assets, design spec | Implemented | `assets/saschibot/` from the archived rust-saschirob-mcp; `saschibot_spec` |
| Workflow preview in the 3D viewport | Implemented | canned keyframes on the URDF joints, banner says not executed; Saschibot has mast up/down and dance |
| URDF meshes in the studio viewport | Implemented (STL) | `mesh-loader`, reduced to 2500 triangles per mesh, shaded; GLB not read; browser viewer still draws its own shapes |
| Planar forward kinematics, reach sphere | Implemented | |
| Numerical IK, RRT* | Planned | |
| 2D LIDAR patrol dojo, A*, doorway check | Implemented | simulated rays on a fixed floorplan |
| Direct USB YDLIDAR puck (`robotcraft-lidar`) in the 2D Dojo (Live source), CLI `puck-status`/`puck-scan`/`puck-watch`, MCP `lidar_status`/`lidar_scan`/`lidar_watch` | Implemented | verified on a real YDLIDAR Tmini Plus (model 151) fixture + ignored hardware smoke; X2/X4/G4 expected by protocol, not yet tested on hardware; see [docs/gaps.md](docs/gaps.md) |
| Optional hardware onboarding (buying + installing the LiDAR puck) | Implemented | [docs/HARDWARE_ONBOARDING.md](docs/HARDWARE_ONBOARDING.md), HELP.md Get Started |
| AI motion workflows | Partial | canned keyframes, labelled `executed: false` |
| Fixtures for Saschibot, Nori A3, Bumi, Unitree, CraftArm | Implemented | labelled `studio-fixture`, no invented state |
| MuJoCo simulation via mujoco-mcp | Implemented | `sim_step`: Saschibot MJCF loaded, run, pose read, job stopped; confirm-gated; mujoco-mcp on the same machine |
| Walking robot dog in MuJoCo | Partial | `sim_step` with `unitree_go2`: a mesh-free Go2-class model walks a fixed open-loop trot (about 0.2 m/s) and reports distance and whether it is still upright. No steering, no balance control, no learned gait, not drawn in the viewport, no real Unitree hardware |
| Gazebo simulation via gazebo-mcp | Planned | later; Gazebo is installed in WSL only |
| Boomy hardware-in-the-loop check | Partial | `robotcraft-cli hil-boomy` built; not yet run against the robot (bridge was down) |
| 8-menu craft bar, Help center, Ctrl+Wheel zoom | Implemented | |
| CI (fmt, clippy, test on Windows and Ubuntu) | Implemented | `.github/workflows/ci.yml` |
| Builderbot wall robot (block laying, concrete extrusion) | Planned | PRD and research in `docs/builderbot/`, build pack skeleton in `assets/builderbot/`; nothing designed or built |
| Robocar in size classes S to XL (mecanum, ESP32 + Pi HAT, claw) | Planned | PRD in `docs/robocar/`, build pack skeleton in `assets/robocar/`; nothing designed or built |

## Status

**Does today:** Yahboom, Loona (`KY004`), VLA, and Isaac peers, confirm gates, labeled fixtures, Nori URDF posing in the viewport, 2D Vienna Altbau LIDAR/A* patrol dojo and doorway clearance analyzer, 8-menu craft bar, Help center + 3 bundled skills, `Ctrl+Wheel` zoom, FK + reachability tests, `--smoke` on the desktop binary.

**Still open:** the Nori URDF must be chosen once (no built-in path). No Gazebo client; MuJoCo is the `sim_step` run only. Isaac is a probe and a confirmed job start, not a rendered twin. No Unitree or LimX transport. `14116` is not a listening port. `web/three_viewer.html` does not load the URDF.

**Non-goals:** motion without confirm. A fixture must not be reported as live hardware. Voice wake stays on the fleet voice bus, not in this studio.

## Lineage - the Storytold craft-app pattern

Storytold ArtCraft ([storytold/artcraft](https://github.com/storytold/artcraft) - "the IDE for artists") was the starting point. The 16 craft apps in the Storytold stable each ship one binary that is both the human CLI and the agent MCP server (stdio), headless-first, with `run.json` + report artifacts. That modus operandi and harness is what this repo implements; the code here is independent, the pattern is shared.
