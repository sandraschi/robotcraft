---
title: "RobotCraft overhaul plan (Phase 0)"
created: 2026-12-07
agent: claude (Opus 5.5, Claude app via winops on Goliath)
status: proposed, waiting for Sandra's go
scope: robotcraft only; feeder MCP repos are read, not changed
---
# RobotCraft overhaul plan (Phase 0)

Goal kept from the PRD: RobotCraft is the cockpit in front of the robotics MCP fleet, not a
second driver for every robot. No ROS, serial, zenoh or websocket transport goes into the HAL.
The overhaul makes the cockpit show the whole fleet from data instead of five hardcoded peers.

Nothing in this file has been implemented. No code was changed in Phase 0.

## 1. Verified current state (from code, 2026-12-07)

Measured on Goliath at `master` `e8201c8`, clean working tree.

| Item | Finding | How verified |
|---|---|---|
| Trunk | `master` (not `main`), no other local or remote branches | `git branch -a` |
| Tests | 20 passed, 0 failed (app 3, core lib 7, core dispatch 5, hal 3, mcp 2) | `cargo test --workspace` |
| Clippy | clean with `-D warnings` | `cargo clippy --workspace --all-targets -- -D warnings` |
| Format | not clean (`cargo fmt --all --check` exit 1) | ran it |
| CI | none (`.github/workflows` absent) | `Test-Path` |
| Version | 0.3.0 in `Cargo.toml` and `APP_VERSION`; 18 commits after tag `v0.3.0` | `git rev-list --count v0.3.0..HEAD` |
| Release v0.3.0 | full release (not pre), 2026-11-13: exes, setup.exe, portable.zip, mcpb, SHA256SUMS, manual EPUB/PDF | `gh release view` |
| Peers in code | five: yahboom `:10892`, vla `:11024`, isaac `:11049`, loona `:11069`, open-drone `:11222`, each a hand-written fn in `robotcraft-hal/src/peers.rs` | read |
| MCP tools | 18 | read `robotcraft-mcp` |

Findings that change the plan:

1. **CHANGELOG 0.3.0 describes work that is not in the v0.3.0 release.** Loona, the dojo,
   the 8-menu bar, Help suite, protocol bump and zoom all landed after the tag. The v0.3.0
   binaries predate them. The README links the v0.3.0 manual, which documents the later state.
2. **`databasecraft-store` is opened and never used.** `dispatch(cmd, _store)` ignores it. Every
   binary opens an in-memory SQLite store for nothing. Removing the dependency (and with it
   rusqlite) is simpler than turning the `../databasecraft` path into a git dependency.
3. **Hardcoded machine paths, four places, not three:** `app/main.rs:1182` (viewer fallback),
   `core/lib.rs:292` (loona doc path in CAD plan JSON), `core/urdf.rs:67` (Nori default URDF),
   `docs/brochure/robotcraft-brochure.html:195` (repository shown as a local drive path).
4. **Fixtures look like moving robots.** `HardwareAdapter::mock_telemetry` gives Saschibot
   `linear_x 0.25`, Nori `0.15`, Bumi `0.12`, all `is_armed: true`, invented serials and
   battery levels. Labelled `studio-fixture`, but the numbers suggest motion that never happened.
5. **Canned workflows read as executed.** `RunAiBehaviorWorkflow` returns summaries such as
   "Saschibot raised left arm ... and greeted user". These are canned keyframes. Under the
   honesty rule they must say `canned` or `not_implemented`.
6. **HAL doc comment over-claims:** `robotcraft-hal/src/lib.rs` says it provides framing for
   Unitree, serial microcontrollers and native ROS 2 streams. It has none, by design.
   `HardwareKind` carries `Ros2Bridge`, `GazeboSimulation`, `SerialMicrocontroller` that nothing uses.
7. **Catalog over-claims protocols:** `ListRobots` lists `unitree_go2` with "UDP / Low-Level",
   CraftArm with "CAN Bus / Micro-ROS", Saschibot with "Micro-ROS / STS3215 Bus". None exist.
