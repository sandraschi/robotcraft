# RobotCraft v0.5.1 (2026-12-31)

- Added task-oriented 5-chapter User Guide (`docs/guide/`), `Help -> User Guide...` menu item, and rebuilt offline PDF/EPUB 3 Owner's Manual (`docs/booklet/`).

---

# RobotCraft v0.5.0

Changes since v0.4.0:

- feat(saschibot): power assembly names the PDU board for jlc-export
- docs(saschibot): PLM note - board parts tied to LCSC/MPN numbers
- docs(builderbot): add earth, Roman concrete and timber research reports; Tool A payload 50 kg
- docs(robocar): sim-first maze dojo for the flight stack
- docs(robocar): clean-room Rust flight stack lane
- docs(robocar): superbee quadcopter subclass
- docs(robocar): spider, octopus and superbee classes
- docs(robocar): crawler variant and snake class; disaster-robot archetypes
- docs: timber building archetypes; builderbot timber joinery option
- docs(archetypes): correct the reed-roof row to what the research found
- docs(builderbot): earth blocks laid in thick-bed mortar (DIN 18940)
- docs: igloo building archetype; builderbot snow block saw option
- docs: robot archetypes page; builderbot earth block press option
- docs(robocar): new sub-project - PRD with size classes, build pack skeleton
- docs(builderbot): new sub-project - PRD, research reports, build pack skeleton
- docs(saschibot): Wave 0 decisions - Option B, DT battery, robotcraft owns base
- fix(saschibot): models follow the wheel move to y=+-305 mm
- fix(saschibot): drive wheels to y=+-305 mm, 7.5 mm clear of the deck
- feat(saschibot): makercraft build pack, Wave 0 base assemblies
- docs(saschibot): Wave 0 base-first track; BOM wheel motors 24V
- docs(saschibot): fix Damiao part number in KIT, PRD rail list
- docs(saschibot): PLM hardware-as-code note from piaf-plm evaluation
- fix(mcp): negotiate protocolVersion on initialize instead of hardcoding 2026-07-28
- docs(lidar): hardware onboarding (buying and installing the YDLIDAR puck), HELP, README, gaps
- feat(mcp,app): lidar_status/lidar_scan/lidar_watch tools, puck-* CLI, Live YDLIDAR Dojo source
- feat(core): LidarStatus/LidarScan/LidarWatch commands over robotcraft-lidar
- feat(lidar): robotcraft-lidar crate - direct USB YDLIDAR driver in Rust
- feat(help): adopt CRAFT_MENU_BAR_STANDARD 2B.1-2B.3 (markdown renderer, side tabs, 7-section HELP.md parser, smoke gate)
- docs(ideai): add educational IDEAI guide with bibliography, update README, HELP, CLI/MCP, and PRD
- feat(intent): add IDEAI explicit commitment kernel across core, CLI/MCP, and studio
- feat(sim): a Go2-class robot dog walks in MuJoCo via mujoco-mcp
- fix(safety): global stop hovers a drone instead of cutting its motors
- docs(help): HELP.md gets the seven Help Center sections

## Install

Download the per-user `robotcraft-0.5.0-setup.exe` (no admin rights, adds a
Start Menu entry and an uninstaller) or the plain `.exe` files below.
`SHA256SUMS.txt` lists the checksums. The owner's manual is attached as PDF
(print, A5) and EPUB (phone, tablet, e-reader). The exes are unsigned:
Windows SmartScreen may ask, choose "More info" then "Run anyway".

---

_Previous release notes, kept for reference (full history in CHANGELOG.md):_

# RobotCraft v0.4.0

Changes since v0.3.0:

