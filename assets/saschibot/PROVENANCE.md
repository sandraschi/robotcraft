# Saschibot assets: provenance

Copied on 2026-12-07 from the archived `sandraschi/rust-saschirob-mcp` (read-only checkout at
commit `a1a4d4c`), as listed under "planned, not copied yet" in
`docs/lineage/RUST_SASCHIROB_MCP_RETIREMENT.md`. Same licence as the source: MIT OR Apache-2.0.

| Source path | Here |
|---|---|
| `models/fabrication/` | `assets/saschibot/fabrication/` |
| `models/` (URDF, GLB, FBX, FreeCAD skeleton, generators, BOM, makerspace plan) | `assets/saschibot/models/` |
| `simulation/` (MuJoCo, Godot, Unity, Overte, viewer) | `simulation/saschibot/` |
| `docs/` | `docs/saschibot/` |

Changes made while copying (fleet rules), nothing else edited:

- the em dash character was replaced by a hyphen in 24 text files;
- machine paths in 9 docs were rewritten: local `file://` links into the author's repos
  folder now point to `https://github.com/sandraschi/<repo>`, and the author's drive prefix
  was dropped so each path reads repo-relative.

Not copied:

- `models/fabrication/stl/vredeman-palace-cad/` and `vredeman_palace2.sc` (about 4.8 MB): a
  palace building model, not Saschibot. It stays in the archived repo; copy it when needed.
- `crates/`, `mcpb/`: the servo tools (`servo_read`, `servo_write`, `servo_ping`,
  `servo_protect`) are a serial transport, which RobotCraft does not carry by design. The
  `*_status` tools returned design data; RobotCraft serves the same as `saschibot_spec`.
- `electronics/` and the power schematic live in boardcraft.
