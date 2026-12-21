# PRD: Builderbot - van-transportable wall robot (concrete extrusion + block laying)

**Status:** Planned. Design stage: nothing bought, drawn in CAD or built. Every figure below is a
planning figure, not a measurement.
**Owner:** robotcraft (robot, control, simulation, firmware). makercraft owns the build-pack
format, the gates and the toolpath safety linting (see section 7).
**Started:** 2026-12-21, from Sandra's brief in the Claude session that produced the two research
reports in `research/`.

## 1. Goal

A modular, folding robot that a small crew brings to a building plot in a normal van (a few
trips, no low-loader), anchors on the foundation slab, and uses to put up the walls of a
single-family house under a Baumeister's supervision. It is a heavier DIY project, not a
EUR 500k gantry.

First target: one single-storey house (Usonian-inspired bungalow) in Hollabrunn, Lower Austria,
built partly as the owner's own labour (Eigenleistung). Later: a Vienna startup that rents the
robot or offers the wall service.

Out of scope for the robot: slabs, lintels, ring beams, roof, cantilevers, windows, screed,
services. The research shows every European printed house builds these conventionally; the
robot's job is the walls (see `research/Construction printing in Austria.md`, sections on
technical limits).

Materials: all traditional building materials and methods are in scope (Sandra, 2026-12-21):
fired and earth blocks, printed mortar, snow, and later others. Each gets a tool option in
section 3 and a research strand before design work. `docs/ARCHETYPES.md` lists them as briefs.

## 2. What the research settled

- **No law bans it.** Legally it is a machine like an excavator. Building it for your own use
  makes you its manufacturer: risk assessment, technical file, EU declaration of conformity and
  CE marking before first use, under the Machinery Regulation (EU) 2023/1230 from January 2027
  (`research/Construction robot machine law.md`).
- **Self-assessment, no notified body** as long as no machine-learning system performs a safety
  function. Design rule: ML may place blocks and judge quality; E-stop, person detection and
  speed limits run on bought, certified safety parts.
- **Operator permanently in the loop.** A hold-to-run pendant keeps the robot out of the
  autonomous-mobile-machinery rules. Watching a print from a tablet across the plot brings in the
  supervisory-control rules (stop/start only, view of the machine, no run without supervision).
- **Block laying first, printing second.** Robot-laid CE-marked blocks are ordinary masonry under
  EN 1996, so the building permit is an ordinary one. Printed walls need a case-by-case
  equivalence proof by a structural engineer, and the 2025 OIB-RL 6 energy rules need 20-30 cm
  of insulation that a bare printed wall does not have.
- **One week for EUR 50k is not the target.** A weathertight shell in 1-2 weeks is realistic;
  handover takes months (screed alone dries 5-6 weeks).

## 3. Machine concept

| Module | Concept | Planning figure |
|---|---|---|
| Frame | Bolted aluminium truss modules, gantry on two rails anchored to the slab; folds or splits into van-length pieces | Working height up to 5 m (Bauklasse I is up to 5 m); module length under 3 m; heaviest module 2-person or small-crane liftable |
| Motion | X on rails, Y bridge, Z carriage; closed-loop steppers or servos with encoders and brakes on Z | Repeatability target +-2 mm at the tool |
| Tool A: block layer | Vacuum or clamp gripper for large-format clay or calcium-silicate blocks, thin-bed adhesive applicator | Payload about 50 kg per pick plus gripper, sized for the heaviest block in scope: a 12 DF earth block weighs about 42-46 kg (see 3.1); fired clay and calcium-silicate blocks are lighter. Z axis, brake and gripper rated for that |
| Tool B: extruder | Nozzle fed by a pump from a dry-mix silo and continuous mixer; ready-mix hopper as the alternative (as Nelcon does in Weerberg) | Second phase, after block laying works |
| Tool C: earth block press | Hydraulic compressed-earth-block (CEB) press on site: sieved excavation soil, a few percent cement or lime, pressed into blocks that Tool A lays in thick-bed earth mortar (not thin-bed adhesive). The WALL-E archetype (`docs/ARCHETYPES.md`) | Option, research running; see the caveats below |
| Tool D: snow block saw | Cuts blocks from wind-packed snow for Tool A to lay as an igloo spiral; the luxe-igloo-on-Svalbard brief | Sideline option, not researched; see section 3.2 |
| Tool E: timber joinery | Cuts traditional joints (mortise and tenon, log notches) for half-timbered frames, log walls, hen houses and dovecote roofs; probably a workshop CNC rather than a gantry tool, plus a raising aid on site | Option, research running; see section 3.3 |
| Control | ESP32-class real-time motion boards per axis group, Raspberry Pi 5 or PC host, safety PLC for E-stop chain | Shares the controller split with the robocar (`docs/robocar/PRD.md`) |
| Safety | Category 0/1 E-stop, hold-to-run pendant, certified laser scanner for the working area, geofence on the plot boundary | Bought certified parts only |