- docs: Phase 3.5 done, URDF meshes and crates described
- feat(3d): URDF via urdf-rs + k, shaded STL meshes in the studio (3.5)
- docs: Phase 3 state in README matrix, CHANGELOG, CLI guide and plan
- feat(core): Bumi and Nori A3 fixtures say 'no hardware yet'
- feat(cli): hil-boomy, a Boomy hardware-in-the-loop check you run and watch
- feat: Saschibot in MuJoCo end to end via mujoco-mcp (sim_step)
- feat(app): Saschibot posed from its URDF; keyframe preview in the 3D viewport
- style: cargo fmt
- feat(core): Saschibot URDF built in, CAD plan on ingested assets, spec, URDF-joint keyframes
- docs,test: provenance and lineage say what was copied; path guard covers docs, assets, simulation
- docs(saschibot): no machine paths in the ingested docs
- ingest(assets/saschibot/models): part 2/2
- ingest(assets/saschibot/models): Saschibot URDF, GLB, BOM and makerspace plan, part 1/2
- ingest(simulation/saschibot): Saschibot files from rust-saschirob-mcp, part 5/5
- ingest(simulation/saschibot): Saschibot files from rust-saschirob-mcp, part 4/5
- ingest(simulation/saschibot): Saschibot files from rust-saschirob-mcp, part 3/5
- ingest(simulation/saschibot): Saschibot files from rust-saschirob-mcp, part 2/5
- ingest(simulation/saschibot): Saschibot files from rust-saschirob-mcp, part 1/5
- ingest(docs/saschibot): Saschibot files from rust-saschirob-mcp, part 4/4
- ingest(docs/saschibot): Saschibot files from rust-saschirob-mcp, part 3/4
- ingest(docs/saschibot): Saschibot files from rust-saschirob-mcp, part 2/4
- ingest(docs/saschibot): Saschibot files from rust-saschirob-mcp, part 1/4
- ingest(assets/saschibot): Saschibot files from rust-saschirob-mcp, part 3/3
- ingest(assets/saschibot): Saschibot files from rust-saschirob-mcp, part 2/3
- ingest(assets/saschibot): Saschibot files from rust-saschirob-mcp, part 1/3
- docs: Phase 2 registry, audit log and claim gate in README, HELP, guides
- feat(app): Fleet workspace over the peer registry, on-disk audit store
- feat(mcp,cli): peer_detail, peer_get, audit_log; on-disk audit store
- feat(core): audit log, claim gate, e-stop fan-out, peer commands
- feat(hal): data-driven peer registry for 15 robotics fleet servers
- docs(plans): Phase 1 progress and evidence
- chore: version 0.4.0 (pre-release planned), license MIT OR Apache-2.0
- chore: remove em dashes from every tracked text file, add a guard test
- docs(plan): em dashes out of TIERED_PLAN headings
- docs(help): HELP.md, in-app Help and workflow skill match the code
- docs: align README, PRD, TIERED_PLAN and sub-guides with the code
- ci: fmt, clippy -D warnings and tests on windows and ubuntu
- fix(mcp,hal): notifications get no reply, BOM-safe stdin, per-peer headers
- fix: fixtures, workflows and e-stop stop claiming what did not happen
- fix(app): bundle the browser viewer, add File > Open URDF...
- ... and 22 more commits (see git log v0.3.0..HEAD)

## Install

Download the per-user `robotcraft-0.4.0-setup.exe` (no admin rights, adds a
Start Menu entry and an uninstaller) or the plain `.exe` files below.
`SHA256SUMS.txt` lists the checksums. The owner's manual is attached as PDF
(print, A5) and EPUB (phone, tablet, e-reader). The exes are unsigned:
Windows SmartScreen may ask, choose "More info" then "Run anyway".

---

_Previous release notes, kept for reference (full history in CHANGELOG.md):_

# 0.4.0 (unreleased; planned as a pre-release)

Overhaul Phase 1, hygiene and truth. Plan: `docs/plans/ROBOTCRAFT_OVERHAUL_PLAN_2026-12-07.md`.

- No machine paths: the Nori URDF comes from `ROBOTCRAFT_NORI_URDF` or the `nori_urdf` user setting (File > Open URDF...), the browser viewer is bundled into the binary, and a test scans shipped files for drive paths.
- A fresh clone builds alone: `databasecraft-store` is a git dependency pinned to a commit.
- Fixtures claim no state (`FIXTURE-` id, no battery, unarmed, zero velocity). Canned workflows say `executed: false`. E-stop reports success only when a peer acknowledged it. The robot catalog no longer names transports RobotCraft does not have.
- MCP: notifications get no reply; a leading UTF-8 BOM no longer drops `initialize`. `X-VLA-Confirm` goes only to confirmed vla-mcp calls.
- CI on Windows and Ubuntu (fmt, clippy `-D warnings`, tests). Tests 20 to 47 passed, 1 ignored (needs a local Nori URDF).
- Docs match the code: README first sentence and feature matrix, PRD, TIERED_PLAN, HELP, sub-guides, in-app Help. Em dashes removed. License field is `MIT OR Apache-2.0`. Trunk renamed `master` to `main`.

