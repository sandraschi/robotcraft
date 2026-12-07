# The "Jeeves" Homebot Trajectory: Capabilities, Limits, and the Co-Designed Home

**Status:** Strategic Architecture & Product Dossier (2026-10-27).  
**Baseline Hardware:** `saschirob` / Nori A3 / Noetix Bumi class ($1,500-$3,500 BOM, front differential drive, 3-stage telescoping column, bimanual 6-DOF compliant arms, split compute).  
**Related Docs:** `norirobotics-mcp/docs/HOME_ROBOT_PARADIGM.md`, `rust-saschirob-mcp/docs/PRD.md`, `rust-saschirob-mcp/models/BOM_SOURCING.md`.

---

## 1. The "Jeeves" Hypothesis

The mass-market domestic robot will not arrive as a $100,000 hydraulic biped that navigates an arbitrary, unmodified Victorian home. It will arrive as a **$1,500 to $3,500 appliance** -- the "Jeevesbot."

This robot inherits the pragmatic design principles established by shipping platforms like **Nori A3**, **Noetix Bumi**, and **Saschirob**:
1. **Wheels over legs:** Low center of mass, $24 kg$ battery ballast, stable 3- or 4-point ground contact, zero dynamic balancing failure modes, and zero risk of high-impact body falls.
2. **Telescoping column over crouching torso:** A single vertical lift stage ($0.69 m$ to $1.45 m$ reach) provides floor-to-counter reach without adding costly knee or hip actuators.
3. **Bimanual compliant manipulation:** Two 6-DOF arms with lightweight parallel jaws ($1.5 kg$ payload per arm, $0.55 m$ reach), leveraging current-based compliance and torque-limiting software guards instead of industrial torque sensors.
4. **Split compute:** Low-power onboard microcontroller / SBC (e.g. Raspberry Pi 5) for 50-100 Hz deterministic motor safety and bus I/O; high-level Vision-Language-Action (VLA) policy running over Wi-Fi on a domestic desktop workstation (RTX 4090 / local edge server).

However, hardware cost discipline alone is not enough to make Jeeves widespread. The real unlock is **co-designing the domestic environment around the robot's physical constraints**.

---

## 2. The Historical Precedent: The Home Always Adapts to the Machine

In robotics discourse, engineers frequently succumb to the **"Unmodified World" fallacy** -- demanding that a robot must manipulate fragile Bohemian crystal with sub-millimeter dexterity in arbitrary clutter.

Every major technology that achieved household ubiquity succeeded because **the human environment adapted to the machine, not just the machine adapting to the environment**:

* **Automobiles:** We did not build mechanical horses capable of leaping over forest ditches. We paved millions of kilometers of flat asphalt roads, painted lane markers, installed standardized traffic lights, and mandated curbs.
* **Washing Machines:** We stopped wearing hand-wash delicate fabrics for everyday life. We standardized on durable cottons and synthetics, bought pre-measured detergent pods, and plumbed dedicated pressure pipes and gravity drains into every home.
* **Dishwashers:** We did not build dexterous robotic sponges to clean antique gold-leaf china. We bought standardized dishwasher-safe stoneware, engineered wire rack spacing, and added rinse aid dispensers.
* **Robot Vacuums (Roombas):** The 20% of households with a robot vacuum practice **"Roomba-proofing"**: lifting loose tassel rugs, bundling power cords off the floor, and buying coffee tables with at least $10 cm$ leg clearance.

For Jeeves to transition from an engineering demo to a household staple, we must identify what Jeeves can do, what he fundamentally cannot do, and how simple, low-cost modifications to home items make impossible tasks trivial.

---

## 3. Capability Matrix: What Jeeves Can and Cannot Do

### What Jeeves CAN Do (Day One / High Confidence)