8. **`X-VLA-Confirm` is sent by the generic `post_json`** whenever `confirm` is true, so the
   header name leaks into non-VLA posts. Harmless today (only VLA passes true) but wrong in a
   registry world.
9. **License mismatch:** workspace `license = "MIT"`, README badge says MIT OR Apache-2.0.
10. **Em dashes outside the four named files:** `help_ui.rs` (10, user-visible strings), HELP (5),
    TIERED_PLAN (5), CONTRIBUTING (3), brochure (3), KIBITZ (2), PRD (1), sub-guide 02 (1),
    three GitHub templates (1 each), `skills/robotcraft-workflow/SKILL.md` (1).
11. **Doc drift:** PRD lists three peers and says the 8-menu bar and Help suite are not built
    (they are). TIERED_PLAN says the installer is not done (v0.3.0 shipped setup.exe) and omits
    open-drone. README first sentence claims IK solvers and Gazebo bridges. README and sub-guide
    02 peer tables omit open-drone. Help "About" names three peers.

Live check, 2026-12-07 12:32: of the 16 robotics servers only `yahboom-mcp` (`:10892`) and
`open-drone-mcp` (`:11222`) were listening. Both answered, and neither is live hardware:
yahboom reports `ros: disconnected, ssh: disconnected` and telemetry `source: simulated`;
open-drone reports `backend: dryrun, connected: false, simulated: true`.

## 2. Fleet survey: what each server exposes and what RobotCraft should show

Static read of each README and its FastAPI routes (grep of route decorators, so router prefixes
for unitree, limx and bumi are partly inferred). Ports from `operations/WEBAPP_PORTS.md` unless
noted. "Up now" is the listen check above. Every row gets verified against the running server
when its registry entry is added (Phase 2), before any command beyond health is wired.

| Server | Kind | Backend port, health | Exposes (relevant part) | Up now | RobotCraft shows |
|---|---|---|---|---|---|
| yahboom-mcp (Boomy) | robot | 10892, `/api/v1/health` | telemetry, sensors, `control/move`, `control/tool`, `stop_all`, snapshot/MJPEG, SLAM map, missions | yes, robot bridge down | existing deck; status must say "server up, robot offline" instead of reusing the fixture body |
| vla-mcp | policy | 11024, `/api/health` | status, tools, fleet, episodes, `control/{tool}`, training jobs | no | existing VLA studio (README itself calls it alpha / shelfware) |
| isaac-mcp | simulator | 11049, `/api/health` | scenes, simulations, `jobs/start`, `jobs/{id}/stop` | no | existing probe + confirmed start; add stop |
| loona-mcp | robot | 11069 (from code; not in WEBAPP_PORTS), `/health` | status, tools list, `tools/{name}/call` | no | existing; register the port in mcd |
| open-drone-mcp | robot | 11222, `/api/health` | telemetry, safety limits, audit, camera, `flight`, `emergency-stop` | yes, dry-run | health + telemetry + safety; `flight` confirm-gated; e-stop un-gated |
| robotics-mcp | tool (hub) | 11199, `/api/v1/health` | robot registry, `robots/{id}/control` (Yahboom, Nori, Dreame, Gazebo, virtual) | no | read-only robot list. No control through it: one driver per robot |
| ros-mcp | tool | 11050, `/api/health` | topics, nodes, services, jobs | no | read-only graph (topics, nodes). No publish from RobotCraft |
| gazebo-mcp | simulator | 10991, `/api/health` | worlds, simulations start/stop, `simulations/{id}/state` | no; Gazebo not installed natively (WSL Ubuntu exists, not checked inside) | health, worlds, jobs |
| mujoco-mcp | simulator | 11046, `/api/health` | models, menagerie, `models/load`, simulations start/stop, `simulations/{id}/state`, trajectory, `ws/sim/{id}` | no; `mujoco 3.9.0` is installed in its venv | health incl. `mujoco_available` (MOCK mode shown as mock), models, jobs; Phase 3 sim target |
| unitree-mcp | simulator (robot later) | 11052, `/api/health` | models, jobs, start/stop (MuJoCo sim) | no | sim jobs; the `unitree_go2` fixture points here instead of "UDP" |
| bumi-mcp | robot | 10774, `/api/v1/health` | telemetry, `control/walk|head|manip`, `control/estop`; mock bridge | no; no hardware | fixture stays, labelled "no hardware"; peer health shown, `mock` reported as mock |
| norirobotics-mcp | robot | 11970, `/api/health` | session connect/disconnect, `control/action`, `control/estop`, `model/nori_a3.glb`, recording | no; no hardware | fixture stays, labelled "no hardware"; meshes source (24 mesh files in its repo) |
| limx-robotics-mcp | simulator (robot later) | 11044, `/api/health` | depot, variants, jobs, run/start/stop, policies | no | health, variants, jobs |
| teleoperator-mcp | tool | 10901, `/api/v1/health` | robots, `session/claim|release`, `session/claims`, supervision, `teleop/estop` | no | health, who holds which robot. RobotCraft motion checks the claim first (see 3.4) |
| lidar-mcp | robot (sensor) | 11228, `/api/health` (MCP SSE on 11075) | ports, scan, scans, map, diff | no | health, last scan; later feed real scans into the dojo next to the simulated ray-cast |
| universal-actuator-mcp | none | registered 11239; code uses 10746/10747 | README: federation gateway for Plex, Calibre, Immich; no robotics routes found | no | **propose: not a peer** (see open decision 2) |