Overhaul Phase 2, peer registry:

- `peers.toml` registry of 15 robotics servers (the five peers plus robotics, ros, gazebo, mujoco, unitree, bumi, nori, limx, teleoperator, lidar) with states disabled, offline, up, degraded, simulated, live. A user `peers.toml` replaces, adds or hides entries; `ROBOTCRAFT_<ID>_URL` still overrides.
- Fleet workspace in the studio (background probe every 5 s, per-peer page with whitelisted reads and state history). CLI `peers`, `peer`, `peer-get`, `audit`. MCP `peer_detail`, `peer_get`, `audit_log` (21 tools).
- Persistent audit log in `robotcraft.db`: every gated or stop command, held ones too, and peer state changes.
- E-stop goes to every registry peer with an e-stop path. Boomy motion is refused while teleoperator-mcp reports a claim.
- A twist to a robot without a motion peer returns `not_implemented` instead of a fake `SIMULATED`. Loona is never shown live from loona-mcp's configured IP.
- Tests 47 to 71 passed, 1 ignored.

Overhaul Phase 3, depth:

- Saschibot ingested from the archived rust-saschirob-mcp: fabrication pack, URDF, GLB, BOM and makerspace plans to `assets/saschibot/`, MuJoCo/Godot/Unity/Overte/viewer to `simulation/saschibot/`, docs to `docs/saschibot/` (provenance file; em dashes and machine paths normalised). The CAD plan points at these files.
- Saschibot is posed from its built-in URDF, telescoping mast included. `saschibot_spec` serves the design data (labelled design-spec).
- Workflow preview: canned keyframes play on the URDF in the 3D viewport under a "not executed" banner. New Saschibot workflows: mast up/down, dance.
- URDF on crates.io crates: `urdf-rs` parses, `k` does forward kinematics, `mesh-loader` reads STL (the DIY roxmltree parser and FK are gone). Links carry orientations; the studio draws Nori's 22 STL meshes and Saschibot's primitives as shaded triangles (reduced to 2500 per mesh). Joint sliders no longer re-read the URDF on every drag.
- `sim_step`: the Saschibot MJCF runs in mujoco-mcp and returns its pose (needs mujoco-mcp 8b7dc42 for models with sensors).
- `hil-boomy`: interactive Boomy check, refuses unless the robot is live.
- Bumi and Nori A3 telemetry says "no hardware yet".
- Tests 71 to 95 passed, 2 ignored (Nori file, live MuJoCo).

# 0.3.0 (released 2026-11-13)

As in `CHANGELOG_LATEST.md` at tag `v0.3.0`, which the published binaries were built from:

- Load the Nori expanded URDF and pose its links in the studio. Joint sliders drive those frames. Since Phase 3.5 its STL meshes load and draw shaded.
- Add yahboom-mcp, vla-mcp, and isaac-mcp peers. Motion, weight download, and Isaac job start require confirm.
- List VLA dataset episodes and mark rows whose source matches the selected robot.
- Label studio fixtures when a peer is down. Port 14116 stays a status id and is not a listening socket.

Landed on the trunk after the v0.3.0 tag (these lines were listed under 0.3.0 before; they first ship in 0.4.0):

- Wire KEYi Tech Loona (`KY004`, `loona-mcp :11069`) across HAL, core (`loona_call` with confirm gate), 3D viewport, and Three.js viewer. Active Loona TX requires confirm.
- Add 2D Vienna Altbau Floorplan Digital Twin, 360-degree LIDAR raycaster, A* patrol planner, and doorway clearance analyzer (`dojo2d.rs` / `dojo_ui.rs`).
- Upgrade studio chrome to the 8-menu Craft bar, Help center + 3 bundled skills (`robotcraft_skill_read`), `Ctrl+J` AI chat dock, and `Ctrl+Wheel` / `Ctrl+0` zoom.
- Bump MCP stdio protocol version to `2026-07-28`, update `rusqlite`/`url` dependencies, and fix PowerShell 5.1 launcher module resolution.
- Add the `open-drone-mcp` health probe and the `tello_class_aerial` catalog entry.
