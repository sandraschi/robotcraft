# Vienna Makerspace Plan: Where `saschirob` Gets Built

**Status:** P3 Practical Build Plan (2026-10-26).
**Skeleton & Geometry:** `models/generate_models.py` + `freecad/saschirob_skeleton.FCStd` (`680 x 540 mm` Option B front-drive anti-tip base, `651 mm` wheel stance with `200 mm` front outboard drive wheels, dual `80 mm` rear corner casters, low-profile front anti-tip ski horns, `280 x 280 x 40 mm` column pedestal flange, 3-stage `700 mm` telescopic column, `510 mm` shoulder span, `130 x 210 x 150 mm` landscape head shell).
**Grounding:** `robotics-mcp/docs/project/VIENNA_TECHNICAL_MUSEUM_MAKERSPACE.md` (TMW techLAB) + `norirobotics-mcp/docs/DIY_A3_EQUIVALENT.md` (engineering math).

---

## 1. Why a Single Makerspace Is Not Enough (The 4-Site Vienna Split)

Relying on **TMW techLAB** alone hits three practical bottlenecks once the chassis scales to the **`680 x 540 mm` anti-tip base** and **`1.85 m` extended steel lift column**:
1. **Museum Hours & Slot Cap:** TMW techLAB is open **Tue-Sun 10:00-18:00** with **1-4 h booked slots** -- unsuitable for multi-day prints or late-night bus debugging.
2. **Zero Heavy Storage:** You cannot leave a `35-45 kg` rolling chassis (`24 kg` ballast/battery + `9 kg` column) at the museum between visits.
3. **Bed Size for the `680 x 540 mm` Deck:** Cutting a single-piece `680 x 540 mm` structural deck and drilling/tapping a `280 x 280 mm` steel mast flange requires large-bed CNC/laser equipment and heavy metalworking tools.

### The Vienna 4-Site Split

| Facility | Location & Transit | Access & Cost | Primary Role in `saschirob` Build |
|---|---|---|---|
| **1. TMW techLAB** *(Technisches Museum Wien, 3rd Floor rear)* | Mariahilfer Str. 212, 1140 Wien (`U4 Margaretenguertel`, `Tram 52/60`) | **Free machine access**, pay consumables only (`EUR 0.10-0.30/g` filament, `EUR 0.50-2.00/min` laser, `EUR 5-15/sheet`). Book 2 wks ahead; gov ID required. | **Small/Medium Batch Fabrication:** SO-101 arm shells, Robonine parallel-jaw gripper links (`~170 g`), acrylic dark visor bezel (`180 x 110 mm`), camera/LiDAR brackets, PCB milling for the 12V fuse + E-stop distro board. |
| **2. Happylab Wien** *(2nd District)* | Schoenngasse 15-17, 1020 Wien (`U2 Vorgartenstrasse`) | **24/7 keycard access** (membership ~EUR 29-49/mo), **rentable project storage lockers**, industrial large-format tools. | **Heavy Chassis & Large-Bed Work:** Trotec Speedy 400 laser (`1000 x 610 mm` bed fits the full **`680 x 540 mm` deck** in one cut!), large CNC router (`Stepcraft` / shop router) for aluminum/birch-ply base plates, metal workshop for the **`280 x 280 mm` column pedestal flange**, Bambu Lab X1C / Prusa XL for the **`130 x 210 x 150 mm` landscape head shell**. |
| **3. Metalab** *(1st District Hackerspace)* | Rathausstrasse 6, 1010 Wien (`U2 Rathaus`) | Open evenings/nights (walk-in / member ~EUR 20/mo), strong Vienna robotics/ROS/Linux community. | **Evening Electronics & Bus Bring-Up:** 1 Mbps Feetech `STS3215`/`STS3095` TTL/RS485 bus debugging on logic analyzers/scopes, SMD reflow, XT60/XT90 harness crimping, LiFePO4 BMS wiring peer-review. |
| **4. Home Bench (Goliath)** *(Vienna Flat)* | Local workstation (`RTX 4090` + 1 Mbps serial bench) | 24/7, floor space + calibration weights | **Integration & Closed-Loop Testing:** Full assembly of the rolling chassis + `24 kg` LiFePO4/ballast pack, `rust-saschirob-mcp` live serial calibration, MuJoCo 3.x / Isaac Sim 5.1 digital twin loop, high-shelf (`1.65 m`) static/dynamic tip testing. |

