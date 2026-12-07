# saschirob dojo - Godot project

Persistent Godot home for the robot. `saschirob.glb` is a copy of
`../../../models/gltf/saschirob.glb` (one dims source: `models/`);
refresh it after a regen.

- **Start** (L3 app or `godot --editor --path .`): opens this project,
  robot in the FileSystem dock, drag it into a scene.
- **Spawn rob** (L3 app): `godot --headless --path . --import` and
  reports the import result.
- Gate version lives in `../import_test.py` (throwaway temp project,
  asserts the import lands in `.godot/imported/`).