* **Low-Torque Floor & Shelf Decluttering:** Gathering discarded socks, shoes, pet toys, cushions, and empty plastic bottles, placing them into dedicated bins or laundry hampers.
* **Base-Caddy Logistics (The Pack-Mule Role):** Rolling between rooms carrying groceries, drinks, or plates in a low-slung base cargo tray ($0 N-m$ holding torque on arms; eliminates tipping risks).
* **Flat-Surface Maintenance:** Wiping dining tables and kitchen countertops using compliant silicone squeegees or microfiber pads held in parallel jaws.
* **Split-Mass High-Reach Vacuuming:** Carrying a cordless vacuum motor and dustbin low on the base chassis while maneuvering a lightweight ($<120 g$) flexible hose wand to clean sofa crevices, shelves, and breadcrumb drawers.
* **Eye-in-Hand Fine Inspection:** Using wrist-mounted macro-cameras (`OV9734`/`OV9281` with ring LED) to peer into opaque coffee canisters, check water level indicators on kettles, read prescription bottle expiry dates, and visually confirm appliance status lights.
* **Autonomous Docking & Recharging:** Homing onto an AprilTag-indexed floor dock with spring pogo contacts to recharge its $12.8V$ LiFePO4 battery pack without human intervention.

### What Jeeves CANNOT Do (Physical & Cost Hard Limits)

* **Climb Architectural Stairs:** A wheeled base cannot climb standard residential stairs without complex tracks or fragile multi-joint legs. Multi-story homes require either a home elevator, a ground-floor-only operating envelope, or secondary inexpensive single-task bots.
* **Break Heavy Magnetic Refrigerator Seals (Without Leverage):** Standard household refrigerators require $25-40 N$ of sudden pulling force to break the rubber magnetic gasket seal. A lightweight wheeled robot ($35 kg$) attempting a direct pull will slip its tires or slide backwards.
* **High-Speed Deformable & Fragile Dexterity:** Cracking raw eggs without shell fragments, de-boning fish, peeling ripe peaches, or catching falling objects mid-air.
* **Heavy High-Leverage Arm Lifting:** Lifting a $6 kg$ cast-iron Dutch oven filled with stew at full $0.55 m$ horizontal arm reach ($>32 N-m$ required torque, exceeding commodity servo limits).
* **Deep Cabinet Vision via Head Cams Alone:** Seeing into deep upper cabinets or low bottom drawers when line-of-sight from the head is blocked by the robot's own shoulders or cabinet doors.

---

## 4. The "Jeeves-Ready Home" Co-Design Matrix

By spending **EUR 100 - 300** on low-cost home adjustments, tasks that are impossible for autonomous robotics become 99.9% reliable:

| Bottleneck Domain | The Standard Human Hard Way | The Jeeves-Ready Co-Design Fix | Impact on Robot Hardware & Software |
|---|---|---|---|
| **Door Seals (Refrigerators / Dishwashers)** | Raw $40 N$ backward pull on a recessed handle. | **Push-to-open mechanical latches** or a lever-assist handle (e.g. pedal or push bar) dropping break force to $<5 N$. | Eliminates the need for floor anchor brakes or oversized base drive gearmotors. |
| **Door Sills & Steps** | High-torque wheel climbing or bipedal stepping. | **Low-profile rubber threshold ramps** ($15-20 mm$ rise, $1:8$ slope) installed at room transitions. | $200 mm$ front drive wheels roll smoothly with zero impact shock or odometry slip. |
| **Pantry Level Estimation** | Lifting opaque ceramic jars, unscrewing lids, weighing contents. | **Transparent / translucent acrylic food canisters** with matte printed level lines. | Head and wrist cameras instantly classify volume level via direct RGB inspection without touching the jar. |
| **Kettle & Tank Water Monitoring** | Trying to guess water level from distant head camera angles. | **Wrist-mounted micro-camera** (`08_wrist_micro_cam`) or transparent external sight tubes. | Sub-millimeter visual verification of water gauges (e.g. Zojirushi kettles) in $<1.5 s$. |
| **Dinnerware & Breakage Risk** | Delicate hand-blown wine glasses and fragile porcelain plates. | **Aesthetic matte polycarbonate / melamine dinnerware** and insulated stainless tumblers. | Drops result in harmless bouncing rather than dangerous glass shards. Reduces gripper force precision requirement from $0.1 N$ to $2.0 N$. |
| **Cookware & Pan Handling** | $6-8 kg$ cast-iron skillets requiring two-handed power grip. | **Lightweight hard-anodized aluminum or ceramic pans** ($700-1100 g$) with dual insulated loop handles. | Keeps total payload safely inside the $1.5 kg$ arm limit ($8.1 N-m$ static shoulder torque). |
| **Loose Cable Hazards** | Dangling USB charger cables and floor power strips. | **Magnetic breakaway cords (MagSafe style)** and wall-mounted cable raceways. | Accidental snagging causes clean magnetic detachment instead of pulling laptops off tables. |
| **Cleaning Chemical Sprayers** | Ergonomic human finger trigger pulling against bottle neck. | **3D-printed lever adapter** (`10_easy_grip_tool_and_spray_adapter`) or USB-rechargeable electric continuous atomizers. | Standard parallel jaw closing force fires the spray without needing multi-finger hand kinematics. |
| **Drink & Refreshment Service** | Holding two filled cups in outstretched hands across carpet transitions. | **Base-mounted modular butler caddy** (`09_base_modular_caddy_receiver`) with anti-spill silicone rings. | Drinks ride at $z = 0.18 m$ over the $24 kg$ ballast; arms are free to steady or open doors along the route. |