*(Optional Backup: **Maker Austria**, Schoenbrunner Str. 125, 1050 Wien (`U4 Margaretenguertel`) -- great woodworking benches for the `600 x 600 mm` autonomous charging dock floor pad and pylon.)*

---

## 2. Subsystem-by-Subsystem Fabrication Routing

| Subsystem | Part / Dimension | Material | Target Venue | Machine / Tool | Est. Time |
|---|---|---|---|---|---|
| **Base Deck** | `680 x 540 x 12 mm` main plate (`bx = +50 mm` offset) | 12 mm Birch Multiplex or 6 mm 5083 Alu + 6 mm Acrylic top | **Happylab 1020** | CNC Router + Trotec Speedy 400 (`1000 x 610 mm` bed) | 1.5 h |
| **Mast Pedestal** | `280 x 280 x 40 mm` flanged column adapter + gussets | 8 mm Steel / 10 mm 6061 Aluminum plate | **Happylab 1020** | Metal bandsaw, drill press (M8/M10 bolt circle), tap set | 2.0 h |
| **Wheel Arches & Bumpers** | `2x` wheel-arch fenders (`200 mm` wheels) + front/rear bumpers (`460 mm`) | PETG (fenders) + 2020 Alu extrusion / TPU bumper strip | **TMW techLAB** | Industrial FDM (PETG) + miter saw | 4.0 h print |
| **Head Shell** | `130 x 210 x 150 mm` landscape head + ear pods + RGB-D brow | Matte White ASA/PETG + Dark Smoked 3 mm PMMA visor | **Happylab / techLAB** | Bambu X1C / Prusa MK4 + CO2 Laser (visor bezel) | 6.5 h print |
| **Arms (2x SO-101)** | `12x` structural links (`0.55 m` reach, `STS3095` shoulder mounts) | PETG-CF or PLA+ (`40%` gyroid infill, 4 perimeters) | **TMW techLAB** / **Happylab** | Queued across 2-3 FDM printers | 22-28 h total |
| **Grippers (2x)** | Robonine `84 mm` parallel jaw + histology/modular fingertips | PLA+ / PETG (`~170 g` per gripper) + `MF106ZZ` bearings | **TMW techLAB** | FDM printer + laser-cut fingertip pads | 3.5 h / side |
| **Power & Safety PCB** | 12V main bus distro, blade fuses, mushroom E-stop loop, `FE-URT-1` mount | FR4 copper clad + 3D-printed DIN/deck carrier | **TMW techLAB** / **Metalab** | techLAB PCB mill + Metalab ESD soldering station | 3.0 h |
| **Charging Dock** | `600 x 600 x 20 mm` floor pad + `420 mm` pylon + AprilTag `36h11` id 7 | 18 mm Multiplex plywood + acrylic contact block + paper tag | **TMW techLAB** / **Maker Austria** | Panel saw + CO2 laser + drill press | 2.0 h |

---

## 3. Pre-Visit Checklists

