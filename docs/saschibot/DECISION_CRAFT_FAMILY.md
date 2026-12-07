# DECISION - Craft family: robocraft, jeevescraft, and the storytold question

**Date:** 2026-10-30. **Status:** decided (a, b direction, c done). **Owner:** Sandra.
This doc records the full reasoning chain from the session that produced it, so a
future chat (builder or kibitzer) can follow the thread without replaying it.

## 1. The session arc (how we got here)

1. **Fable assessment.** An outside-style review landed: architecture strictly layered,
   Feetech codec the only real hardware code, everything else Demo oracle; but prose
   runs ahead of discipline (hand-rolled MCP called "FastMCP", unmeasured sub-ms,
   disagreeing battery/caster/lift numbers, no LICENSE, tiers marked complete that
   are specs, Jeeves/club-demo as theatre).
2. **Honesty pass.** Verified each claim against the tree - the fable held up. Added
   honesty banners (README motto + Help/Jeeves/Dashboard/Environs tabs): Jeeves and
   the tabletop demo are stories and musings, zero BOM parts in the workshop, all
   measures planning-stage, dojo work-in-progress, Yahboom is the real car.
3. **Option tags.** The "disagreeing numbers" re-read as CAD-stage optioneering, not
   errors: casters Option A (4-corner show) vs B (2+horns), 25.6V design pack vs
   12.8V local ballast, 1.85 m target vs 1.40 m sim-validated, e-stop by loop. Tagged
   across README/PRD/electrical/mast/BOM.
4. **Repo chores.** LICENSE first (then dual-license, see §4), FastMCP claims removed,
   sub-ms → unmeasured target, tiers marked spec-vs-system, v0.8.8 bundle re-cut.
5. **Install doctrine.** `install saschirob-mcp` trigger → preparatory `docs/AI_SETUP.md`
   (fleet shape) + human `INSTALL.md`; fleet standard
   `AGENTIC_INSTALL_STANDARD.md` (trigger-as-pointer, capability-check-first,
   Desktop-no-hands, mandatory proof). Then the pivot: the classical clone-and-hope
   install doc is dead; minimal core is facts + one path + proof. Class table added
   (Python/Rust/game-depot); `gamecraft` named as acceptance pilot #2.
6. **The craft question.** "Should saschirob-mcp become robocraft? Or jeevescraft as a
   community companion for the 14 craft apps?" → hard-thinking session requested.

## 2. What "the craft apps" turned out to be

Storytold ArtCraft (`_upstream/`, 15 repos): 13 creative desktop apps (PhotoCraft,
LightCraft, FilmCraft, DesignCraft, VectorCraft, PdfCraft, EffectCraft, WordCraft,
DeckCraft, GridCraft, CADCraft, SoundCraft, FigCraft) + craft-launcher. Pure Rust,
MIT **OR** Apache-2.0, early alpha, Discord community, serious gates (xtask,
scorecard, SonarCloud, CodeRabbit). Sandra holds forks with `upstream` remotes set.
"Accepted" = merged upstream / welcomed as a contributor. Our own vein (gamecraft,
democraft-mcp, lookcraft, on-metacraft, qgiscraft-mcp) is 5 repos, separate family.

## 3. Findings

- **License tripwire.** Saschirob was MIT-only; storytold requires MIT OR Apache-2.0.
   Fixed same-day (c): `LICENSE-MIT` + `LICENSE-APACHE` (lookcraft pattern) + `NOTICE`.
- **Identity mismatch.** The suite serves artists; saschirob serves Vienna makerspaces
  and a TU club night. A `robocraft` rename would promise a platform the tree cannot
  cash - prose-ahead-of-discipline as a repo name.
- **Jeeves needs grounding.** Labeled stories/musings (honesty pass). As a "community
  companion" it needs a referent: a butler for creative apps is a platform integration
  story; a domestic-task layer for tabletop robots that exist (Yahboom) is real software.
- **Rename cost is real.** Repo path, 3 Cargo package names, manifest + bundle + release
  URLs, Claude Desktop extension slugs (rename orphans installs), cross-repo references.

## 4. Decisions

- **(a) Discord-first, contribute-first. No rename.** `robocraft` stays a reserved idea,
  not a repo. First upstream step is social (join Discord, fix real bugs, get PRs merged),
  not a submission. Acceptance pulls; we never push.
- **(b) Jeevescraft direction approved, parked.** If built, it starts in OUR family as a
  companion to our crafts, Yahboom-first (physical wheels today, sim second, Saschirob
  hardware as one backend later) - with the honesty labels traveling with it. Not
  started; Wave 1 hardware comes first.
- **(c) Dual-license: done.** Commit `license(dual)` (this decision's companion).

## 5. Open (for the kibitzer to watch)

- What does "accepted" concretely mean - merged PRs, community app listing, other?
- Jeevescraft scope gate: only in the Yahboom-first shape. A Saschirob-hardware-shaped
  jeevescraft is the fiction shelf again.
- v0.8.8 `gh release create` (human), NSIS blocked (no `makensis`), goldens stale.
- Wave 1 bench order (~€40) - the real gate. Nagging welcome.
