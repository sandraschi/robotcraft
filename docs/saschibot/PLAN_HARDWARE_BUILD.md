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

## Wave 0 - Base-first track (alternative start, added 2026-12-19)

Start with the rolling base and its controller instead of the arm servo. Wave 1 can run
in parallel or after; the column, arms and head come later (drill only the
`280 x 280 mm` column pedestal pattern now).

**Decide in writing before ordering** (recommended default in bold):

- [x] Caster option: **B (front drive, 2 rear casters + printed horns)** (decided 2026-12-19; the deck DXF is already drawn for B).
- [x] Battery: **DT (25.6V 20Ah, what the boardcraft PDU is designed for)** (decided 2026-12-19), 40A ANL main fuse. The 12.8V pack in the BOM's `EUR 180` deck line is LV; DT costs extra.
- [x] Wheel motors: **24V** geared with encoders, direct off the 24V bus (decided 2026-12-19; BOM updated).
- [x] Software owner of the base: **robotcraft** (decided 2026-12-19). A base driver plus the MCU firmware live in robotcraft, as with the YDLIDAR it already drives; a deliberate exception to the rule that actuators belong to a peer server.

**Controller: off the shelf, no custom PCB yet.** The wired prototype becomes the spec for the boardcraft PDU later.

- MCU dev board (ESP32-S3 or RP2040, ~EUR 10): motor PWM, quadrature encoder counting, command watchdog (motors stop if no command for ~200 ms). Not on the Pi 5: its GPIO is poor at real-time encoder counting.
- Motor driver: 2x `BTS7960` (BOM) or one dual-channel board (e.g. Cytron MDD20A). Check motor stall current against the driver rating.
- Raspberry Pi 5 (BOM `EUR 95`): talks to the MCU over USB serial; LiDAR and navigation.
- Hardware E-stop cuts motor power through the safety relay, not only a software signal (24 kg ballast).
- Mount on perfboard or DIN rail.

**Steps:**

- [ ] Order the 2x 200 mm wheels + 24V gearmotors first (Taobao by rail, 22-30 days). Bench with one local/AliExpress 24V gearmotor while they ship.
- [ ] Bench (~2 weekends): battery -> 40A fuse -> main switch -> E-stop -> relay -> motor driver -> one motor clamped to the table. **Exit:** a USB command spins the wheel at a set speed, encoder counts are right, E-stop and the 200 ms watchdog both stop it.
- [ ] Deck rev 1 in **multiplex plywood**, not aluminium (cheap to re-drill; the first hole pattern will be wrong): `680 x 540 mm`, wheels at `y = +-305 mm` (moved from 298: 0.5 mm deck-edge clearance), Option B casters at `x = -245, y = +-220 mm`. Happylab CNC/laser. Aluminium at rev 2.
- [ ] Rolling: both motors + casters + ballast in the rear bay, teleop from the laptop. Odometry from the encoders, check drift on a measured straight line and a 360 deg turn.
- [ ] Sensing: YDLIDAR puck on the deck (robotcraft already drives it: `lidar_status` / `lidar_scan`, see `docs/HARDWARE_ONBOARDING.md`).
- [ ] **Exit:** base drives under teleop with working E-stop, odometry measured, live LiDAR scan from the moving base.

**Cost (BOM figures):** wheels + motors `EUR 48`, casters `EUR 14`, deck + ballast `EUR 180`, power + safety `EUR 65`, Pi 5 `EUR 95`, MCU + driver ~`EUR 20-60`: **~EUR 420-460** plus the DT pack if chosen.

## Wave 1 - Bench proof (~€40, zero risk, do first on the servo track)

- [ ] Order `1x Feetech STS3215 (12V)` + `1x FE-URT-1` USB adapter (AliExpress Choice / WowRobo) + `MF106ZZ` bearings.
- [ ] Book TMW techLAB orientation slot; print 1x Robonine parallel-jaw gripper (~170 g).
- [ ] Prove live serial: `servo_ping`, `servo_read`, `servo_write`, `servo_protect` against the real servo (not Demo oracle).
- [ ] **Exit:** one real servo moving from `rust-saschirob-mcp` commands. No more servos or arm parts are ordered before this passes (Wave 0 base parts are exempt).

## Wave 2 - Long-lead PRC (starts the 25-day clock)

- [ ] Parcel A - China-Europe Railway DDP: 3-stage 700 mm lift column + 2x 200 mm geared drive wheels + extrusion brackets (~€45 rail).
- [ ] Parcel B - EU Tax-Free Triangle Air (~10 days): 12x STS3215 + 4x STS3095 (or 2x Damiao DM-J4340 for Exceed shoulders) + RPLiDAR C1/A1 + 4x USB cameras.
- [ ] **Exit:** tracking numbers in hand; Wave 3 local work runs while parcels move.

## Wave 3 - Vienna local build (while A/B are in transit)

- [ ] Happylab 1020: cut the `680 x 540 mm` anti-tip deck, machine the `280 x 280 mm` column pedestal, print the head shell.
- [ ] TMW techLAB 1140: batch-print both SO-101 arm shell sets, laser-cut the visor bezel.
- [ ] Local pickup (Conrad/Reichelt/NKON/Schraubenking): LV battery, fuse/E-stop/PSU hardware, casters per chosen option (A: 4x corner; B: 2x + printed horns).
- [x] **Decide Option A vs B in writing before cutting metal** - Option B, decided 2026-12-19 (Wave 0).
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
