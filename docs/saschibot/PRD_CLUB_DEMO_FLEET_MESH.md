# Product Requirements Document (PRD): TU Wien Club Demo & Fleet Meshing

**Document ID:** PRD-SASCHIROB-CLUB-01  
**Status:** Approved & Implemented  
**Date:** 2026-10-28  
**Authors:** Sandra & Steve (Vienna Open Humanoid Initiative)  
**Target Milestone:** TU Wien Student Robotics Club Live Demonstration (Karlsplatz, Vienna)

---

## 1. Executive Summary & Problem Statement

Humanoid robotics research faces an acute accessibility chasm: commercial humanoids (such as the Unitree G1 demonstrated by Dr. Astrid Weiss at Karlsplatz) command price tags between €30,000 and €50,000, placing personal hardware experimentation out of reach for students and independent makers.

**The Solution:** Saschirob is an open-hardware, rolling, telescoping bimanual humanoid with a total open BOM of ~€1,400, reproducible using Vienna's public maker infrastructure (Happylab 1020, TMW techLAB, Metalab 1010).

**The Fleet Meshing Challenge:** While physical humanoid assembly proceeds across maker labs, how do we demonstrate and control the robot with compelling fidelity? The presentation meshes:
1. A physical **Yahboom Boomy tabletop robocar** acting as the charming, safe master of ceremonies with a mounted micro-projector.
2. A **Dual-GPU Workstation / GPD Duo + GPD G2 eGPU** running the native `saschirob-app` egui dashboard.
3. A **Tri-Tier Virtual Dojo** with in-world spatial immersion in **Overte OpenXR** (featuring a diegetic floating Teach Pendant), verified in **MuJoCo 3.x 50 Hz active inference physics**.

---

## 2. Key User Personas

| Persona | Role | Core Requirement |
|---|---|---|
| **Club Student / Maker** | Poor-ish engineering student | Wants to build a real humanoid without selling a kidney; needs open CAD, laser cut DXF, and €1,400 BOM. |
| **Academic Researcher** | Robotics Lab member (HCI / ACIN) | Needs rigorous physics verification, Laplace Active Inference compliance, and ROS 2 / URDF consistency. |
| **VR / Teleoperation Enthusiast** | Spatial computing member | Wants 6-DoF OpenXR telepresence in Overte / Resonite for Pico 4 without vendor lock-in. |
| **Demo Presenters (Sandra & Steve)** | Presenters | Need a foolproof, zero-panic live demo (no robocar falling off the table, no police sirens, instant model spawn). |

---

## 3. Hardware Architecture & Prop Topology

| Component | Hardware Specification | Purpose |
|---|---|---|
| **Presenter Bot** | Yahboom Raspbot v2 (Boomy) | Master of ceremonies on presentation table. 2-DOF PTZ gimbal, micro-projector mount, downward cliff sensors. |
| **Projection Surface** | A3 tabletop rigid projector screen | Displays Vincent Price slides and CAD diagrams directly on the desk. |
| **Presenter Laptop** | GPD Duo (Dual 13.3" OLED screens) | Screen 1: Overte 3D Interface / Headset view. Screen 2: `saschirob-app` egui real-time telemetry console. |
| **Compute Accelerator** | GPD G2 open-frame eGPU dock (MCIO 8i) | Hosts RTX 3090 (24GB) or RTX 4060 Ti 16GB for local parallel simulation and Cosmos WFM rollouts. |
| **VR Headset** | Pico 4 Enterprise / PCVR | 6-DoF OpenXR spatial inspection of Saschirob twin and in-world teach pendant. |

---

## 4. Software & Fleet Meshing Requirements

### 4.1 Boomy Presenter Safety Constraints
- **REQ-B01 (Table-Edge Anti-Fall Lock):** Drive motors MUST be locked to velocity $0.0\text{ m/s}$ during presentation mode. CLI override required for any physical displacement.
- **REQ-B02 (Dignified Lighting Lock):** Lightstrip MUST be locked to warm theatrical amber (`[255, 160, 40]`) or cyan. The flashing `patrol_car` strobe and buzzer are strictly disarmed.
- **REQ-B03 (PTZ Bounded Range):** PTZ camera gimbal pitch clamped between $-10^\circ$ and $+25^\circ$; pan clamped between $-40^\circ$ and $+40^\circ$.
- **REQ-B04 (Voiceover Cadence):** Narrates the 8-segment pitch in a theatrical Vincent Price cadence via `speech-mcp` or onboard audio.

### 4.2 Overte Spatial In-World Teach Pendant
- **REQ-O01 (Diegetic Surface):** Spawns an interactive `Web` entity (`sourceUrl: http://127.0.0.1:11110/embed/saschirob-pendant`) parented to `saschirob.glb`.
- **REQ-O02 (Touch & Laser VR Interaction):** High-contrast UI with tactile targets ($400\times 520\text{ px}$) operable via Pico 4 laser pointers or desktop mouse clicks.
- **REQ-O03 (Decoupled Routine Dispatch):** Button clicks dispatch `Standby`, `High Shelf Reach`, `Table Clear`, `Autodock`, `Compliance Dance`, and `EMERGENCY STOP`.

### 4.3 Native `saschirob-app` (Egui)
- **REQ-S01 (Hero Multi-Environ Target Banner):** Displays all 12 supported target worlds with hoverable physics badges.
- **REQ-S02 (One-Click Dojo Launcher):** Direct execution of MuJoCo dance GUI, headless telemetric checks, Godot 3D, and Overte model handoffs.
- **REQ-S03 (Zero-Panic Hardware Parity):** All 13 dispatches and 14 pages verified via `--smoke` test.

---

## 5. Success Metrics & Demonstration Acceptance

1. **Safety:** Boomy robocar completes the entire 7-minute rehearsal without moving toward the table edge or activating police strobes.
2. **Latency:** One-click launch of MuJoCo passive viewer responds in $< 1.0\text{ s}$.
3. **VR Interactivity:** Overte teach pendant responds to laser-pointer clicks within $< 50\text{ ms}$.
4. **Reproducibility:** Audience members can scan the on-screen QR code and immediately access open DXF/STEP files and BOM spreadsheet.
