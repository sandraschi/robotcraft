# saschirob dojo - Unity project

Minimal-friction Unity home for the robot. No Library/ committed; Unity
generates it on first open (a few minutes, one time).

## Open it

1. Unity Hub → Add → open this folder (`simulation/unity/saschirob`).
   Pinned editor: **6000.2.14f1** (installed on Goliath; Hub offers it).
2. The `saschirob-dojo` scene opens by itself (`OpenDojoOnLoad.cs`):
   the FBX robot + directional light + main camera. Press Play to look around.

Or from the L3 app: Models & Environs → Unity3D → **Start** (Hub),
**Spawn rob** (editor straight into the dojo scene).

## VRChat world prop

1. Install the VRChat Creator Companion (VCC), add the **VRCSDK3 Worlds**
   package to this project.
2. Unity menu → VRChat SDK → Build & Publish for Windows.

## Refresh after a regen

`saschirob.fbx` here is a copy of `../../../models/gltf/saschirob.fbx`
(one dims source: `models/`). After regen, copy it over and reopen -
the scene references it by GUID, so placement survives.

## Notes

- Built-in Render Pipeline on purpose: zero package downloads, opens
  everywhere. Switch to URP via Package Manager for VRChat polish.
- `OpenDojoOnLoad.cs` only fires when no scene is open; delete it once
  you have your own startup flow.