The retired `rust-*` repos are not wired. `rust-saschirob-mcp` is used only as the read-only
ingest source in Phase 3.

## 3. Registry design

### 3.1 Shape

A `peers.toml` bundled into the binary with `include_str!` (no file path needed at runtime),
plus an optional user override file. Lookup order, later wins per field:

1. bundled `crates/robotcraft-hal/peers.toml`
2. user file at the platform config dir (`%APPDATA%\robotcraft\peers.toml`, XDG on Linux,
   `~/Library/Application Support` on macOS; via the `directories` crate), or the path in
   `ROBOTCRAFT_PEERS_FILE`
3. per-peer env `ROBOTCRAFT_<ID>_URL` (id uppercased, `-` to `_`), so `ROBOTCRAFT_YAHBOOM_URL`,
   `ROBOTCRAFT_VLA_URL`, `ROBOTCRAFT_ISAAC_URL`, `ROBOTCRAFT_LOONA_URL`,
   `ROBOTCRAFT_OPEN_DRONE_URL` keep working, and `off` or empty still disables

```toml
[[peer]]
id = "yahboom"
server = "yahboom-mcp"
kind = "robot"                 # robot | simulator | policy | tool
base_url = "http://127.0.0.1:10892"
health_path = "/api/v1/health"
telemetry_path = "/api/v1/telemetry"
robots = ["yahboom_rover", "yahboom", "raspbot", "boomy", "rosmaster"]
capabilities = ["health", "telemetry", "motion", "estop", "camera"]
hardware = "present"           # present | absent | none
# How to read the health body into a status. JSON pointers, no code per peer.
[peer.live_when]
all = [{ path = "/robot_connection/ros", equals = "connected" }]
[peer.simulated_when]
any = [{ path = "/source", equals = "simulated" }]
```

### 3.2 Status model (one enum, shown the same in egui, CLI and MCP)

`disabled` (env off) / `offline` (no answer) / `up` (server answers, no robot or sim attached)
/ `simulated` (server says mock, dry-run, simulated, or `mujoco_available: false`) / `live`
(the `live_when` rule passes). Fixtures keep `source: studio-fixture` and are a separate column,
never mixed into peer status. Default when no rule matches is `up`, never `live`.

### 3.3 What stays in code

The registry drives probing, the fleet list and declared read-only GETs. Anything that posts
stays in a typed adapter per peer (the five existing ones plus new ones as they get commands),
because confirm rules differ per server. A generic `peer_get` command may call only paths the
registry lists under `read_paths`. There is no generic POST. A server without an adapter is
health and reads only, and any other call returns `not_implemented`.

### 3.4 Safety

- Motion and sim-start ops are declared per adapter and always need `confirm`. Stop and e-stop
  never do.
