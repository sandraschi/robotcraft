# Changelog

## Unreleased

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

