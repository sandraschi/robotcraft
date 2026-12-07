# Environs: saschirob everywhere (whole hog)

**Status:** 2026-10-26. What runs where, what the handoff is, what's honest.
Surfaced live since 0.8.3: L3 `Models & Environs` page (presence badges + Reveal/Copy/Open per artifact) + `environs.status` MCP tool + `environs-status` CLI.
Since 0.8.5: per-row **Start** (detached GUI/viewer) + **Spawn** (load the robot: headless inspect where possible, GUI load otherwise) + **Copy cmd** for manual flows - all probed on this machine, buttons only where the handler exists.

| Environ | Artifact | State (2026-10-26) | How |
|---|---|---|---|
| **MuJoCo** | `simulation/mujoco/saschirob.xml` (+ `_exceed`) | ✅ Start (viewer) + Spawn (headless inspect) live | Start: mujoco-mcp venv python `viewer.launch_from_path`; Spawn: headless `nq/nu/nbody/njnt` report into the status line |
| **Isaac Sim** | `models/saschirob.urdf` | 🟡 Import-ready, needs their app | All 28 links carry mass + box-approx inertia (added for importer compat); real CAD inertias pending |
| **Gazebo** | `models/saschirob.urdf` | 🟡 Import-ready + Copy cmd | Same file, mimic tag honored, `gz sdf -p`; the Copy-cmd button gives the WSL line |
| **Unity3D** | `simulation/unity/saschirob/` (FBX + dojo scene) | ✅ Start (Hub) + Spawn (dojo project) live | Pinned 6000.2.14f1, no packages (Built-in RP); scene pre-places the FBX + light + camera, `OpenDojoOnLoad.cs` opens it on first load; batchmode-verified import. VRCSDK via VCC for world props |
| **Overte** | `simulation/overte/README.md` | 🟡 Recipe, app absent here | Serve `models/gltf/` over LAN (`py -m http.server`) and paste the URL into a Model entity; no invented schema committed |
| **Resonite** | `models/gltf/saschirob.glb` | ✅ Start live; Spawn is in-world | Steam install found; drag the GLB into a world (physics stays in MuJoCo/Isaac) |
| **Godot 4** | `simulation/godot/saschirob/` (project + GLB) | ✅ Start + Spawn live | Start opens the persistent project in the editor; Spawn runs `--headless --import` on it and reports (rc=0 verified). Throwaway gate still in `import_test.py` |
| **VRChat** | `models/gltf/saschirob.fbx` | 🟡 World-prop handoff, needs their app | FBX exported from the validated import; needs Unity + VRCSDK (their app) as world prop |
| **Blender** | `models/gltf/blender_roundtrip.py` | ✅ Start + Spawn live | Start opens Blender 4.4; Spawn headless-imports the GLB and reports the object count (36) |
| **FreeCAD** | `models/freecad/*.FCStd` | ❌ Absent on this machine | 26 objects + params spreadsheet; Start/Spawn enable automatically once FreeCAD 1.1.x is installed |

## Rules of the hog

1. **One dims source.** Every artifact regenerates from `generate_models.py`
   (+ `skeleton.py`, `build_glb.py`). A fix in one environ is a regen away
   from all environs - never patch an output by hand. The Unity/Godot
   project folders hold *copies* of the GLB/FBX with a refresh note, not forks.
2. **Presence ≠ physics.** Social VR gets a good-looking static guest; physics
   lives in MuJoCo/Isaac/Gazebo. Conflating them is how projects stall.
3. **No env-specific forks.** `--variant exceed` covers muscle differences;
   everything else is the same robot or it isn't the same robot.
4. **Executed-here vs prepared.** MuJoCo runs in this repo's CI-equivalent
   (`smoke.py`). Isaac/Gazebo/VRChat/Godot are *prepared and documented* -
   they need their apps, which don't live on this machine session.