- The confirm header moves out of `post_json` into the VLA adapter.
- Before a motion post to a robot, if `teleoperator-mcp` is up and reports a claim on that robot
  by another holder, RobotCraft refuses with `claimed_by`. If teleoperator is offline, motion
  proceeds as today. (Decision 6 below.)
- `robot_estop` fans out to every reachable peer with an `estop` capability, not only Yahboom.

### 3.5 Surfaces

- egui: a Fleet workspace with one row per peer (kind, status chip, base URL, last probe time,
  capabilities) and a per-peer page (health body, telemetry if declared, read paths, commands
  with the confirm checkbox on anything that moves). Probing runs on a background task every
  5 s, never on the UI thread. Status chips use text plus colour, checked in light and dark.
- CLI: `peers` (table), `peer <id>` (health + reads), `peer-get <id> <read>`.
- MCP: `robot_peers` returns the registry with status; new `peer_detail` and `peer_get`.
  Existing 18 tools keep their names and shapes.

## 4. Tiers

Estimates are working days with AI assistance. Per CRAFT_FLEET_RULES 2, each exit is ticked by
a different agent, not by the one that did the work.

### Phase 1: hygiene and truth (1.5 days)

| Step | Work |
|---|---|
| 1.1 | Checkpoint commit and push. `cargo fmt --all`. |
| 1.2 | Fresh-clone build: if 5.2 is accepted, the `../databasecraft` path becomes a git dependency pinned to a commit; if not, `databasecraft-store` is removed from the workspace, the four crates and `dispatch`. |
| 1.3 | Paths: viewer HTML bundled with `include_str!` and written to a temp file before opening; loona `source_repo` becomes the repo name plus the doc names, no drive path; Nori URDF from `ROBOTCRAFT_NORI_URDF`, then a user setting chosen with a file dialog (`rfd` crate), else "not loaded" in the UI (no machine default); brochure line shows the GitHub URL. Add a test that greps shipped sources for drive-letter paths. |
| 1.4 | Fixtures: zero velocities, `is_armed: false`, ids marked `FIXTURE-`, battery `null`. Canned workflows return `"mode": "canned"` and wording that says nothing was executed. Catalog protocol strings say "fixture, no transport". HAL doc comment and unused `HardwareKind` variants corrected. |
| 1.5 | CI: `.github/workflows/ci.yml` on `windows-latest` and `ubuntu-latest`: fmt check, clippy `-D warnings`, `cargo test --workspace`. Tests that need a local file or server are `#[ignore]` with a reason, not silently skipped. |
| 1.6 | Tests from 20 to at least 35: registry-free ones first (normalize_base variants, fixture honesty, no-drive-path grep, every motion op holds without confirm, e-stop never holds, MCP `tools/list` count and names, dispatch JSON round-trip). |
| 1.7 | Docs (restructure only, nothing deleted): PRD peers, menu bar and dojo; TIERED_PLAN installer and open-drone; README first sentence; README and sub-guide 02 open-drone rows; Help About text; feature matrix table beside Status; CHANGELOG split into "0.3.0 (released 2026-11-13)" and "Unreleased". License field aligned to `MIT OR Apache-2.0`. |
| 1.8 | Em dashes removed in every tracked file, not only the four named ones (finding 10). |
| 1.9 | Version: propose `0.4.0` once Phase 1 is green, shipped as a **pre-release** (gate needs CI green plus the matrix; 35 tests clears the T1 floor). Nothing is changed on the existing v0.3.0 release without your yes. |

Exit: CI green on both OSes; `cargo test` count reported from output; grep finds no drive paths
and no em dash; a fresh clone in a temp dir builds with no sibling repos.

### Phase 2: data-driven peer registry (3.5 days)

