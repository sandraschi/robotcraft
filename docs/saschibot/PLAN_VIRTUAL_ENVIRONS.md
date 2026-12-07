# PLAN - Virtual Environs: Running Saschirob Everywhere

**Status:** work in progress - MuJoCo is ground truth on this machine; everything else is
an import-ready handoff of varying maturity. The source of truth is code:
`crates/saschirob-core/src/environs.rs` (`table()` + `find_handler()` + `plan()`).
The app's Models & Environs page renders that matrix live with per-row FOUND/MISSING -
**run `environs_status` (or open the page) before believing anything below.**
One dims source generates all formats: `python models/generate_models.py`
→ URDF + MuJoCo XML + GLB/FBX + FreeCAD + Godot/Unity projects. Never hand-edit outputs.

## What runs on Goliath today

- [x] **MuJoCo (ground truth).** Needs `D:\Dev\repos\mujoco-mcp\.venv` python. Smoke: `py simulation/mujoco/smoke.py` (1000 steps). Dance GUI: `py simulation/mujoco/dance.py`; headless: `--headless --steps 500`. App buttons do exactly this.
- [x] **Blender 4.4.** `C:\Program Files\Blender Foundation\Blender 4.4\blender.exe` or PATH. Spawn runs `models/gltf/blender_roundtrip.py` (this gate once caught the Y-up bug).
- [x] **Web viewer (no install).** Open `web/viewer_3d.html` - Three.js orbit/PBR/posture presets; `simulation/viewer/index.html` redirects to it.
- [ ] **Godot 4.** Needs `godot.exe` on PATH. Persistent project at `simulation/godot/saschirob/` (opens in editor via app Start); Spawn runs `simulation/godot/import_test.py` headless (`--headless --import`). Next: confirm the persistent project exists on a fresh clone.
- [ ] **Unity.** Needs Unity Hub + Editor `6000.2.14f1`. Start opens Hub; Spawn opens `simulation/unity/saschirob/` (URP + VRCSDK scaffold). Next: open the scaffold once and record what breaks.
- [ ] **Overte.** Needs `Interface.exe`. Static guest: drag `models/gltf/saschirob.glb` into a domain (dock corner included). Pendant: `overte-mcp` `/embed/saschirob-pendant` on port 11110.
- [ ] **Resonite.** Needs Steam install. Same GLB drag-in; 28/28 nodes verified Y-up.
- [ ] **FreeCAD.** **Absent on Goliath** (`FreeCAD.exe` not found). Install 1.1.x, then open `models/freecad/saschirob_skeleton.FCStd` (26 objects + params sheet). Regen via `skeleton.py`, never hand-fix.
- [ ] **Isaac Sim / Gazebo.** Pure handoffs, need their apps (Isaac 4.x/5.x + `isaac-mcp` USD stage; Gazebo needs Linux/WSL: `gz sdf -p models/saschirob.urdf`). No local verification yet.
- [ ] **VRChat.** Via Unity + VRCSDK as world prop only - avatar rig is explicitly NOT v0.
- [ ] **Genie 4 / Cosmos.** Doc pointers to `robotics-mcp` runners, no local runs. Treat as roadmap, not capability.

## How to add the next environ

1. Add the artifact to `generate_models.py` (dims stay the single source).
2. Add a row to `environs.rs::table()` with an honest `state`, a `need` hint, and `handler: "none"` until a launcher exists (dead buttons fail the repo's own test: `every_row_has_a_story_when_nothing_is_installed`).
3. Wire Start/Spawn in `plan()` + app buttons; headless-capturable Spawn preferred.
4. Record the run here with a date.

## Bringup log

| Date | Environ | Result |
|------|---------|--------|
| - | MuJoCo dance/smoke | green (CI gate) |
| 2026-10-29 | web/viewer_3d.html | ships in repo, opens |
| - | everything else | unverified on Goliath - first verification is the work |
