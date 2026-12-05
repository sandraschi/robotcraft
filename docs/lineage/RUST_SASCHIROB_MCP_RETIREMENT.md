# Retirement: rust-saschirob-mcp

**Decision:** [2026-12-04 fleet session](https://github.com/sandraschi/mcp-central-docs/blob/main/operations/session-log/2026-12-04-1039_agy_rust-archive-and-plex-decisions.md) - all `rust-*` MCP repos superseded by ArtCraft apps.

| Item | Value |
|------|--------|
| GitHub tombstone | `sandraschi/rust-saschirob-mcp` (private, **archived**) |
| Final ingest SHA | `f272d6c` (PDU electronics commit); local read-only checkout may differ until pulled |
| Local checkout | `D:\Dev\repos\rust-saschirob-mcp` - **read-only reference** (`READONLY_CHECKOUT.md`) |
| Primary successor | **robotcraft** (robot studio, Saschibot fixture, CAD plan metadata) |
| PCB successor | **boardcraft** (`electronics/saschirob-pdu/`, demo `saschirob-pdu-01`) |

## Ingest map (nothing deleted on GitHub)

| Former path | Live location | Status |
|-------------|---------------|--------|
| `electronics/saschirob-pdu/` | `boardcraft/electronics/saschirob-pdu/` | **Canonical** (2026-12-05) |
| `docs/ELECTRICAL_POWER_SCHEMATIC.md` | `boardcraft/docs/saschirob/` | Copied |
| `models/fabrication/` | robotcraft (planned) `assets/saschibot/` | Update `GetRobotCadPlan` paths |
| `models/fabrication/stl/vredeman-palace-cad/` | tombstone in archived repo @ commit after `df57aad` | Vredeman palace CAD/Blender/FreeCAD; ingest to robotcraft when needed |
| `simulation/` | robotcraft (planned) `simulation/saschibot/` | Not copied yet |
| `crates/`, `mcpb/`, MCP tools | robotcraft-hal + MCP (planned) | Use archived binary or lineage SHA until port |
| `docs/` (PRD, BOM, demo) | robotcraft (planned) `docs/saschibot/` | Not copied yet |

## RobotCraft today

- Aliases `saschirob` / `saschi` → `saschibot` in `robotcraft-core`.
- `GetRobotCadPlan` still cites `rust-saschirob-mcp/models/fabrication` until phase 2 copies assets.

## Do not

- Edit KiCad or fleet docs in the archived repo (use boardcraft).
- Un-archive GitHub for routine work (brief un-archive only for tombstone pushes).
- Delete the GitHub repo (loses history and provenance).

## Optional bare mirror

```powershell
git clone --mirror https://github.com/sandraschi/rust-saschirob-mcp.git D:\Dev\repos\_archives\git-mirrors\sandraschi-rust-saschirob-mcp.git
```