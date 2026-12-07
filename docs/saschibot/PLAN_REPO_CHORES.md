# PLAN - Repo Chores & Gap Fill

**Baseline (2026-10-30):** `main` builds green - clippy `-D warnings` clean,
43 tests pass, `cargo fmt --check` clean, smoke `13/13 dispatches, 18/18 pages`.
The gaps below are prose, packaging, and legal - no code behavior changes.

## P0 - Release-blocking (done 2026-10-30)

- [x] **LICENSE (MIT).** Added; badges + manifest already claimed it. Superseded same-day: dual-license MIT OR Apache-2.0 (`LICENSE-MIT` + `LICENSE-APACHE` + `NOTICE`, lookcraft pattern); bundle carries all three.
- [x] **FastMCP claim fix.** Badge/box/PRD/app reworded to hand-rolled MCP stdio, no HTTP.
- [x] **Bundle re-cut as v0.8.8.** Manifest bumped, release exe rebuilt, packed + validated, sums + install.ps1 refreshed. Publish left for human (`gh release create v0.8.8`).

## P1 - Numbers (done 2026-10-30)

- [x] Option tags (previous commit).
- [x] **Sub-ms reworded** - unmeasured target everywhere. No harness built.
- [x] **PRD tier spec-vs-system tags.**
- [x] **README smoke 14/14 → 18/18.**

## P2 - Packaging hygiene

- [ ] **NSIS roundtrip - BLOCKED, no `makensis` on Goliath** (checked 2026-10-30). Script synced to 0.8.8 but never compiled.
- [x] **CHANGELOG discipline.** 0.8.8 entry carries the honesty pass as dated bullets; history entries left intact.
- [ ] **Goldens.** `docs/parity/rust/` stills predate the theme rework (14 pages, old palette). Regen via `just stills` or mark stale - see chores commit.
- [x] **HANDOVER left alone by design** - running session log, not a second changelog.

## Done log

| Date | Item | Commit |
|------|------|--------|
| 2026-10-30 | Repo chores: LICENSE, FastMCP fix, sub-ms reword, tiers, 18/18, bundle v0.8.8, STALE goldens, agentic-install prompt | chores commit |
| 2026-10-30 | Honesty banners (Jeeves/demo stories, zero BOM, planning-stage, dojo WIP) in README + Help/Jeeves/Dashboard/Environs tabs | honesty commit |
| 2026-10-30 | Option tags on disputed figures (5 files) | options commit |
| 2026-10-28 | First binary `.mcpb` (v0.8.7) + installer sync 0.7.0 → 0.8.7 | mcpb commit |