### Visit 1: TMW techLAB (Orientation + Gripper & Bracket Queue)
1. **Booking:** Reserve FDM printer + CO2 laser slot 2 weeks ahead at [technischesmuseum.at/en/exhibitions/techlab](https://www.technischesmuseum.at/en/exhibitions/techlab).
2. **Bring:**
   - Government-issued photo ID (mandatory at reception).
   - Exported watertight `.stl` / `.3mf` files for the Robonine parallel-jaw gripper and sensor mounts, plus `.dxf` / `.svg` for the `180 x 110 mm` dark acrylic head visor and dock contact plates.
   - One `STS3215` servo + `MF106ZZ` bearing in pocket to test-fit bearing bores and `25T` horn splines immediately off the printer bed.
3. **Verify on Site:** Confirm filament rate (`EUR 0.10-0.30/g`), PETG availability, and PCB-mill Gerber/KiCad workflow.

### Visit 2: Happylab Wien 1020 (Full-Size `680 x 540 mm` Base & Pedestal)
1. **Setup:** Complete online equipment quiz + safety briefing for CNC router and Trotec Speedy 400 laser.
2. **Bring:**
   - `680 x 540 mm` base deck DXF/STEP with pre-laid bolt patterns for:
     - Center column pedestal (`280 x 280 mm`, centered at `x = 0, y = 0`),
     - Outboard `200 mm` drive wheel motor brackets (`x = 0, y = +-245 mm` inner mount, wheel center `y = +-298 mm`),
     - 4 corner `80 mm` swivel caster top-plates (`x = +345 mm` front, `x = -245 mm` rear, `y = +-235 mm` -> `590 x 470 mm` support polygon),
     - Low-CoG battery/ballast tray (`320 x 280 mm` belly bay).
3. **Verify Before Cutting:** Dry-fit paper/cardboard template (`1:1` laser score on kraft paper) against the physical 3-stage lift column baseplate and drive motor brackets before routing aluminum/birch multiplex.

---

## 4. Non-Negotiable Safety Rules (Makerspace & Home Bench)

- **Pinch-Point Guards:** The 3-stage telescopic column (`700 mm` travel, `0.5x` middle stage mimic) has high shear force. Never power the column with bare hands inside stage overlaps; install 3D-printed telescopic wipers/shrouds first.
- **Safety Chain Local-Only:** Main 12V LiFePO4 fuse (`30A-40A` MIDI/MEGA fuse within `15 cm` of battery `+` terminal), physical mushroom E-stop on the top deck/head in series with actuator bus power, and certified MeanWell 12V bench PSU are sourced locally in Vienna (`Conrad` / `Reichelt`) -- never uncertified imports.
- **Anti-Tip Ballast Rule:** Never command full `0.65-0.70 m` lift extension with both arms reaching forward unless the **`24 kg` low-CoG battery/ballast pack** is bolted into the `680 x 540 mm` base deck.

---

## 5. Domestic Add-On Ecosystem (Wave 2 Practical Tooling)

The robot's arms are high-precision agile manipulators, not pack mules. Domestic chores become vastly more robust by offloading bulk mass to the base and adding targeted perception tools:

| Module / Add-On | Target STL Part | Function & Ergonomics |
|---|---|---|
| **Wrist Micro-Cam & LED Ring** | `08_wrist_micro_cam_ring_mount.stl` | Endoscopic eye-in-hand (`OV9734`/`OV9281` + ring LED) angled $25^\circ$ forward toward fingertips. Eliminates head camera occlusion: directly inspects kettle water gauge prisms (e.g. Zojirushi), checks remaining coffee beans in opaque canisters, and reads medicine expiry codes. |
| **Drop-In Cargo & Butler Tray** | `09_base_modular_caddy_receiver_bracket_pair.stl` | Matched pair of chamfered guide brackets on the rear base deck ($z \approx 0.18\,\text{m}$). Allows the robot or human to drop in modular baskets (IKEA VARIERA / Eurobox) for groceries, laundry items, or a beverage caddy (Rauch Happy Day juice cartons / water glasses) with $0\,\text{N}\cdot\text{m}$ arm holding torque. |
| **Base Vacuum + Arm Wand** | Base Holster + Column Clip | Heavy 12V cordless vacuum motor, battery, and HEPA filter sit as low ballast on the base deck. Lightweight flexible corrugated hose extends up to a magnetic holster; arm manipulates only a $<120\,\text{g}$ 3D-printed crevice wand for countertops and tables. |
| **Easy-Grip Tool & Sprayer Adapter** | `10_easy_grip_tool_and_spray_adapter.stl` | Universal clamp sleeve that locks onto screwdriver handles and household trigger-spray bottles (Cif / Ajax / Frosch). Converts horizontal parallel-jaw closing force into direct trigger actuation without slipping. |