The robocar XL class (`docs/robocar/PRD.md`) is a candidate mobile base for a later
block-laying variant without rails; on a building site it needs tracks or large pneumatic wheels,
not mecanum wheels.

### 3.1 Tool C, the earth block press: why and what is unknown

Why: the soil dug for the foundation becomes the wall material, so the largest material cost and
most of the transport drop out. That suits a low-budget build far better than printing mortar,
which the research puts at about EUR 700-900 per m3.

Settled by the first research results (2026-12-21, report:
`research/Earth building in Austria.md`):

- **Thick-bed mortar, not adhesive.** Germany's DIN 18940 (2023-06), the reference for
  load-bearing earth-block walls up to building class 4 (Austria has no norm of its own),
  requires thick-bed mortar and filled head joints. Tool A's thin-bed adhesive applicator does not
  apply to earth blocks. Tool C needs a thick-bed mortar station: earth masonry mortar (the DIN
  18946 product class), mixed on site, spread as a full bed and buttered into the head joint
  before each block goes down. Mortar laying is slower than thin-bed gluing and the joint has to
  stay within tolerance, so the course height is checked after every course.
- **Payload.** DIN 18940 requires lifting gear for blocks over 25 kg; that limit protects people,
  not the robot. The largest block format is 12 DF (24 x 36.5 x 23.8 cm, about 20.8 litres), which
  weighs about 42 kg at density 2.0 and 46 kg at 2.2. Tool A is therefore sized for about 50 kg
  plus gripper (corrected 2026-12-21; earlier drafts said 25 kg, which only covers fired blocks).
  Pressing a 12 DF block from site soil also needs a hydraulic press of roughly 220 kN or more,
  well above the small manual presses.
- **Bottom course.** The first course is a fired or hydraulically bound block, not earth.
- **Stabilised blocks.** DIN 18945 covers only unstabilised earth blocks; cement- or
  lime-stabilised blocks fall outside it, so stabilising for frost resistance moves the wall off
  the German reference and back to a case-by-case proof.
- **Soil.** Hollabrunn sits on loess, historically the local brick clay, so the soil is a good
  candidate; only a test of the plot's soil decides.

Still unknown:

- **Soil fitness.** Not every excavation is usable; clay content and grading need a lab test per
  plot, and stabiliser content follows from it.
- **Permit route.** Compressed earth blocks are not the CE-marked factory masonry that makes
  Tool A an ordinary permit. They likely need the same case-by-case equivalence proof as printed
  walls. Germany has a product standard for earth blocks (DIN 18945); the Austrian situation is
  unknown.
- **Load-bearing and weather.** Strength, frost and rain exposure decide whether the blocks carry
  loads or only fill a frame, and how the facade is protected.
- **Energy rules.** Earth walls do not reach the OIB-RL 6 U-values alone either; insulation stays.
- **Machine.** Press force, cycle time and block size, and whether press and gantry run at the
  same time.

Next step for Tool C: a research strand on earth building in Austria (standards, permits,
builders such as rammed-earth firms, press vendors) before any design work.

### 3.2 Tool D, the snow block saw: the luxe igloo

Brief: a luxe igloo on Svalbard in the polar-night winter, polar bear proofing included.

Why it fits: snow blocks are light, so the block layer has margin, and the igloo spiral needs no
formwork. The gantry is the wrong frame for a dome, though; a tracked arm on the robocar XL
(track module) placing blocks around a centre post is the likelier machine.

Unknown, none of it researched:

- **Cold.** Electronics, batteries, lubricants and hydraulics at -30 C and below; heated
  enclosures and LiFePO4 charging limits.
