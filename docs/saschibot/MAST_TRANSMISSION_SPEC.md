# Saschirob Mast Transmission Specification: Cascaded HTD-5M Timing Belt & Dual IGUS Rail

**Status:** P2 Mechanical Engineering Specification (2026-10-28)  
**Target:** TU Wien Mechatronics & Mechanical Engineering Peer-Review  
**CAD Counterpart:** [`models/freecad/saschirob_skeleton.FCStd`](https://github.com/sandraschi/rust-saschirob-mcp/models/freecad/saschirob_skeleton.FCStd)  
**Simulation Link:** [`simulation/mujoco/saschirob.xml`](https://github.com/sandraschi/rust-saschirob-mcp/simulation/mujoco/saschirob.xml) (`lift_stage1`, `lift_stage2`, `lift_stage3`)

---

## 1. The Core Engineering Challenge: Overhung Cantilever Moment

When Saschirob extends its 3-stage telescopic column to its design-target maximum reach ($1.85\text{ m}$ eye level, $1.65\text{ m}$ shoulder height - sim-validated to $1.40\text{ m}$ on the 700 mm stroke today) and both bimanual arms extend forward carrying a payload ($2\times 1.5\text{ kg} + 2\times 0.6\text{ kg}$ arm mass):
* Forward lever arm: $L_{\text{arm}} \approx 0.55\text{ m}$
* Overhung payload + arm mass: $m_{\text{load}} \approx 4.2\text{ kg} \implies F_{\text{down}} \approx 41.2\text{ N}$
* **Cantilever Pitching Moment:** $M_{\text{pitch}} = 41.2\text{ N} \times 0.55\text{ m} \approx 22.7\text{ Nm}$

A cheap leadscrew or center ball-screw placed off-center will immediately bind and jam the sliding stages under this moment. 

---

## 2. The Solution: Dual IGUS Drylin W Rails + Cascaded Timing Belt

```
                                  [STAGE 3: Torso & Arm Mount]
                                              ▲
                           Stage 2 Belt       │ 2:1 Mechanical Advantage
                           Cascade            │
                                  [STAGE 2: Intermediate Carriage]
                                              ▲
                           Stage 1 Belt       │ Direct Driven (1:1)
                           from Base Motor    │
                                  [STAGE 1: Fixed Base Column (Pedestal)]
                                  [Motor: Feetech STS3215 / Planetary NEMA 23]
```

### 2.1 Linear Guidance: Dual IGUS Drylin W Profile
* **Rails:** 2x `WS-10-40` hard-anodized aluminum double rails mounted on the outer faces of Stage 1.
* **Carriages:** Self-lubricating polymer liners (`JUM-02-10` iglidur J).
  * Dirt- and dust-immune (zero grease required, safe around home environments and fabric).
  * High static load rating: each carriage block supports up to $1,200\text{ N}$ radial / moment load, providing a safety factor $> 10\times$ against our $22.7\text{ Nm}$ moment.

### 2.2 Drive Transmission: Continuous Cascaded HTD-5M Timing Belt
* **Belt Spec:** Continuous HTD-5M (5 mm pitch, 15 mm width, steel-cord reinforced polyurethane).
* **Motor & Gearbox:**
  * Option A: High-torque NEMA 23 stepper with 5:1 planetary reduction + 20-tooth HTD pulley.
  * Option B: Dual bus-synchronized Feetech STS3215 (magnetic absolute encoder feedback, holding torque $30\text{ kg}\cdot\text{cm}$ each).
* **Cascade Rigging:**
  * **Stage 1 (Motor to Stage 2):** Motor pulley drives a closed belt loop on Stage 1 fixed column, moving Stage 2 upward at velocity $v$.
  * **Stage 2 (Stage 2 to Stage 3):** An internal cascading belt anchored at the bottom of Stage 1 wraps around a top idler pulley on Stage 2 and attaches to the bottom of Stage 3.
  * **Result:** As Stage 2 rises by $\Delta h$, Stage 3 automatically rises by $2\times \Delta h$.
  * Full travel ($700\text{ mm}$) achieved in under **2.2 seconds** with perfectly synchronized extension.

---

## 3. Backlash & Gravity Compensation

1. **Deadweight & Gravity Bias:** The column and bimanual torso mass ($9.2\text{ kg}$) naturally keeps the belt in continuous downward tension, eliminating directional backlash during downward motion.
2. **Constant-Force Spring Assist:** Dual SUS301 constant-force coiled springs ($2\times 35\text{ N}$) mounted inside the pedestal provide passive gravity offloading, reducing motor holding current by 75% when stationary.
3. **Emergency Power-Loss Holding:** An electromagnetic power-off friction brake on the drive shaft engages within $30\text{ ms}$ of main E-stop or power disconnect, preventing the mast from dropping unexpectedly.

---

## 4. Fabrication Routing & Parts Sourcing

| Part | Spec | Qty | Source / Venue | Cost Est. |
|---|---|---|---|---|
| Linear Rails & Carriages | IGUS Drylin W `WS-10-40` (750 mm) | 2 sets | IGUS Austria / RS Components | €95 |
| Timing Belt & Pulleys | HTD-5M 15mm steel-core + 20T pulleys | 2 sets | Dold Mechatronik / Mädler | €42 |
| Pedestal Flange Plate | 8 mm 6061 Alu / S235 Steel (`280 x 280 mm`) | 1 | Happylab 1020 (Metal workshop) | €25 |
| Constant-Force Springs | SUS301 (35 N nominal, 800 mm stroke) | 2 | Lee Spring / Sodemann | €30 |
| Mast Gussets & Brackets | 3D-printed PETG-CF (4 perimeters, 45% gyroid) | 4 | TMW techLAB (Bambu X1C) | €12 (filament) |