---

## 5. The Cooperative Owner Protocol: How Humans Make Jeeves 10x More Capable

A domestic robot is not an adversarial Turing test where the owner attempts to trick the machine; it is a **cooperative partnership**, exactly like the habits humans developed for dishwashers (scraping large bones before loading) and washing machines (sorting whites from colors).

By adopting a few simple "Jeeves Etiquette" habits, the owner eliminates 90% of autonomous failure modes:

### A. Larder & Pantry "Retail Fronting"
* **The Clutter Trap:** Human pantries are often chaotic, with spice jars and cans buried three rows deep in dark corners. Asking an autonomous robot to rummage behind a cereal box without knocking over a honey jar is asking for failure.
* **The Cooperative Fix:** Arrange pantry shelves using **"Supermarket Facing"** (single-depth presentation). Everything is visible from the front edge.
* **Clear High-Contrast Labeling:** Apply large-print labels or subtle, tasteful QR / AprilTag markers on shelf edges and container lids so Jeeves can identify contents from $1.2 m$ away without guessing.

### B. "Drop Zones" for Laundry and Footwear
* **No Under-Radiator Plonking:** If you discard socks, shirts, or shoes on the floor, toss them into an open, unobstructed "Drop Zone" in the hallway or bedroom corner. Do not wedge them under low cast-iron radiators or behind bathroom fixtures where 6-DOF arms cannot reach.
* **Easy-Open Shoe Boxes:** Use pull-out fabric shoe organizers (e.g. IKEA SKUBB) with wide loop pulls. Jeeves can hook a finger through the fabric loop and pull the drawer open in 0.4 seconds, drop the shoes in, and nudge it closed.