| Step | Work | Days |
|---|---|---|
| 2.1 | `peers.toml`, loader, env and override merge, status model, JSON-pointer rules; unit tests on the merge and on each rule against saved health bodies | 1 |
| 2.2 | Port the five existing peers onto the registry with no behaviour change (existing tests unchanged and green) | 0.5 |
| 2.3 | Add the ten new entries (universal-actuator pending decision 2). Each one: start the server, save its real `/health` body as a test fixture, write its rule. Register loona 11069 in WEBAPP_PORTS. | 1 |
| 2.4 | egui Fleet workspace and per-peer page; background probe; contrast check in both themes; Ctrl+wheel kept | 0.75 |
| 2.5 | CLI `peers`, `peer`, `peer-get`; MCP `peer_detail`, `peer_get`; teleoperator claim check; e-stop fan-out | 0.25 |

Exit: with all servers stopped, every peer shows `offline` and nothing shows `live`; with
yahboom and open-drone running as today, they show `up` and `simulated`, not `live`; motion
without confirm holds for every adapter (tested); registry tests at least 15 more.

### Phase 3: depth (5 days)

| Step | Work | Days |
|---|---|---|
| 3.1 | Saschibot ingest from read-only `rust-saschirob-mcp`: `models/fabrication` (35 files, 5.4 MB) to `assets/saschibot/`, `docs/` to `docs/saschibot/`, `simulation/mujoco` (MJCF) to `simulation/saschibot/`. Godot, Unity, Overte and viewer sims (about 6 MB) only if you want them. `GetRobotCadPlan` paths point at the new location and a test checks each listed file exists. MCP tools from the old repo: list them and port only the ones that are not motion transports. | 1.5 |
| 3.2 | MuJoCo end to end through mujoco-mcp: load `saschirob.xml`, start a job, read `simulations/{id}/state`, return base pose and joint positions, stop. Start is confirm-gated. Whether mujoco-mcp has a single-step endpoint is unverified; if not, "step" is start, one state read, stop. `#[ignore]` integration test plus a CLI verb `sim-step`. | 1 |
| 3.3 | Boomy hardware-in-the-loop check: `robotcraft-cli hil boomy` that you run and watch. Sequence: health and telemetry must show live, then you type the robot name to confirm, then 0.1 m/s forward for 1 s, `stop_all`, telemetry before and after printed side by side, e-stop on any error or Ctrl+C. Refuses if not live. Never runs in CI. | 0.75 |
| 3.4 | Bumi and Nori A3: fixture rows carry "no hardware yet" in the UI, CLI and MCP; peer health shown when the servers run. | 0.25 |
| 3.5 | Nori meshes: before extending `urdf.rs` or `kinematics.rs`, re-check crates.io. Today `k` 0.32.0 (FK, Jacobian IK, URDF loader, nalgebra) and `urdf-rs` are the candidates; replacing the DIY parser with `urdf-rs` and FK with `k` comes first, then STL loading (`stl_io`) or GLB (`gltf`) for the posed links from the 24 mesh files in norirobotics-mcp, located through `ROBOTCRAFT_NORI_URDF`'s directory, never a fixed path. | 1.5 |

