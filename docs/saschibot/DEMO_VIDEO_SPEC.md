# Saschirob TU Wien Demo Video Specification

**Purpose:** Comprehensive video choreography and production blueprint for the upcoming TU Wien Student Robotics Club demonstration (Karlsplatz, Vienna).

---

## 1. Concept & Narrative Arc

- **Protagonist / Presenter:** Yahboom Boomy robocar mounted with an ultra-compact micro-projector, positioned prominently on the demo table.
- **Audience:** TU Wien robotics club students, researchers, makers, and enthusiasts.
- **Narrative Hook:** Contrast the unattainable €50,000 commercial humanoid (Dr. Astrid Weiss's Unitree G1 demonstration at Karlsplatz last July) against an open, reproducible, €1,400 humanoid that students can assemble locally across Vienna's makerspaces.
- **Theatrical Tone:** Vincent Price-adjacent voiceover (charismatic, erudite, slightly dramatic cadence).

---

## 2. Production Pipeline (`demo-vid-mcp`)

The video is fully authored and validated within [`demo-vid-mcp`](file:///D:/Dev/repos/demo-vid-mcp) via:
- **Choreography Script:** [`demo-vid-mcp/data/scripts/saschirob-tu-wien-pitch.yaml`](file:///D:/Dev/repos/demo-vid-mcp/data/scripts/saschirob-tu-wien-pitch.yaml)
- **Voiceover Synthesis:** `speech-mcp` (voice: `onyx` or `heart` with theatrical prosody)
- **Visual Capture:** Playwright high-resolution DOM recording / OBS Studio window capture (1080p, 60fps)
- **Audio Mixing:** Background atmospheric music + synchronized mechanical servo sound effects

---

## 3. Shot-by-Shot Storyboard

| Shot | Duration | Visual Capture | Audio & Voiceover |
|---|---|---|---|
| **01. The Hook** | 12s | Wide shot of Karlsplatz TU Wien pavilion, cutting to table with Yahboom Boomy robocar | *"Good evening, fellow roboticists of Karlsplatz... Cast your minds back to last July..."* |
| **02. The Reality Check** | 10s | Yahboom Boomy tilts camera upwards, projector shines onto tabletop A3 screen displaying €50k Unitree G1 slide | *"Exquisite, was it not? And priced at a modest fifty thousand euros. Tell me... how many of you have fifty thousand euros in your dorm room?"* |
| **03. The Answer: Saschirob** | 15s | Cut to GPD Duo dual-screen display running `saschirob-app` egui dashboard | *"Neither do we. Which is why Steve and I refuse to wait for commercial monopolies. Behold... Saschirob."* |
| **04. Vienna 4-Site Build** | 18s | Dashboard Makerspace page showing Happylab 1020 (laser/CNC deck), TMW techLAB (FDM arms), Metalab 1010 (bus debug) | *"A rolling, telescoping, bimanual open-hardware humanoid with a total BOM of fourteen hundred euros..."* |
| **05. Pure Rust Core & STS Bus** | 16s | Real-time Feetech STS serial packet telemetry; 1 Mbps sync write/read frame decoding | *"Notice our pure Rust core running at one megabit per second. Zero garbage collection pauses. Sub-millisecond broadcast frames..."* |
| **06. Multi-Environ Hero** | 20s | Zoom on Dashboard Hero: *"Spawns in: MuJoCo, Isaac Lab, NVIDIA Cosmos, DeepMind Genie 4, Godot 4, Unity3D, Overte, Resonite..."* | *"And before a single millimeter of aluminum is milled... Saschirob lives across an entire Tri-Tier Virtual Dojo."* |
| **07. MuJoCo Compliance Dance** | 24s | One-Click Action launch: MuJoCo 3.x passive viewer pops up with Saschirob performing bimanual wave and mast elevation | *"Watch as MuJoCo executes our fifty-hertz Laplace active inference compliance dance... three-stage column lifting to 1.85m..."* |
| **08. Call to Action** | 15s | Tabletop wide shot: Boomy nods and pans projector to the club audience; QR code to GitHub repo displayed | *"Every DXF, every FreeCAD spreadsheet, every model is open. You only need an open bus, a makerspace pass... and the courage to build."* |

---

## 4. Execution & Playback Command

To execute the automated pipeline and compile the finished MP4 with synchronized subtitles (.vtt):

```powershell
# Using demo-vid-mcp runner
d:\Dev\repos\demo-vid-mcp\.venv\Scripts\python.exe -m demo_vid_mcp --generate --script d:\Dev\repos\demo-vid-mcp\data\scripts\saschirob-tu-wien-pitch.yaml
```
