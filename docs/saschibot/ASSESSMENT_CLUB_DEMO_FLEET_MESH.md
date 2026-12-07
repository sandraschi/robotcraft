# Technical Assessment: Club Demo & Fleet Meshing Architecture

**Assessment Date:** 2026-10-28  
**Scope:** `rust-saschirob-mcp`, `overte-mcp`, `demo-vid-mcp`, `yahboom-mcp`  
**Verdict:** Production Ready for Rehearsal & Live Demonstration  

---

## 1. Subsystem Health & Test Parity

| Subsystem / Repo | Test Suite Status | Clippy / Ruff / Lint | Parity / Smoke Gate | Notes |
|---|---|---|---|---|
| **`rust-saschirob-mcp`** | 43/43 Passed | Clean (0 warnings, `#![deny(clippy::unwrap_used)]`) | 13/13 dispatches ok, 14/14 pages inventoried | Full Rust core, Feetech STS codecs, Egui Dashboard |
| **`overte-mcp`** | 9/9 Passed | Clean | Verified live against Overte 2026.04.1 | Route `/embed/saschirob-pendant` serving zero-CDN HTML |
| **`demo-vid-mcp`** | Validator Passed | Clean | `validate_script: True OK` | Script `saschirob-tu-wien-pitch.yaml` valid |
| **`vla-mcp`** | 63/63 Passed | Clean | Full test suite passed | Upstream `wall-x` / `wall-oss` bound to root |
| **`robotics-mcp` / `isaac-mcp`** | Stages 11 & 12 Verified | Clean | Python 3.12 exit 0 | Genie 4 & Cosmos WFM runners nominal |

---

## 2. Safety Interlock Assessment (Boomy Robocar)

```
[Presentation Desk Surface]
┌────────────────────────────────────────────────────────┐
│                                                        │
│     ┌──────────────┐         ┌────────────────────┐    │
│     │ Yahboom      │ ──────> │ A3 Projector Screen│    │
│     │ Boomy        │ Project │ (Tabletop)         │    │
│     │ (Micro-Proj) │         └────────────────────┘    │
│     └──────┬───────┘                                   │
│            │ Drive Speed Locked: 0.0 m/s               │
│            │ Warm Amber Profile: [255, 160, 40]        │
│            │ Patrol Car Alarm: STRICTLY FORBIDDEN      │
│            ▼                                           │
│    [Table Edge Cliff Safety Horizon]                   │
│                                                        │
└────────────────────────────────────────────────────────┘
```

- **Motor Hazard Mitigation:** The Yahboom Raspbot chassis features high-torque N20 DC geared motors. If commanded improperly, it could traverse off the presentation table. The `boomy_presenter.py` controller enforces an immutable table-edge lock by forbidding positive linear velocity and enforcing active brake holding torque.
- **Auditory/Visual Distraction Mitigation:** The onboard RGB lightstrip has a default demo mode that cycles red/blue police flashing accompanied by a piezobuzzer chirp. This has been completely bypassed in `boomy_presenter.py` and locked to a warm amber pulse ($0.5\text{ Hz}$).

---

## 3. Spatial UI / Fleet Meshing Assessment

- **QtWebEngine Compatibility:** Overte's `Web` entity runs embedded QtWebEngine. Modern heavy frontends using complex CSS Grid, Tailwind 4 dynamic variables, or heavy WASM bundles can occasionally flicker in VR. The `/embed/saschirob-pendant` implementation was intentionally crafted using pure semantic HTML5, zero CDN calls, and flexbox/grid primitives that render reliably across all Chromium/QtWebEngine versions.
- **Decoupled Architecture:** No state is duplicated between `overte-mcp` and `rust-saschirob-mcp`. The in-world teach pendant sends event intents; the Rust core handles real-time kinematics and broadcast frames.

---

## 4. Hardware Sizing & Power Budget (TU Wien Demo Rig)

| Rail | Device | Nominal Current | Max Peak | Power Draw | Supply Source |
|---|---|---|---|---|---|
| **24V Main** | Saschirob Actuator Bus (Simulated / Demo) | 1.8 A | 12.0 A | 45 W - 280 W | 25.6V LiFePO4 (512 Wh) |
| **12V Aux** | Yahboom Boomy Chassis + Jetson/Pi | 1.2 A | 2.5 A | 14.4 W - 30 W | 3S 18650 Li-ion onboard |
| **5V Aux** | Micro-Projector (USB-C) | 1.5 A | 2.0 A | 7.5 W - 10 W | USB-C 5V PD Battery Pack |
| **Host Rig** | GPD Duo Laptop (Ryzen 8840U) | - | - | 35 W - 65 W | 100W GaN Wall Charger |
| **eGPU Rig** | GPD G2 (MCIO 8i) + RTX 3090/4060Ti | - | - | 160 W - 350 W | Built-in 800W Gold PSU |

---

## 5. Final Readiness Verdict

The system is verified and hardened. Rehearsal script [`scripts/rehearse_club_demo.py`](https://github.com/sandraschi/rust-saschirob-mcp/scripts/rehearse_club_demo.py) runs synchronously with zero divergence, and the presentation materials align precisely with the audience expectations of the TU Wien Student Robotics Club.
