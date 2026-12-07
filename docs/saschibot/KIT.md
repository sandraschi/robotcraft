# KIT - a Saschirob kit, maybe, someday

**Status: possible but unlikely trajectory.** This doc exists so the idea is on
paper early, with its conditions attached - not as a promise, not as a shop.
Nothing here is for sale. Zero BOM parts are in the workshop (see README honesty
banner); a kit presupposes a robot that exists, which presupposes Waves 1–3 of
`docs/PLAN_HARDWARE_BUILD.md` built and working.

**The condition.** Either (a) a club setting (TU robotics club, makerspace
collective) that wants a group build, or (b) a little startup connexion next
year that takes on sourcing, packing, and support. Without one of those, there
is no kit - Sandra alone is not a shop, and support tickets are a job.

## Why a kit at all: the Shenzhen gap

Almost the whole BOM is locally obtainable: Happylab cuts the deck, TMW prints
the arms, Conrad/Reichelt/NKON/Schraubenking cover battery, PSU, fuses, E-stop,
fasteners, casters. The friction is concentrated in the PRC parcel - Taobao/1688
via agent, Alipay, EU Tax-Free Triangle Air vs China-Europe Railway DDP, 25-day
waits, dead-on-arrival risk, no returns. That friction is the kit's entire value
proposition: remove it, and a club build goes from "import project" to "weekend".

## Option K1 - Full kit (~€1,400 BOM at cost + packing)

Everything in one box: all servos, lift column + rails, electronics, deck (cut),
printed arms, fasteners, battery, E-stop loop, plus the build manual and the
`--smoke` gate as acceptance test ("if the smoke passes, you built it right").
Heaviest lift: whoever packs it owns QC, missing-part tickets, and the support
channel. Realistically needs the startup connexion (b).

## Option K2 - Shenzhen-gap partial kit (the likely shape, if any)

Only the hard-to-get PRC parts, pre-tested on the Wave-1 bench rig before packing:

- 12–16x Feetech STS3215 + 4x STS3095 (or 2x Damiao DM-J4304 for Exceed shoulders)
- 3-stage 700 mm lift column + 200 mm geared drive wheels + extrusion
- FE-URT-1 USB adapters, RPLiDAR C1/A1, USB cameras
- Printed arm sets optional add-on (TMW batch)

Everything else stays local (deck, fasteners, battery, safety hardware). Fits the
club setting (a): a group buy where members assemble their own - shared order,
shared rail wait, no single person holding customer money. 10x quantities are also
where the per-unit price finally beats solo ordering.

## Honest blockers (why "unlikely" is doing work)

- **Batteries ship badly.** LiFePO4 packs are hazmat; air freight is out, DDP rail
  is the lane, and a commercial seller needs proper dangerous-goods handling.
- **Selling in the EU means obligations.** CE marking, product liability, an E-stop
  you personally wired for someone else. A club group-buy (members assembling their
  own) sidesteps most of this; a startup kit does not.
- **Support is the product.** The box is easy; the "my shoulder servo chatters at
  2V under load" tickets at 23:00 are the job. No support person, no kit.
- **Demand is unproven.** Five club members wanting one changes the math; zero
  changes nothing. Do not pre-order parts for imaginary builders.

## What flips it to likely

1. Waves 1–3 built and doing chores on video (proof, not renders).
2. Five or more named humans wanting the same build.
3. A makerspace partnership for fab + a bench for QC (Wave-1 rig becomes the QC station).
4. A support arrangement with a name attached that is not "Sandra, evenings".

Until then: this file, the BOM, and the honesty banner. In that order.
