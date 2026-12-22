# NOTE - Hardware as code: what Saschirob can take from piaf-plm

**Date:** 2026-12-19. **Status:** proposal; first slice started. **Owner:** Sandra.
**Corrected the same day:** the first version proposed a separate piaf-style format under
`assets/saschibot/plm/`. That would have competed with the fleet plan: MakerCraft already
owns a build-manifest format, and its roadmap (makercraft `docs/ANALYSIS_AND_ROADMAP_40K.md`
section 12.3) names Saschibot as its second build, kept in robotcraft. Section 5 now uses
that format. The build manifest is started at [`assets/saschibot/`](../../assets/saschibot/build.toml)
(Wave 0 base assemblies only). Until it covers the whole robot, the markdown BOM in
[`BOM_SOURCING.md`](../../assets/saschibot/models/BOM_SOURCING.md) stays canonical.

## 1. Source

- Blog: "Piaf in Shenzhen", livingmechanisms.com/blog/piaf-in-shenzhen/ (read 2026-12-19).
  A software developer with no PCB or CAD experience built an ESP32 e-ink air quality
  monitor in 15 days in Shenzhen, AI-driven end to end: 5 assembled JLCPCB boards for
  EUR 385 (incl. EUR 125 rush), CNC aluminium case, Kickstarter next.
- Tools (post re-read 2026-12-21): Gemini drew the schematics per subsystem in
  Antigravity, AI subagents reviewed; he is unsure how the traces were routed (probably a
  stock autorouter plus tweaks). Boards ordered with SMT assembly on JLCPCB's domestic
  site (jlc.com). EasyEDA and LCSC are not mentioned; the piaf-plm repo holds KiCad
  folders. So he used JLC for fabrication but no tool that ties a symbol to an orderable
  part.
