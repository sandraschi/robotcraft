# RobotCraft - Tiered Execution Plan

**Parent Standard:** [`RUST_ARTCRAFT_STANDARD.md`](../../mcp-central-docs/standards/RUST_ARTCRAFT_STANDARD.md)  
**Menu Bar Standard:** [`CRAFT_MENU_BAR_STANDARD.md`](../../mcp-central-docs/standards/rust-artcraft/CRAFT_MENU_BAR_STANDARD.md)  
**Architecture Model:** 4-Tier ArtCraft Incremental Delivery  
**Status:** Active (reconciled to app 0.3.0 on 2026-12-04)  

---

## Architecture Flow

```
Tier 1: Core Engine ──> Tier 2: MCP / CLI ──> Tier 3: Desktop UI ──> Tier 4: Menu Bar, Help & Packaging
(robotcraft-core)      (robotcraft-mcp)      (robotcraft-app)      (Hardened Workstation)
```

---

## Tier Specifications

### Tier 1 - Core (`robotcraft-core`)
- [x] `Command::dispatch` for CLI, MCP, and the studio.
- [x] Hardcoded joint tables (CraftArm, Saschibot, Nori A3, Bumi, Yahboom rover, KEYi Loona `KY004`).
- [x] 2D Vienna Altbau LIDAR raycaster, A* patrol planner, and doorway clearance analyzer (`dojo2d.rs`).
- [x] Planar forward kinematics and a reachability check. Tests in `crates/robotcraft-core/tests/dispatch_tests.rs`.
- [x] URDF file parser for the Nori expanded URDF (`urdf.rs`, on `urdf-rs` + `k` since Phase 3.5). SDF is not parsed. STL meshes load from beside the URDF.
- [ ] Numerical IK, RRT*, and a trajectory generator with velocity limits. AI workflow keyframes are canned JSON.
- [x] Confirm gate for Yahboom motion, active Loona TX, VLA weight download, and Isaac job start.
- [ ] `#![forbid(unsafe_code)]`. Clippy denies `unwrap`, `expect`, `panic`, `todo`, and `unimplemented` on the crates. That is not a `forbid(unsafe_code)` attribute.

### Tier 2 - CLI, MCP, peers
- [x] `robotcraft-cli`. Output is JSON. There is no `--json` flag.
- [x] Stdio MCP `2026-07-28` (`--mcp`). Eighteen tools, including `robot_peers`, `yahboom_call`, `loona_call`, `vla_snapshot`, `vla_call`, `urdf_pose`, `isaac_snapshot`, `isaac_start`, `floorplan_twin`, `simulate_lidar_scan`, `plan_patrol_path`, `check_doorway_clearance`, and `robotcraft_skill_read`.
- [x] HTTP peers in `robotcraft-hal`: `yahboom-mcp` `:10892`, `loona-mcp` `:11069`, `vla-mcp` `:11024`, `isaac-mcp` `:11049`, `open-drone-mcp` `:11222` (health probe only).
- [x] Data-driven peer registry for the robotics fleet (overhaul plan Phase 2): 15 servers, audit log, claim gate, e-stop fan-out.
- [ ] MuJoCo and Gazebo clients. Isaac is health, scenes, and a confirmed job start.
- [x] Desktop `--smoke` runs status and exits. It does not open a window.

### Tier 3 - Desktop studio (`robotcraft-app`)
- [x] egui 0.37 workstation with `Ctrl+Wheel` zoom and an orbitable local viewport (including Yahboom rover and KEYi Loona `KY004` drawings).
- [x] 2D Apartment LIDAR Patrol Dojo (`dojo_ui.rs`), Yahboom deck, and VLA studio (with dataset episodes).
- [x] Teleop velocity sliders and a confirm checkbox.
- [x] Nori joint sliders drive URDF link frames, drawn as shaded STL meshes (Phase 3.5).

### Tier 4 - Craft Menu Bar Standard, Help Suite & Hardened Verification
- [x] Universal 8-menu bar (`File`, `Edit`, `View`, `Insert`, `Modify`, `Commands`, `Window`, `Help`) with `switch_on_hover`.
- [x] Mandatory Help suite (`Command Palette...`, `Keyboard Shortcuts...`, `Project Files & Docs...`, `Licenses & Notices...`, `About RobotCraft`, bundled skills).
- [ ] Fleet UI/UX Pattern 2 adherence: viewport-centric navigation, top button row mapped to View toggles, panel visibility managed via `View` / `Window`.
- [ ] Tofu Guard verification (100% font glyph coverage, zero tofu placeholder boxes).
- [x] Headless `--smoke` parity validation.
- [x] Standalone release binary packaging and NSIS installer (v0.3.0 shipped `robotcraft.exe`, `robotcraft-cli.exe`, `robotcraft-0.3.0-setup.exe`, mcpb, SHA256SUMS).
- [x] CI: fmt, clippy `-D warnings`, tests on Windows and Ubuntu.

## Overhaul (2026-12)

Phases 1 to 3 (hygiene, peer registry, depth) are tracked in [plans/ROBOTCRAFT_OVERHAUL_PLAN_2026-12-07.md](plans/ROBOTCRAFT_OVERHAUL_PLAN_2026-12-07.md).
