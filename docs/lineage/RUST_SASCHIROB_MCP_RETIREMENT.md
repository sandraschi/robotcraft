# Retirement: rust-saschirob-mcp

**Decision:** [2026-12-04 fleet session](https://github.com/sandraschi/mcp-central-docs/blob/main/operations/session-log/2026-12-04-1039_agy_rust-archive-and-plex-decisions.md) - all `rust-*` MCP repos superseded by ArtCraft apps.

| Item | Value |
|------|--------|
| GitHub tombstone | `sandraschi/rust-saschirob-mcp` (private, **archived**) |
| Final ingest SHA | `f272d6c` (PDU electronics commit); local read-only checkout may differ until pulled |
| Local checkout | `rust-saschirob-mcp` in the repos folder - **read-only reference** (`READONLY_CHECKOUT.md`) |
| Primary successor | **robotcraft** (robot studio, Saschibot fixture, CAD plan metadata) |
| PCB successor | **boardcraft** (`electronics/saschirob-pdu/`, demo `saschirob-pdu-01`) |

## Ingest map (nothing deleted on GitHub)

| Former path | Live location | Status |
|-------------|---------------|--------|
| `electronics/saschirob-pdu/` | `boardcraft/electronics/saschirob-pdu/` | **Canonical** (2026-12-05) |
| `docs/ELECTRICAL_POWER_SCHEMATIC.md` | `boardcraft/docs/saschirob/` | Copied |
| `models/fabrication/` | robotcraft `assets/saschibot/fabrication/` | **Copied** 2026-12-07 (see `assets/saschibot/PROVENANCE.md`); `GetRobotCadPlan` updated |
| `models/` (URDF, GLB, FreeCAD skeleton, BOM, makerspace plan) | robotcraft `assets/saschibot/models/` | **Copied** 2026-12-07 (was not in this map) |
| `models/fabrication/stl/vredeman-palace-cad/` | tombstone in archived repo @ commit after `df57aad` | Vredeman palace CAD/Blender/FreeCAD; ingest to robotcraft when needed |
| `simulation/` | robotcraft `simulation/saschibot/` | **Copied** 2026-12-07 (MuJoCo, Godot, Unity, Overte, viewer) |
| `crates/`, `mcpb/`, MCP tools | robotcraft core `saschibot_spec` | `*_status` design data ported 2026-12-07; servo tools not ported (serial transport, outside the cockpit design) |
| `docs/` (PRD, BOM, demo) | robotcraft `docs/saschibot/` | **Copied** 2026-12-07 |

## RobotCraft today

- Aliases `saschirob` / `saschi` → `saschibot` in `robotcraft-core`.
- `GetRobotCadPlan` still cites `rust-saschirob-mcp/models/fabrication` until phase 2 copies assets.

## Do not

- Edit KiCad or fleet docs in the archived repo (use boardcraft).
- Un-archive GitHub for routine work (brief un-archive only for tombstone pushes).
- Delete the GitHub repo (loses history and provenance).

## Optional bare mirror

```powershell
git clone --mirror https://github.com/sandraschi/rust-saschirob-mcp.git <repos>\_archives\git-mirrors\sandraschi-rust-saschirob-mcp.git
```