- Tool: [github.com/thibaultmthh/piaf-plm](https://github.com/thibaultmthh/piaf-plm).
  Node 24 / TypeScript, Apache-2.0 for the tool. The Piaf example data (KiCad, FreeCAD,
  STEP) is all-rights-reserved, local evaluation only: do not copy it.

## 2. The problem he hit

Mid-project, his AI conversations drifted apart: schematic and layout disagreed, and the
part in the design was not the part he had bought. His fix was to move the product into a
set of linked files in Git that every agent reads from, instead of each chat holding its
own copy of the truth.

The project also shipped a board with a ribbon-cable connector of the wrong contact side
(top vs bottom), despite many AI review subagents. Fixed by hand rework for USD 23. The
lesson for us: AI review does not catch mechanical/orientation facts that live only in a
datasheet drawing. Those need an explicit check or a human look.

## 3. Saschirob already has this problem

Saschirob facts are spread over prose in two repos with no link between them:
`BOM_SOURCING.md`, `KIT.md`, `PRD.md`, `VARIATIONS.md`, `PLAN_HARDWARE_BUILD.md`,
`ELECTRICAL_POWER_SCHEMATIC.md`, `MAST_TRANSMISSION_SPEC.md`, `saschirob.urdf`, and the
KiCad PDU in [boardcraft/electronics/saschirob-pdu](https://github.com/sandraschi/boardcraft/tree/master/electronics/saschirob-pdu).
Checked 2026-12-19, two real disagreements (not option tags):

| Fact | Where | Says | Elsewhere |
|---|---|---|---|
| Damiao Exceed shoulder joint | `KIT.md:35` | `DM-J4304` | `DM-J4340` in BOM_SOURCING, VARIATIONS, PLAN_HARDWARE_BUILD. Typo, but it is exactly the "designed part != bought part" failure. |
| Power rails | `PRD.md:56` | 24V, 12V, **7.4V**, 5V | `ELECTRICAL_POWER_SCHEMATIC.md` and the boardcraft PDU: 24V, 12V, **19V**, **5.1V** |

Both fixed 2026-12-19 (KIT.md part number; PRD.md:56 and :97 rail list). A third found the same day: BOM wheel motors 12V vs schematic 24V direct; BOM set to 24V.

The battery (25.6V design pack vs 12.8V local ballast), casters (Option A vs B) and lift
height (1.85 m target vs 1.40 m sim-validated) also differ between documents, but on
purpose: [DECISION_CRAFT_FAMILY.md](DECISION_CRAFT_FAMILY.md) section 1.3 tagged them as
design options. In prose, every reader has to rediscover that. In a data model they would be
named variants.

Zero BOM parts are bought yet, so this is the cheapest moment to fix the structure.

## 4. What piaf-plm does (the parts worth copying)

- `parts/<id>/part.json` - one folder per part, mesh referenced relative to the folder.
- `assemblies/<id>/assembly.json` - assemblies reference part IDs. A change that alters an
  existing hardware revision gets a **new part ID**, never an in-place edit.
- `decisions/` - design decisions as markdown, next to the data.
- `orders.json` - procurement: what was bought, from whom, volume quotes.
- **Requirements as checks.** Example in his repo: the motherboard part checks resistor R1
  against the panel board's BOM. A failing check fails `verify`.
- CLI: `bom --qty N` (volume costing), `impact <part>` (what depends on this part),
  `wiring`, `collisions --tol`, `verify`. Plus a local 3D viewer.

## 5. Proposal for Saschirob: MakerCraft build manifest, extended with piaf-plm's ideas

Use MakerCraft's build-pack format (makercraft `docs/PACKS.md`, "Build packs"), not
piaf-plm's code or schema. Ownership per the makercraft roadmap: **makercraft** owns the
format, the gates and fabrication; **robotcraft** holds the Saschibot manifest and keeps
embodiment (URDF, sim, tele-op), dropping the hardcoded `bom` / `makerspace` answers in
`crates/robotcraft-core/src/saschibot.rs` in favour of the manifest; **boardcraft**'s PDU
becomes one assembly of the build (STEP hand-over planned as makercraft E4).

1. **Where (done, first slice):** `assets/saschibot/` is the build folder (id `saschibot`):
   `pack.toml`, `build.toml`, `assemblies/{deck,drive,power,controller}.toml`, and
   `journal/gates.jsonl`. Parts reference the existing `fabrication/` DXF and STL files in
   place. Check with `makercraft-mcp build show saschibot --dir <robotcraft>\assets` and
   `build gates`. The deck passed `geometry_ready` on 2026-12-19.
2. **Already in the format:** assemblies, parts with qty, process (`print`, `mill`,
   `laser`, `buy`, `solder`, `flash`, ...), source file, material, size, place, note,
   optional; per-assembly gates that pass only by running a check; a journal.
3. **Missing, and a change to makercraft's format** (its parser refuses unknown fields, so
   robotcraft cannot add them alone): manufacturer part number, key specs (torque,
   voltage, current, mass, dims), price with date and source, orders and volume quotes,
   variants (`DT`/`LV` battery, `A`/`B` casters), and cross-checks. Until then these stay
   in the part `note` and in `BOM_SOURCING.md`.
4. **Cross-checks, first candidates** (each one a fact that today only lives in prose):
   - shoulder servo stall torque >= static load at 0.55 m reach with 1.5 kg payload
     (BOM says 8.1 N-m needed vs STS3095 9.3 N-m);
   - PDU rail list == rails required by the parts on it (would have caught the 7.4V line);
   - sum of servo peak current per bus <= rail and fuse rating;
   - part masses in assemblies == URDF link masses within a tolerance;
   - every MPN in an order exists as a part (would have caught `DM-J4304`);
   - VBAT sense divider: boardcraft already does this one (2.327 V at 25.6 V, accepted
     2.25 to 2.40 V). That is our existing proof that the pattern works.
5. **Generated, not hand-edited:** the BOM table in `BOM_SOURCING.md`, the kit list in
   `KIT.md` and the PRD BOM summary become build outputs. Prose docs keep the reasoning
   and link to part IDs.
6. **`bom --qty N`** gives the kit costing in `KIT.md` real numbers instead of estimates.
7. **Orders:** a record of what was actually bought (MPN, channel, price, date, QC photo
   path), most likely in the build's `journal/`. Keep supplier contact data out of Git or
   redacted.

### Not in scope

- Running piaf-plm itself or its viewer (Node; MuJoCo and Godot already cover 3D).
- His "AI negotiates on Taobao" step. `prc-shopping-mcp` covers search; buying stays
  with Sandra.
- Collision checking: MuJoCo already does this better for a robot with moving joints.

### Board parts: the LCSC/MPN number is the link (added 2026-12-21)

Both of his board failures (design part != bought part; wrong-side FPC connector) come from
the board design not being tied to an orderable part. JLC's own toolchain does tie them:
in EasyEDA every symbol is an LCSC part (C-number) and the same number goes into the
JLCPCB assembly BOM. boardcraft already has EasyEDA Pro installed as layout editor with
the LCSC library, while KiCad runs the gates (boardcraft `docs/help/EASYEDA.md`).

Rules for the PDU and any later Saschirob board:

1. **Every placed part carries its order number** as a symbol field: `LCSC` (C-number)
   for JLC assembly, plus `MPN`. In EasyEDA that is native; in KiCad add the field (the
   community JLCPCB fabrication plugins for KiCad read an `LCSC` field into the BOM).
   A part without one is a gate failure, not a later lookup.
2. **The board BOM and the build manifest agree** at board level: the `power` assembly
   lists the board once as a part (`board=saschirob-pdu` in its note), and no part bought
   loose (`LCSC=` / `MPN=` in a note) is also assembled on the board. Listing every 0603
   resistor in the robot manifest would be the wrong granularity; the board's own parts
   list lives in KiCad and is checked by rule 1.
3. **Connectors get a mating record:** for FPC/FFC, JST and other cable connectors, the
   part note names the mating cable or plug, the contact side (top/bottom) and pin 1, read
   from the datasheet drawing, and a human signs it off. AI review missed exactly this on
   Piaf (section 2).
4. **Prefer JLC "basic" parts** where they fit: JLC charges a per-part setup fee for
   "extended" parts, not for basic ones, which are also kept loaded and in stock.

Built 2026-12-22 (rules 1 to 3): boardcraft `jlc-export --project-id <id> --manifest
assets/saschibot/assemblies/power.toml` (MCP `boardcraft_jlc_export`) writes `gerbers.zip`,
`bom_jlc.csv` and `cpl_jlc.csv` only when they hold, and lists every problem otherwise.
Field names: `LCSC`, `MPN`, `Mating`, `Contact_Side`, `Pin_1`, `Mating_Checked`, optional
`JLC_Rotation`. Rule 4 is advice only: boardcraft cannot see JLC's basic/extended list.

## 6. Other bits from the post

- **AI-written autorouter for one specific board** instead of tuning a generic one. A
  possible boardcraft experiment once the PDU has more than one sheet filled.
- **Mushenzhen** (mushenzhen.xyz): a month-long hardware event in Shenzhen. Only relevant
  if the BOM ever goes the custom-PCBA route.
- His numbers for reference: e-ink panel ~USD 20, air quality sensor USD 55, 5 assembled
  boards EUR 385. Not comparable to a servo-heavy BOM.

## 7. Next steps

1. Done 2026-12-19: the drifts in section 3 fixed; Wave 0 base assemblies in the manifest.
2. Resolved 2026-12-19: the DXF's extra width was the ETCH_REF wheel outline (plate is 680 x 540 on
   CUT_OUTER); holes match Option B; wheels moved to y = +-305 mm for deck-edge clearance.
