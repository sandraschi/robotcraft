# Boomy Drawbridge Box: Laser-Cut Fabrication Specification

**Site:** Happylab Wien (1020 Wien, Postpartner / Maker Area)  
**Machine:** Trotec Speedy 400 (80W / 120W CO2 Laser)  
**Material:** 4.0 mm Birch Plywood (Standard Happylab material shelf)  
**Estimated Cut Time:** 3 minutes 40 seconds  
**Purpose:** Snug-fitting presentation enclosure for Yahboom Boomy robocar with down-flip front drawbridge for the TU Wien club demo cold open.

---

## 1. Dimensional Envelope

| Dimension | Inner Clearance | Outer Enclosure (4mm stock) | Notes |
|---|---|---|---|
| **Length (Depth)** | 195 mm | 203 mm | Accommodates Boomy chassis + rear battery pack |
| **Width** | 160 mm | 168 mm | Accommodates Mecanum wheel stance + 7.5mm side margin |
| **Height** | 135 mm | 143 mm | Accommodates PTZ camera gimbal + mounted micro-projector |

---

## 2. Structural Features

```
          ┌───────────────────────────────────┐
          │             TOP PANEL             │
          │         [Neodymium Magnet Catch]  │
          ├───────────────────────────────────┤
          │                                   │
          │                                   │
          │         FRONT FLAP / DRAWBRIDGE   │
          │         (Falls forward on table)  │
          │                                   │
          │                                   │
          ├─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─┤  <-- Piano Hinge / Print-in-Place Hinge
          └───────────────────────────────────┘
               Tabletop Desk Surface (Floor)
```

1. **Finger-Joint Construction:** 12mm pitch finger joints on Left, Right, Rear, Top, and Bottom panels for high rigidity with standard PVA wood glue.
2. **Down-Flip Front Drawbridge:**
   - Front panel is hinged along its bottom edge.
   - When released, it drops flat onto the tabletop surface, forming a smooth 4mm ramp for Boomy to roll forward out of the box.
3. **Magnetic Latch & Release Mechanism:**
   - Top edge features a small $8\times 2\text{mm}$ countersunk neodymium magnet.
   - Released from within either by a tiny micro-servo arm on Boomy or an internal solenoid tap that pushes the catch past the magnetic threshold.

---

## 3. Trotec Laser Parameters (4mm Birch Plywood)

- **Vector Cut (Red hairline #FF0000, 0.01mm):**
  - Power: 75%
  - Speed: 1.2%
  - Frequency: 1000 Hz
  - Air Assist: ON
- **Engrave / Text (Black #000000):**
  - Text: *"Vienna Open Humanoid Initiative - Project Saschirob"*
  - Power: 45%
  - Speed: 60%
  - 500 DPI

---

## 4. Assembly Steps (At Happylab Workbench)

1. Laser cut the 6 panels from a single $600\times 400\text{mm}$ sheet of 4mm birch plywood.
2. Dry-fit left, right, bottom, back, and top panels.
3. Apply wood glue to finger joints and clamp for 15 minutes.
4. Mount the bottom brass piano hinge (or 3D-printed PETG hinge) connecting the bottom panel to the front flap.
5. Press-fit the $8\times 2\text{mm}$ magnet into the top lid lip and the steel strike washer on the front flap.
6. Test Boomy rollout clearance: robot rolls out smoothly onto desk without snagging.
