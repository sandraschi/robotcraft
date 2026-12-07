# Implementation & Execution Plan: TU Wien Club Demo Fleet Mesh

**Document ID:** PLAN-SASCHIROB-CLUB-01  
**Target Milestone:** T-Minus 2 Weeks to Club Presentation  
**Status:** In Execution (Phases 1-4 Complete, Phase 5 Rehearsal Active)

---

## 1. Work Breakdown Structure (WBS)

```mermaid
flowchart TD
    subgraph Phase 1: Physical Boomy Safety & Control
        A1[boomy_presenter.py Safety Lock] --> A2[Table-Edge Motor Disarm]
        A2 --> A3[Theatrical Lighting Lock - Anti-Police]
        A3 --> A4[PTZ Projector Gimbal Calibration]
    end

    subgraph Phase 2: Overte Diegetic Web UI Mesh
        B1[teach_pendant.py HTML Generator] --> B2[overte-mcp /embed/saschirob-pendant Route]
        B2 --> B3[saschirob-overte-twin.js In-World Spawner]
        B3 --> B4[QtWebEngine VR Laser Interaction Test]
    end

    subgraph Phase 3: Dashboard & Physics Dojo
        C1[saschirob-app Egui Hero Overhaul] --> C2[Multi-Environ Action Launcher]
        C2 --> C3[simulation/mujoco/dance.py 50Hz Dance]
        C3 --> C4[Cargo Clippy & Test Parity Gate]
    end

    subgraph Phase 4: Master Rehearsal & Media
        D1[rehearse_club_demo.py Automated Suite] --> D2[demo-vid-mcp Script Validation]
        D2 --> D3[A3 Desktop Projection Test]
        D3 --> D4[Steve GPD Duo Screen 1/2 Calibration]
    end

    Phase 1 --> Phase 4
    Phase 2 --> Phase 4
    Phase 3 --> Phase 4
```

---

## 2. Phase-by-Phase Execution Status

### Phase 1: Physical Boomy Tabletop Controller (`rust-yahboom-mcp` & `yahboom-mcp`)
- [x] Create [`scripts/boomy_presenter.py`](https://github.com/sandraschi/rust-saschirob-mcp/scripts/boomy_presenter.py).
- [x] Implement hardware table-edge anti-drop guard (velocity clamp to $0.0\text{ m/s}$).
- [x] Lock lightstrip to warm amber profile (`[255, 160, 40]`), strictly forbidding `patrol_car` strobe.
- [x] Implement PTZ micro-projector tilt/pan routines (`align_projector(0, 14.0)`).
- [x] Verify standalone execution (`py scripts/boomy_presenter.py --check-safety --demo-speech`).

### Phase 2: Overte Diegetic Spatial Teach Pendant (`overte-mcp`)
- [x] Author [`src/overte_mcp/teach_pendant.py`](https://github.com/sandraschi/overte-mcp/src/overte_mcp/teach_pendant.py) with zero-CDN responsive dark UI.
- [x] Add `@app.get("/embed/saschirob-pendant")` route to [`overte-mcp/src/overte_mcp/http_server.py`](https://github.com/sandraschi/overte-mcp/src/overte_mcp/http_server.py).
- [x] Author [`overte-mcp/scripts/saschirob-overte-twin.js`](https://github.com/sandraschi/overte-mcp/scripts/saschirob-overte-twin.js) for in-world GLB model + Web entity parenting.
- [x] Verify `overte-mcp` test suite (9/9 tests passing).

### Phase 3: `saschirob-app` Dashboard & MuJoCo Compliance Dance
- [x] Redesign [`crates/saschirob-app/src/app.rs`](https://github.com/sandraschi/rust-saschirob-mcp/crates/saschirob-app/src/app.rs) Dashboard with full Vienna Open Humanoid concept hero.
- [x] Add `"Spawns in: MuJoCo, Isaac Lab, NVIDIA Cosmos, DeepMind Genie 4, Godot 4, Unity3D, Overte, Resonite..."` interactive badge row.
- [x] Implement 5-row One-Click Dojo Action Launcher with explicit starter texts (*"What is this demonstrating?"*).
- [x] Create [`simulation/mujoco/dance.py`](https://github.com/sandraschi/rust-saschirob-mcp/simulation/mujoco/dance.py) (18-actuator sinusoidal active inference compliance dance).
- [x] Pass all gates: `cargo clippy` (0 warnings), `cargo test` (43 passed), `cargo run -p saschirob-app -- --smoke` (13/13 dispatches ok, 14/14 pages).

### Phase 4: Master Rehearsal & Pitch Automation
- [x] Create [`scripts/rehearse_club_demo.py`](https://github.com/sandraschi/rust-saschirob-mcp/scripts/rehearse_club_demo.py) covering all 6 demo acts.
- [x] Author [`demo-vid-mcp/data/scripts/saschirob-tu-wien-pitch.yaml`](https://github.com/sandraschi/demo-vid-mcp/data/scripts/saschirob-tu-wien-pitch.yaml) and validate via `validate_script`.
- [x] Create storyboard spec [`docs/DEMO_VIDEO_SPEC.md`](https://github.com/sandraschi/rust-saschirob-mcp/docs/DEMO_VIDEO_SPEC.md).
- [x] Complete end-to-end rehearsal walk with 100% exit code 0.

---

## 3. Contingency & Fallback Matrix

| Failure Mode | Detection | Automated / Presenter Fallback |
|---|---|---|
| **Club Wi-Fi Unstable / Offline** | Pre-flight ping fails | All servers (`saschirob-mcp`, `overte-mcp`, `yahboom-mcp`) run on local loopback `127.0.0.1`. No WAN access required. |
| **Overte Interface Fails to Start** | Exe missing or GPU busy | Fallback to desktop Godot 3D view or browser WebXR / Three.js glb viewer. |
| **Physical Boomy Battery Low** | Pre-flight voltage $< 10.5\text{V}$ | Plug Boomy into desktop USB-C 12V PD power bank; keep motors disarmed. |
| **Micro-Projector Focus Blur** | Manual inspection | Use manual focus ring on micro-projector; fallback display directly on GPD Duo Screen 1. |
| **Servo Bus Packet Loss** | Feetech checksum error | Pure Rust core automatically drops to Demo Emulation Mode without crashing. |