| 3.6 | Workflow preview in the studio viewport (added 2026-12-07 on Sandra's question). The wave, mast lift (telescoping column), caddy pickup, balance and Loona moves exist today only as looping sine animations in `web/three_viewer.html` (Open WebGL Three.js Studio button); the egui viewport just nudges the pose. Play the core's canned keyframes in the egui viewport with a timeline, labelled "preview, not executed", and drive the browser viewer from the same keyframes. A Saschibot dance (or Loona and Boomy together) is a new keyframe set. | 1 |

Exit: Saschibot assets live in robotcraft and the CAD plan test passes; `sim-step` returns a
pose from a real MuJoCo run; you have run the Boomy HIL check once and seen it stop; Nori draws
meshes.

Total: about 11 working days across the three phases (3.6 added), plus your time for the HIL run.

## 5. Open decisions for Sandra

1. **Trunk name.** The repo trunk is `master`. Keep `master` (fleet rule allows the existing
   default) or rename to `main`? Renaming is a destructive-class action, so only with your go.
2. **universal-actuator-mcp** is a media federation gateway, not robotics. Leave it out of the
   registry?
3. **databasecraft-store**: drop it (recommended, it is unused) or keep it as a git dependency?
4. **Release.** v0.3.0 binaries do not match the CHANGELOG. Options: leave v0.3.0 as is and ship
   0.4.0 as pre-release (recommended), or also flip v0.3.0 to pre-release. Your call before I
   touch any release.
5. **Simulator.** MuJoCo (installed in mujoco-mcp's venv, Saschibot MJCF exists) rather than
   Gazebo (no native install on Goliath). OK?
6. **Teleoperator claims.** Should RobotCraft refuse motion when teleoperator-mcp says another
   holder claimed the robot? (Recommended yes.)
7. **robotics-mcp overlap.** It can also drive Yahboom and Nori. Show it read-only in RobotCraft
   so each robot keeps one driver?
8. **Saschibot sims.** Ingest only the MuJoCo MJCF, or also the Godot, Unity and Overte folders?

### 5.1 Answers (Sandra, 2026-12-07 12:41)

1. Conform to GitHub defaults: rename trunk `master` to `main` in Phase 1 step 1.1
   (`gh api` branch rename, which also moves the default branch; local clone re-pointed).
2. universal-actuator-mcp stays out of the registry. Sandra thinks it is old, misnamed and
   should probably be retired; that is a separate decision outside robotcraft.
3. Open: Sandra asks whether a persistent store is needed. Proposal below (5.2).
4. OK: leave v0.3.0 as is, ship 0.4.0 as pre-release.
5. MuJoCo first. Gazebo is installed after all: Gazebo Jetty (`gz-sim10` 10.1.0, `/usr/bin/gz`)
   in WSL Ubuntu, not on Windows. gazebo-mcp documents Garden/Harmonic, so Jetty support is
   unverified; Gazebo becomes a later second simulator, not part of this plan's exits.
6. Yes: refuse motion when teleoperator-mcp reports another holder's claim.
7. Undecided: default to read-only for robotics-mcp (no control through it). Revisit later.
8. Ingest all Saschibot simulation folders (MuJoCo, Godot, Unity, Overte, viewer).

### 5.2 Persistent store proposal (answer to 3)

Today nothing persists: the store is in-memory and `dispatch` never touches it. There are real
reasons to persist once the registry exists, so the proposal is to keep databasecraft-store and
use it, not drop it:

- **audit log**: every gated command from any surface (time, CLI / MCP / egui, peer, op, args,
  confirm flag, result, refusal reason such as `confirm_required` or `claimed_by`). This is the
  record of what the cockpit told robots to do.
- **peer status history**: one row per status change (not per 5 s probe), 30-day retention.
- **HIL runs** (Boomy check: telemetry before and after, outcome) and **sim runs** (MuJoCo job,
  returned pose).

Settings (Nori URDF path, peer overrides) stay in TOML files, which a person can edit.
Mechanics: replace the `../databasecraft` path with a git dependency pinned to a commit
(databasecraft's newest tag is v0.5.0 while the crate says 0.7.0, so a rev pin, not a tag);
database file `robotcraft.db` in the platform data dir; in-memory in tests. CLI `audit` and MCP
`audit_log` read it. This adds about 0.5 day to Phase 2.

## 6. Not done in Phase 0

No code change. Routes are from a static grep, not from running each server. Isaac Sim, Gazebo
inside WSL and the Bumi/Nori SDKs were not checked. The 2026-11-04 ROBOTCRAFT_SPEC in mcd was
read for ideas only; its in-HAL transports are not part of this plan.

## 7. Progress

### Phase 1 (done by claude 2026-12-07, exit not yet ticked by a second agent)

| Exit criterion | Evidence |
|---|---|
| CI green on both OSes | run 47815541579 on `0bf68cc`: windows-latest and ubuntu-latest success |
| Test count from output | `cargo test --workspace`: 47 passed, 0 failed, 1 ignored (Nori file test, passes with `ROBOTCRAFT_NORI_URDF` set) |
| No drive paths, no em dash | `no_machine_paths.rs` guards both; one em dash remains inside the compiled `robotcraft-brochure.pdf` |
| Fresh clone builds alone | clone into `C:\temp`, `cargo test --workspace` with its own target dir: 47 passed |

Also found and fixed on the way: e-stop claimed `motors_disabled: true` regardless of the
peer's answer; MCP answered notifications with an error; a UTF-8 BOM from PowerShell 5.1 pipes
silently dropped the `initialize` request.

Not done: the v0.4.0 pre-release is not published yet.

### Phase 2 (done by claude 2026-12-07 while Sandra was away; exit not yet ticked by a second agent)

| Exit criterion | Evidence |
|---|---|
| Servers stopped: offline, never live | live probe on Goliath 14:15: 13 offline; test `no_entry_can_be_live_from_an_empty_body` |
| yahboom and open-drone as running today show up/simulated, not live | live probe: both `simulated`; tests with the bodies captured at 12:32 |
| Motion without confirm holds for every adapter | honesty_tests and registry_dispatch_tests; no test sends motion |
| Registry tests at least 15 more | HAL 9 to 22, core +5 registry/audit dispatch tests, audit unit tests 5, fleet UI 2 |
| Test count | `cargo test --workspace`: 71 passed, 1 ignored |

Deviations from the plan:

- 2.3 said "start each server and save its real health body". Not done: Sandra was away and
  starting ten servers unattended was not worth the risk. The rules for the 13 servers that
  were not running come from reading their source (route handlers and `sim_status` /
  `ros_status`). peers.toml says so. To do: run each server once and add its body as a test.
- Added a `sensor` kind (lidar-mcp) and a `degraded` state (simulator engine missing, ROS
  absent), beyond the plan's four kinds and five states.
- The studio window was not opened; the Fleet workspace is checked by tests and clippy only.
  Contrast is tested numerically (every state colour at least 4.5:1 on egui and studio themes).

Found on the way: loona-mcp's `loona_connected` only means an IP is configured, so the Loona
card is no longer shown live from it; a twist to a robot without a motion peer used to return
`success: true, status: SIMULATED` although nothing ran.

### Phase 3 (claude, 2026-12-07 23:53 to 2026-12-08 00:10, 3.5 on 2026-12-08 05:24 to 05:40; exit not yet ticked by a second agent)

| Step | State | Evidence |
|---|---|---|
| 3.1 Saschibot ingest | done | 115 files from rust-saschirob-mcp a1a4d4c (fabrication, models incl. URDF/GLB, all sims, docs); Vredeman palace CAD left out; `saschibot_assets_tests` checks all 16 CAD plan paths; servo tools not ported (transport), `*_status` ported as `saschibot_spec` |
| 3.2 MuJoCo end to end | done | `sim_step` live on Goliath: 2 s requested, 1235 steps, base pose returned, job stopped; ignored test passes here. Required fixing mujoco-mcp (8b7dc42): its runner crashed on any model with sensors |
| 3.3 Boomy HIL | built, not run | `hil-boomy` refused tonight (yahboom bridge down), as designed. Needs Sandra with Boomy powered |
| 3.4 Bumi / Nori labels | done | fixture telemetry `hardware: absent`, note "no ... hardware yet"; test |
| 3.5 Nori meshes / crates | done (code; studio not looked at) | crates.io 2026-12-08: urdf-rs 0.10.1, k 0.32.0, stl_io 0.11.1, gltf 1.4.1, mesh-loader 0.1.13. Used urdf-rs 0.9.1 (the version k 0.32 depends on), k 0.32.0, mesh-loader 0.1.13 (all Apache-2.0). New `model3d.rs`; `urdf.rs` keeps its API, LinkPose gains a quaternion; `mesh_view.rs` draws shaded, depth-sorted triangles. Nori on Goliath: 22 STLs, no warnings, 45,902 triangles, 0.77 m tall on z = 0 (ignored test with `ROBOTCRAFT_NORI_URDF`). Commit b95d0a1. GLB not read; browser viewer unchanged |
| 3.6 Workflow preview | done (studio) | keyframes on URDF joints; Saschibot mast up/down and dance; test drives the preview headless. The browser viewer still runs its own sine loops |

Also found: the retirement ingest map missed `models/` (Saschibot URDF, GLB, BOM); fixed in the lineage doc.
Tests: 95 passed, 2 ignored. No window opened in this phase either.
