# models/ - one robot, every format, zero hand-editing

All files here are **generated** (except this README and the plans). Edit the
dims, re-run, commit. Never hand-fix an output.

| File | Made by | Opens with |
|---|---|---|
| `saschirob.urdf` | `generate_models.py` | Isaac Sim, Gazebo, any URDF tooling (30 links / 29 joints, 4 corner casters, primitives + box inertias) |
| `../simulation/mujoco/saschirob.xml` | `generate_models.py` | MuJoCo - `smoke.py` gate + `10_mujoco_active_inference_closed_loop.py` (6 IMU/lift sensors, 4 casters, telescopic contact exclusion) |
| `../../isaac-mcp/scenes/saschibot_sim.usda` | `isaac-mcp::convert_urdf_to_usd` | NVIDIA Isaac Sim 4.x/5.x & Newton/Warp (full rest-pose FK, `PhysicsArticulationRootAPI`, `PhysicsDriveAPI`) |
| `freecad/skeleton.py` → `saschirob_skeleton.FCStd` | `freecadcmd.exe` | FreeCAD 1.1.1 (26 objects + `params` spreadsheet) |
| `gltf/build_glb.py` → `saschirob.glb` + `blender_roundtrip.py` → `saschirob.fbx` | Y-up enforced on write (Z-up authoring converted); 28/28 import gate in Blender 4.4 | Unity3D (VRCSDK world prop) / Resonite / Overte / Godot / VRChat(world prop) + `docs/parity/models/saschirob.png` thumbnail |
| `simulation/godot/import_test.py` | temp project + `--headless --import` | Godot 4.4 accepts the GLB (lands in `.godot/imported/`) |
| `MAKERSPACE_PLAN.md` | hand-written | Where each job gets built (Vienna 4-site split: TMW techLAB, Happylab 1020, Metalab 1010, Home Bench) |
| `BOM_SOURCING.md` | hand-written | 5-channel PRC-to-Vienna procurement playbook (`prc-shopping-mcp`), IOSS/Triangle Air/Railway DDP, local Vienna supply |
| `fabrication/` | `generate_fabrication_pack.py` | **P6 CAD Package:** 4× 2D `.dxf` + `.svg` sheets (`680×540 mm` base deck, `280×280 mm` mast flange, `180×110 mm` visor, `600×600 mm` dock) + 6× watertight binary `.stl` print files |

## Dims authority

`generate_models.py::D` and `freecad/skeleton.py::D` carry the same numbers
(meters vs mm). If they disagree, the generator wins and the macro gets
re-stamped. Key figures: `68×54 cm` forward-biased anti-tip base (`+50 mm` offset, `651 mm` outer wheel stance with `200 mm` wheels + 4× `80 mm` casters on a `590×470 mm` support polygon), `0.70 m` lift (`0.5x` middle stage), `0.55 m` arms, `84 mm` gripper stroke, `130×210×150 mm` landscape head, dock pad at `x=-0.85`.

## Sim matrix

- **MuJoCo:** `saschirob.xml` - free-floating base, position actuators, stow +
  reach keyframes. Gate: `simulation/mujoco/smoke.py` (loads, 1000 steps
  finite, nothing below floor). Dock station rides along as a static body.
- **Isaac / Gazebo:** `saschirob.urdf` - same tree, mimic tag on stage3, no
  ros2_control transmissions yet (Tier: bench work, not this folder).
- **Resonite / Overte:** `saschirob.glb` - zero-pose, dock included so the
  dojo corner already has a home base. No rig, no animations, v0.

## v0 honesty list

Primitives only. No inertias from CAD (defaults). Register map unverified
against the STS manual. Base mobility untested (freejoint present, no drive).
Auto-dock is a plan (`dock.status`), not a behavior.
