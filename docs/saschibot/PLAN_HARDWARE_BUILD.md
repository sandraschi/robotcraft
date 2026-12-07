# PLAN - Hardware Build: BOM Orders, Makerspace Work, TU Club Night

**Status:** planning stage - zero Saschirob BOM parts in the workshop (2026-10-30).
**Companion docs:** `models/BOM_SOURCING.md` (the 5 channels + Wave schedule),
`models/MAKERSPACE_PLAN.md` (venue routing), `docs/PRD.md` §4–5 (tiers + club demo story),
`docs/BOX_FABRICATION_HAPPYLAB.md`, `docs/PITCH_SCRIPT_VINCENT_PRICE_BOOMY.md`.
This plan tracks execution against those docs; it does not replace them.

Option tags used below: **Option A** = 4-corner caster show config (gen-models/URDF,
sim-validated); **Option B** = front-drive with 2 rear casters + printed ski horns
(BOM §4 pick). Battery: **DT** = 25.6V 20Ah design pack; **LV** = 12.8V local ballast variant.

---

## Wave 1 - Bench proof (~€40, zero risk, do first)

- [ ] Order `1x Feetech STS3215 (12V)` + `1x FE-URT-1` USB adapter (AliExpress Choice / WowRobo) + `MF106ZZ` bearings.
- [ ] Book TMW techLAB orientation slot; print 1x Robonine parallel-jaw gripper (~170 g).
- [ ] Prove live serial: `servo_ping`, `servo_read`, `servo_write`, `servo_protect` against the real servo (not Demo oracle).
- [ ] **Exit:** one real servo moving from `rust-saschirob-mcp` commands. Nothing else is ordered before this passes.

## Wave 2 - Long-lead PRC (starts the 25-day clock)

- [ ] Parcel A - China-Europe Railway DDP: 3-stage 700 mm lift column + 2x 200 mm geared drive wheels + extrusion brackets (~€45 rail).
- [ ] Parcel B - EU Tax-Free Triangle Air (~10 days): 12x STS3215 + 4x STS3095 (or 2x Damiao DM-J4340 for Exceed shoulders) + RPLiDAR C1/A1 + 4x USB cameras.
- [ ] **Exit:** tracking numbers in hand; Wave 3 local work runs while parcels move.

## Wave 3 - Vienna local build (while A/B are in transit)

- [ ] Happylab 1020: cut the `680 x 540 mm` anti-tip deck, machine the `280 x 280 mm` column pedestal, print the head shell.
- [ ] TMW techLAB 1140: batch-print both SO-101 arm shell sets, laser-cut the visor bezel.
- [ ] Local pickup (Conrad/Reichelt/NKON/Schraubenking): LV battery, fuse/E-stop/PSU hardware, casters per chosen option (A: 4x corner; B: 2x + printed horns).
- [ ] **Decide Option A vs B in writing before cutting metal** - deck hole pattern differs.
- [ ] **Exit:** rolling chassis with column + arms mounted, DT or LV pack wired through the E-stop loop.

## Makerspace activity log

| Date | Venue | Job | Result |
|------|-------|-----|--------|
| - | - | - | (first entry: TMW orientation + gripper print) |

## TU Robot Club night (stories until hardware exists)

The Kasperl cold open, Vincent Price pitch, and drawbridge box are **stories and musings**.
The only physical performer today is Boomy (Yahboom Raspbot v2, see `yahboom-mcp`).
Club-night readiness tracks the hardware above, not the scripts:

- [ ] Box built per `docs/BOX_FABRICATION_HAPPYLAB.md`.
- [ ] Boomy presenter suite green (`scripts/boomy_presenter.py`, `scripts/rehearse_club_demo.py` exit 0).
- [ ] Something physical that is Saschirob on the table (Wave 1 servo rig at minimum; full chassis if Wave 3 lands).
- [ ] Pitch script rehearsed against whatever is actually on the table - no claiming hardware that isn't there.