- **Snow.** Finding and testing wind-packed snow of the right density; block size and cutting
  method (saw, wire, heated blade).
- **Svalbard rules.** Norwegian law and the Svalbard Environmental Protection Act on structures
  and traffic outside the settlements, national park areas, and what the Governor
  (Sysselmesteren) requires for camps.
- **Polar bears.** Perimeter alarm, watch and deterrence; the robot may watch (thermal camera)
  but deterring a strictly protected animal stays with humans.
- **Luxe.** Interior at about 0 C: hides, sleeping systems, light; ventilation against CO from any
  burner.

### 3.3 Tool E, timber joinery: half-timber, log walls, small buildings

Brief: medieval and Tudor half-timbered houses, log cabins, hen houses and dovecotes (Sandra,
2026-12-21). `docs/ARCHETYPES.md` describes each build method.

Why it fits: joint cutting is already automated in industry (CNC joinery machines in carpentry
shops), so the robot does not have to invent it. The split is different from block laying: the
joints are cut in a workshop or on a site bench, the frame is test-assembled flat, and on site
the job is raising and pegging. A half-timbered frame also brings the earlier tools back: daub is
Tool C's earth, limewash is lime.

Unknown until the timber research is in:

- **Machine.** Whether a makerspace or mobile CNC can cut full-size oak joints, or whether the
  joints are bought from a carpentry shop's joinery machine as a cut list.
- **Rules.** Eurocode 5 design, oak grading, fire and the 2025 energy rules for timber frame
  with earth or brick infill, and log walls; which trade licence covers the work.
- **Small buildings first.** A hen house is the natural first Tool E trial: small, quick, and
  probably permit-free under a size threshold that the research will check.

## 4. Software chain

Architect plan -> wall model (SolidCraft or freecad-mcp BIM) -> wall layout: block courses or
print layers -> makercraft machine and material packs -> toolpath with safety lint (envelope,
plot geofence, layer interval) -> robotcraft control with operator pendant -> journal of what was
laid or printed and measured.

## 5. Phases

| Phase | Deliverable | Status |
|---|---|---|
| P0 | This PRD, build pack skeleton (`assets/builderbot/`), research in repo | Done 2026-12-21 |
| P1 | Kinematic model (URDF) and MuJoCo scene of the gantry; risk assessment draft (EN ISO 12100) | Planned |
| P2 | Bench rig: one axis plus gripper at 1:4 scale on the robocar L or a desk gantry | Planned |
| P3 | Full-size frame module, block laying of a test wall on a slab; first CE technical file | Planned |
| P4 | Extruder tool head and printing trials | Planned |
| P4b | Earth block press: research strand, soil test of the plot, press trial (Tool C) | Planned (research running 2026-12-21) |
| P4c | Snow block saw: research strand, cold-weather tests of robocar XL, igloo trial (Tool D) | Sideline, planned |
| P4d | Timber joinery: research strand, hen house as first build, then a dovecote or a half-timbered frame (Tool E) | Planned (research running 2026-12-21) |
| P5 | The Hollabrunn house walls, with Baumeister as Bauführer | Planned |

## 6. Decisions open for Sandra

1. Gantry on rails (stiff, simple control) or tracked arm robot (smaller transport, less reach).
2. Block system for P3: large-format clay block (Wienerberger class) or calcium-silicate
   (Xella Silka class).
3. Whether the startup path (rental, service) is planned from P1, which changes the CE file
   from one-off to series.
4. Second tool after block laying: extruder (Tool B) or earth block press (Tool C).

## 7. Needs in other repos

- **makercraft:** a machine pack for a construction-scale envelope (metres, plot geofence
  polygon) and a material pack for printable mortar (open time, layer interval). Its parser
  refuses unknown fields, so these are a format proposal there, not something robotcraft can add.
- **solidcraft / freecad-mcp:** wall-layout export (block courses) from a BIM wall model.
- **boardcraft:** a controller board once the robocar HAT exists (shared design).

## 8. Research

- `research/Construction printing in Austria.md` - vendors, projects, costs, permitting,
  technical limits, the Wright textile-block precedent.
- `research/Construction robot machine law.md` - EU machine law and Austrian site rules.
- `../ARCHETYPES.md` - film and TV robots as design briefs; WALL-E is the press archetype.

Both are research, not legal advice; statutory references marked unverified there are still
unverified.
