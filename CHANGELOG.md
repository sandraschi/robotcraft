# Changelog

## 0.5.0 - 2026-12-24

Changes since v0.4.0 (commit subjects, newest first):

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

## Unreleased

- feat(saschibot): `power.toml` lists the PDU board (`board=saschirob-pdu`), so boardcraft `jlc-export --manifest` checks the board against the robot build; PLM note marks the board-part rules 1 to 3 as built.
- docs(saschibot): PLM note gains "Board parts: the LCSC/MPN number is the link": every board part carries its LCSC C-number and MPN, board BOM and build manifest must agree, cable connectors get a signed mating record (contact side, pin 1). From a re-read of the Piaf post: he used JLCPCB for assembly but no tool tying symbols to orderable parts.
- feat(lidar): direct USB YDLIDAR support in Rust (`robotcraft-lidar` crate, fifth workspace member): CP210x/CH340 port discovery, baud probe (230400/115200/500000), A5 5A answer headers, AA 55 scan packets with XOR checksum and 2/3/4-byte node auto-detect, angle interpolation, ring-start rpm, scan, live rotation frames, zone wedges (wrap, full circle) with 2-rotation debounced watch, JSONL clip recording. Verified against a captured Tmini Plus fixture (16 packets) and an ignored hardware smoke test on COM9. New Command variants `LidarStatus`/`LidarScan`/`LidarWatch`, MCP tools `lidar_status`/`lidar_scan`/`lidar_watch` (now 27 tools), CLI `puck-status`/`puck-scan`/`puck-watch`, and the 2D Dojo **Scan source** toggle (Simulated floorplan or Live YDLIDAR puck). No Python sidecar or lidar-mcp server required for live LiDAR.
- docs(onboarding): hardware onboarding guide `docs/HARDWARE_ONBOARDING.md` (what to buy: YDLIDAR Tmini Plus; where; Windows CP210x driver steps; how to use; no puck needed for the simulated Dojo), HELP.md Get Started subsection, README optional-hardware section and feature matrix rows, `docs/gaps.md` with known gaps. RobotCraft is a visualizer without hardware and comes into its own with at least one device attached.
- feat(sim): a Go2-class robot dog walks in MuJoCo through mujoco-mcp: `sim-step --robot unitree_go2`, MCP `sim_step` with `robot`, and a button on the Fleet mujoco page. One mesh-free model file derived from Unitree's BSD-3 go2.xml (`simulation/unitree_go2/NOTICE.md`), fixed trot, reports distance and upright.
- fix(safety): the global stop asks open-drone-mcp to hover. It used to call its `/api/emergency-stop`, which force-disarms, so an airborne drone would have fallen. A refused hover is reported and not followed by a motor cut. Peer entries gain `estop_body` and `estop_effect`.

## 0.4.0 - 2026-12-08

Changes since v0.3.0 (commit subjects, newest first):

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