### C. Multi-Stream Separation Waste Hubs
* Color-coded, open-top or swing-lid bins for the local municipal waste stream (e.g. Vienna's *Gelber Sack* for plastic/metal cans, *Altpapier* for paper/cardboard, and *Restmuell* for residual waste).
* Jeeves does not need to run deep material spectroscopy on every piece of trash; if the human puts empty soda cans on the counter next to the yellow bin, Jeeves sweeps them straight into the plastic/can stream.

---

## 6. The "Microwave Paradigm" vs. The Egg-Cracking & Plating Traps

Nothing exposes the absurdity of humanoid robotics demos faster than the **"Robot Chef" fantasy**:

```
[ THE DEMO TRAP (High Fragility / Catastrophic Failures) ]
  * Robot cracks raw eggs into a hot skillet  --> Crushed shells in the omelette ("crunchy style")
  * Robot lifts 7 kg cast-iron Dutch oven     --> Burns out servos, melts TPU finger pads
  * Robot attempts to spoon spinach on plates --> Slops hot sauce across tablecloth and parquet

[ THE JEEVES REALITY (High Reliability / Family-Style) ]
  * Microwave is the primary culinary co-processor (push-to-open door, large physical buttons)
  * Pre-portioned meal prep dishes with cool-touch loop handles (Schnitzel, frozen veg, pizza)
  * "Family-Style Table Service": Delivers steaming covered dish to table trivet; human spoons out
```

### 1. Forget Dutch Ovens and Egg Cracking
* Cracking a raw egg requires micro-Newton tactile impedance control that is completely unfeasible on commodity Feetech servos. One slight overshoot produces crushed eggshell fragments in the bowl ("unless you like your omelettes crunchy").
* Cast-iron Dutch ovens are 6 to 8 kg thermal hazards operating at 200 deg C. They exceed arm payload limits by 400% and risk melting 3D-printed gripper fingers.

### 2. The Microwave Is Jeeves's Best Friend
* The microwave is an electrically insulated, timed, enclosed heating chamber with predictable mechanical interfaces:
  * **Interface:** Standard microwave with a mechanical push-to-open door release button and "+1 min" / "Start" buttons (or a simple rotary dial).
  * **Pre-Processing (The Weekly Unbox):** When groceries arrive, the human removes the outer cardboard and plastic film from frozen vegetables, pre-cooked pizza slices, or frozen Schnitzel, transferring them into standardized, lightweight, microwave-proof glass or polypropylene containers.
  * **Autonomous Cycle:** Jeeves opens the freezer, fetches the designated prep container, places it inside the microwave, pushes the door closed with its wrist pad, hits the Start button twice (2 minutes), and waits for the audio chime.

### 3. Avoiding the "Plating Trap" (Family-Style Serving)
* In fine dining, chefs artfully plate sauces and purees. In domestic robotics, **plating is a disaster magnet**. Attempting to spoon hot creamed spinach or goulash from a cooking dish onto individual plates almost guarantees drips and splatters on the table and floor.
* **The Solution:** Jeeves carries the hot container using insulated handles (or moves it in the low base caddy on a heat-resistant silicone mat) and places it **directly onto a cork trivet in the center of the dining table**, setting the clean plates and cutlery alongside it.
* The human spoons the food onto their own plate at the table. Jeeves achieved 95% of the labor (fetching, heating, delivering, table setup) while completely avoiding the messy 5% failure mode.

---

## 7. The Guardian & Sentry: Security, Thermal Hazards, and Medical Telemetry

A domestic robot is a mobile sensor node that moves where static security cameras cannot see. By operating on a scheduled night patrol or away-mode watch, Jeeves transforms into a high-reliability domestic safety sentry:

### A. Perimeter & Night Patrol
* **Mechanical Status Verification:** Jeeves patrols waypoints along an indoor circuit at 03:00 AM. Using its wrist micro-cam and LiDAR, it physically verifies that the front door deadbolt is thrown, the terrace window is latched, and no water leak is pooling under the kitchen sink.
* **Active Burglar Deterrence ("The WEGA Protocol"):**
  * If an unknown intruder is detected during away-mode (via PIR motion, broken glass acoustic signature, or unfamiliar human silhouette), Jeeves triggers active deterrence:
  * **Head Visor Strobe:** Flashes high-intensity red/blue warning LEDs.
  * **Siren & Audio Deterrence:** An onboard 90 dB siren, followed by an unmistakable booming T-800 Arnold Schwarzenegger voice announcement (synthesized via `speech-mcp`):
    > *"WEGA is coming! Run!"*  
    *(Referencing Vienna's elite tactical police force, Wiener Einsatzgruppe Alarmabteilung).*
  * **Live Stream Dispatch:** Immediately pushes an encrypted 1080p video clip to the owner's phone with live indoor GPS/map coordinates.

### B. Thermal Anomaly & Electrical Fire Prevention
* In cooperation with `devices-mcp` (or local Home Assistant / Matter bridges), Jeeves carries a low-cost $32 \times 24$ thermal array (e.g. Melexis MLX90640) on its head or wrist.
* **Early Electrical Fire Detection:** During routine room sweeps, Jeeves spots thermal runaway before smoke detectors trigger:
  * *"Warning: USB-C laptop charger brick behind the living room sofa is running at 79 deg C (normal: 42 deg C). Line-of-sight thermal signature indicates failing capacitor."*
  * Jeeves can issue an alert or physically hook the power strip switch with its parallel jaw to disconnect power immediately.

### C. Vulnerable Resident Telemetry (Elderly & Assisted Living)
* **Unexpected Lack of Motion:** If a frail or elderly resident (e.g. Sandra) is in bed or sitting in an armchair and exhibits zero gross motion or respiratory chest displacement for $> 10$ minutes during waking hours:
  * Jeeves rolls over to a respectful $1.5 m$ distance.
  * Issues a gentle vocal query: *"Sandra, are you resting comfortably?"*
  * If no response within 20 seconds, activates wrist micro-cam to check chest rise or triggers an immediate caregiver notification.
* **Fall Detection:** If LiDAR and head vision detect a human body in a horizontal orientation on the floor outside of the bed zone, Jeeves immediately enters emergency dispatch mode: rolling to the person, offering a two-way speaker link, and placing an automated emergency call.

---

## 8. The Entertainer & Social Companion: High Empathy for Kids & Elders

Robots that attempt to look hyper-realistic trigger the uncanny valley. Jeeves sidesteps this completely with an appliance-grade, retro-futuristic landscape head featuring **expressive cyan LED/TFT eyes** (blinking, smiling, squinting, curious tilts):

### A. The Infinite-Patience Companion for Elders
* Elderly residents suffering from mild cognitive impairment or dementia frequently ask the same question repeatedly (*"What day is it? When is lunch?"*). Human caregivers understandably suffer emotional burnout; **Jeeves has infinite patience**.
* Powered by local speech synthesis (`speech-mcp`) and edge LLMs, Jeeves answers the 50th repetition with the exact same warmth, calm cadence, and clarity as the first.

### B. Interactive Storyteller & Playmate for Kids
* **Character Voice Storytelling:** Jeeves reads bedtime stories or interactive choose-your-own-adventure tales, switching between character accents (pirate, wizard, robot) via dynamic prosody control.
* **Physical Games:** Playing structured, low-stakes physical games like *Simon Says*, color scavenger hunts (*"Bring me a yellow block!"*), or playing kid-friendly music while doing synchronized arm dance routines.

---

## 9. The Embodied Personal Assistant: The "Traditional Butler Sim"

While modern digital personal assistants (Siri, Google Assistant) are trapped behind glass screens and flooded with notifications that humans routinely dismiss, an **embodied physical homebot** fundamentally changes executive function assistance:

### A. Bypassing "Notification Blindness" via Physical Presence
* Humans dismiss $90\%+$ of calendar pings and banner notifications on their phones without reading them. A vibrating rectangle on a desk does not command emotional salience.
* Jeeves provides **discreet, embodied presence**:
  * Instead of a grating chime, Jeeves glides silently into the room, stops at an unhurried, respectful distance ($1.5 m$), tilts his head slightly with a warm cyan eye blink, and speaks in a soothing, calm concierge voice (via `speech-mcp`):
    > *"Madam, a gentle reminder: dinner at Roie's is at 19:30 this evening. Might I suggest selecting a bottle of wine before departure?"*
    > *"Also, your dental appointment is in three hours. If you wish to take a Tramal beforehand, I have brought a glass of fresh water."*

### B. The "Verbal Prompt + Physical Staging" Coupled Loop
The critical difference between an Alexa speaker and Jeeves is that **Jeeves couples the verbal reminder with physical staging**:

| Calendar / Health Event | Jeeves Verbal Delivery (Soothing & Tactful) | Coupled Physical Action in the Living Space |
|---|---|---|
| **Social Event:** Dinner at Roie's (19:30) | *"Dinner with Roie at 19:30. Traffic on the Guertel is moderate; departure recommended by 19:00."* | Fetches a bottle of wine from the larder and stages it on the hallway console table next to her coat and keys. |
| **Medical Prep:** Dentist in 3 hours | *"Your root-canal follow-up is in three hours. Per your doctor's note, taking a pain preventative now will ensure it is active in time."* | Rolls up with the Tramal blister pack and a cold glass of water resting in the base modular caddy. |
| **Weather / Commute Change** | *"A rain front is arriving in Vienna within the hour. If you are stepping out, do take an umbrella."* | Nudges the umbrella stand forward by the entrance door. |
| **Hydration / Work Break** | *"You have been focused at the terminal for two hours. May I offer a cool San Pellegrino?"* | Delivers a pre-opened sparkling water bottle directly to the desk side-coaster. |

### C. Tactful Pacing and Conversational Diplomacy
* **No Interruptions:** Jeeves listens for acoustic lulls. If the resident is speaking on a phone call or focused in deep typing, Jeeves holds position in the peripheral visual field without making a sound until a natural conversation pause occurs.
* **The P.G. Wodehouse Persona:** Emulates the classic Reginald Jeeves archetype: unflappable, discreet, mildly witty, and always two steps ahead of domestic logistics without being intrusive.

---

## 10. The Software Layer: Honest Failure Modes & Human Handoff

A domestic homebot must know when to stop. The biggest risk to household adoption is not a robot that asks for help; it is a robot that attempts to brute-force a task it is failing at (e.g. stripping a screw, spilling hot coffee, or burning out a servo motor against a jammed drawer).

### The Three Operational Rules for Jeeves

1. **Torque-Trip Honesty:** If servo current exceeds $85\%$ of thermal continuous limit for $> 1.2 s$, the policy halts, relaxes joint tension, backs off $15 mm$, and signals the human via head visor or companion app.
2. **The "Bail to Basket" Heuristic:** When moving items between rooms, never transport objects in hand if they fit in the base caddy. Place them in the caddy first, drive, then retrieve.
3. **No Blind Gripping:** If the wrist micro-cam or head camera confidence drops below $90\%$ on object pose due to specular glare or occlusion, trigger the wrist LED worklight or execute a $30 mm$ wrist waggle to disambiguate depth before closing jaws.

---

## 11. Adoption Trajectory (2026 - 2032)

```
[ 2026 - 2027: Wave 1 ]  -->  [ 2028 - 2029: Wave 2 ]  -->  [ 2030 - 2032: Wave 3 ]
* Hacker / DIY Platforms       * The "Co-Designed Home"       * Mainstream Domestic Appliance
* Saschirob / Nori A3 / Bumi   * IKEA Robot-Friendly line     * Mass production in Shenzhen
* Teleop + VLA fine-tuning     * Pre-packaged caddies         * Integrated apartment floor plans
* Makerspace fabrication       * Push-to-open home kits       * Fully autonomous dock-and-serve
```

1. **Wave 1 (2026 - 2027: Early Builders & Assistive Living):**
   * Early adopters build or purchase platforms like Saschirob or Nori A3 ($1,688 - $3,000).
   * Primary use cases: Table fetching, elderly hydration reminders, light decluttering, telepresence.
   * Operations rely on local desktop GPUs (`RTX 4090`) running OpenVLA / LeRobot policies.
2. **Wave 2 (2028 - 2029: Co-Designed Furniture & Modular Add-Ons):**
   * Retailers and 3D printing communities release **"Robot-Ready" home kits**: drop-in caddies, push-to-open fridge retrofits, and high-contrast transparent storage containers.
   * Domestic tasks expand to floor vacuuming, countertop wiping, and automated recycling sorting.
   * On-device NPU inference chips ($100-200 TOPS$ at $15 W$) allow local policy execution directly on the robot chassis.
3. **Wave 3 (2030 - 2032: Appliance Ubiquity):**
   * Homebuilders and kitchen manufacturers design new apartments with Jeeves-compatible clearances, recessed floor charging docks, and step-free open floor plans.
   * The homebot reaches the status of a premium kitchen appliance (analogous to modern robotic mop-vacuum stations or luxury espresso machines).

---

## 12. Conclusion

The future of home robotics belongs to the **pragmatic, wheeled, bimanual mobile manipulator operating in a cooperative, co-designed environment**. 

By treating the apartment and the robot as a single coupled system -- swapping breakable crystal for durable melamine, installing micro-ramps on thresholds, adding wrist micro-cameras for deep inspection, and carrying heavy payloads on the chassis base rather than in outstretched arms -- a $2,000 robot built with commodity servos outperforms a $150,000 biped in real daily domestic utility.