3. Resolved 2026-12-19: 40 A ANL for the DT pack; the 30 A MIDI fuse belongs to the 12 V bench PSU.
4. Add the mast, arms and head assemblies; then remove the hardcoded `bom` / `makerspace`
   answers from `saschibot.rs`.
5. makercraft: propose the missing fields of section 5.3 as a format change there, and the
   PDU STEP hand-over (E4).
6. Done 2026-12-22: boardcraft JLC export with rules 1 to 3; the PDU coupon's R1, R2, C1
   carry LCSC/MPN; `power.toml` names the board.

## Appendix - first version of the proposal (superseded 2026-12-19)

Kept verbatim, per the content preservation standard. Superseded by section 5 above: the
separate `plm/` format below is replaced by the MakerCraft build manifest.

```text
**Date:** 2026-12-19. **Status:** proposal, nothing built. **Owner:** Sandra.
**Decision needed:** adopt the data model (section 5) or not. Until then the markdown
BOM in [`BOM_SOURCING.md`](../../assets/saschibot/models/BOM_SOURCING.md) stays canonical.
## 5. Proposal for Saschirob (not built)
Copy the **data model**, not the code (Node/TS vs our Rust; the example data is not ours).
1. **Where:** `assets/saschibot/plm/` in robotcraft, next to the URDF and models it must
   agree with. boardcraft keeps the KiCad files; parts reference them by path.
2. **Parts:** one `part.toml` (or JSON, matching piaf-plm's schema) per part: id,
   manufacturer part number, key specs (torque, voltage, current, mass, dims), channel,
   unit price with date and source, variant tags (`DT`/`LV` battery, `A`/`B` casters).
3. **Assemblies:** arm L/R, mast, base, head, power, with variant selection.
4. **Checks, first candidates** (each one a fact that today only lives in prose):
7. **Orders:** `orders.json` holds what was actually bought (MPN, channel, price, date,
   QC photo path). Keep supplier contact data out of Git or redacted.
## 7. Next steps (if adopted)
1. Fix the two drifts in section 3 now (independent of this proposal).
2. Spike: model the power assembly (battery variants, PDU, buck rails, servo buses) as
   parts + 3 checks. One assembly, measure whether it pays off before converting the rest.
3. If it does: arms, mast, base, head; then generate the BOM tables.
```
