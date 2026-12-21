# PRD: Robocar - own-design mecanum robocar in size classes, tabletop to monstrous

**Status:** Planned. Design stage: nothing bought, drawn in CAD or built. Every figure below is a
planning figure, not a measurement.
**Owner:** robotcraft (robot, firmware, control, simulation). makercraft owns the build-pack
format and gates; boardcraft would own the HAT PCB (section 6).
**Started:** 2026-12-21, from Sandra's brief.

## 1. Goal

An own-design robocar in the spirit of the Yahboom Raspbot (Boomy): metal frame, mecanum wheels,
actuators and sensors, an ESP32 for low-level control, a Raspberry Pi with a HAT for the high
level, stereo and/or gimballed camera, a front claw, and a gimballed claw on the bigger sizes.
One design family whose size is set by choosing a class, from a tabletop car to a machine large
enough to carry real loads.

The bought Yahboom Boomy stays what it is: driven by `yahboom-mcp` / `rust-yahboom-mcp` and
described by `mcp-central-docs/standards/YAHBOOM_ROBOTICS_STANDARD.md`. The robocar is its
own-design successor, not a replacement of those servers.

Archetypes (`docs/ARCHETYPES.md`): class S/M covers the Silent Running drones and an R2-D2-style
tool turret, class L with a mast is the Rosie-like housekeeper, class XL with tracks and two arms
is the Johnny-5-style base. Use them as shorthand only, never as names or looks of a product.

## 2. Size is a class, not a slider

The frame geometry scales continuously, but motors, battery voltage, wheel size, motor drivers
and claw type change in steps. So the size is chosen from four classes; within a class the frame
dimensions are parameters.

| Class | Planning footprint | Payload target | Battery | Wheels | Manipulator |
|---|---|---|---|---|---|
| Snake | about 5-8 cm diameter, 1-2 m long, 8-16 segments | camera and sensors only | tethered power, or small cells per segment | none: each segment has its own joint motors (serpentine and rolling gaits) | none; camera, microphone, CO2 and gas sensor in the head |
| S tabletop | about 20 x 15 cm (Raspbot size) | under 1 kg | 2S Li-ion, 7.4 V | 60-80 mm mecanum | front claw (servo) |
| M | about 50 x 40 cm | about 10 kg | 4S, 14.8 V or 12.8 V LiFePO4 | 100-150 mm mecanum | front claw, optional pan-tilt claw |
| L | about 1 x 0.8 m | about 50 kg | 24-25.6 V LiFePO4 | 200 mm mecanum | gimballed claw (2-3 axis) |
| XL monstrous | about 2 x 1.5 m | 200 kg and up | 48 V LiFePO4 | tracks or pneumatic wheels outdoors, mecanum indoors | gimballed claw or arm; candidate base for builderbot block laying |

Mecanum wheels need hard, flat floors. On a building site (gravel, mud) the XL class takes a
swappable track or pneumatic-wheel drive module; the controller does not care which.

### 2.1 Crawler variant (L and XL on tracks): rubble, stairs, collapse sites

The track module turns L or XL into a crawler for terrain mecanum wheels cannot handle: rubble,
stairs, mud, collapsed buildings. Design rules taken from disaster robotics (general knowledge,
not yet researched):

- **Flippers.** Front (and optionally rear) track flippers that tilt to climb stairs and steps,
  the PackBot and Quince pattern.
- **Tether first, radio second.** Radio dies in concrete and steel; a tether carrying power and
  data (fibre or Ethernet) is the primary link, with radio as backup and relay drops.
- **Cheap enough to lose.** Disaster robots often do not come back. The crawler is built from the
  standard robocar parts so a lost one is replaceable.
- **Radiation is out of scope.** Hardened electronics are a different league (Fukushima crawlers
  failed within hours in containment). A fleet crawler near radiation is a short-lived disposable
  probe, not a hardened machine.
- **Sensors.** Thermal camera, gas (CO, CO2, methane), microphone and speaker to talk to trapped
  people, LiDAR for mapping voids.

### 2.2 Snake class: void search

Below class S, a different machine: a chain of 8-16 segments, each with its own joint motors,
moving by serpentine or rolling gaits. It goes where a crawler cannot: into gaps in rubble to
find people. Precedents: Carnegie Mellon's snake robots and Tohoku University's Active Scope
Camera (a long, thin, self-propelled sensor hose used after earthquakes). It shares the robocar
firmware idea (ESP32-class joint controllers on a bus), not the chassis.

### 2.3 Beyond wheels: spider, octopus and superbee classes

Sandra, 2026-12-21. Like the snake, these are body plans rather than sizes; each shares the
robocar's controller split (ESP32-class joint or motor controllers on a bus, a host for vision
and planning) and nothing else. General knowledge, not yet researched.

| Class | Body plan | What it is for | Precedents | Hard part |
|---|---|---|---|---|
| Spider | Six or eight legs (hexapod or octopod), 3 joints per leg, servo bus | Terrain wheels and tracks cannot cross: steep rubble, steps, stepping over gaps; a walking alternative to the crawler | Hobby hexapod kits (cheap, servo-based); research walkers; quadrupeds (Boston Dynamics Spot, Unitree) as the commercial legged class | Gait and balance control, 18-24 actuators, payload per watt far below wheels |
| Octopus | Several soft or continuum arms on a small body; suction or soft grippers | Grasping odd shapes, reaching into gaps, gentle handling; arms for the crawler or the snake head | Festo OctopusGripper (soft pneumatic arm with suction cups); Harvard Octobot (2016, the first fully soft autonomous robot); continuum (tendon-driven) arms | Soft actuators (pneumatic or tendon), control of a continuum shape, sensing where the arm is |
| Superbee | Small flying robots, alone or as a swarm | Inspection from the air, mapping a site or a collapse zone, scouting for the crawler; pollination is the headline but not a near-term job | Harvard RoboBee (insect-scale, tethered power); commercial micro drones; drone swarm research | Flight time, payload, wind; at insect scale, power is unsolved. Drones are regulated: EU drone rules (Regulation 2019/947), registration with Austro Control above the smallest class |

Practical order if any of these is built: spider first (hobby hexapod kits make it a weekend
start and reuse the servo-bus firmware), superbee as an off-the-shelf micro drone integrated as
a scout, octopus as an arm for the crawler once soft actuators are understood.

### 2.4 Superbee quadcopter subclass: the buildable flyer

Sandra, 2026-12-21. Superbee splits in two: the insect-scale end (RoboBee) stays research; a
quadcopter or hexacopter of about 250 g to 2 kg is buildable now from hobby parts. General
knowledge, not yet researched.

| Part | Choice | Note |
|---|---|---|
| Frame | Carbon or aluminium quad (4 arms) or hexa (6 arms, survives one motor failure) with motor mounts | Size follows the camera and LiDAR payload |
| Motors and ESCs | Brushless motors with electronic speed controllers | Standard hobby parts |
| Flight controller | Dedicated autopilot board running ArduPilot or PX4 | Do not write a flight stack: the autopilot already does stabilisation, GPS, failsafes, precision landing and missions. An ESP32 can fly a toy (Espressif's ESP-Drone), not a camera drone |
| Companion computer | Raspberry Pi talking MAVLink to the autopilot | Vision, gimbal control, the data link, robotcraft telemetry. Same role as the robocar host |
| Peripherals | ESP32 | Lights, extra sensors, dock handshake; no Arduino needed |
| Camera | Fixed or gimballed | Gimbal for inspection and mapping |
| Collision sensing | LiDAR rangefinder or ultrasonic sensors, ideally around the frame | Ultrasound is short-range and noisy outdoors; LiDAR for landing and obstacle stops |
| Battery | LiPo or Li-ion pack | Charging at about 1-2C takes 30-60 minutes; flight time of 15-30 minutes is the real limit |
| Dock | Auto park-and-recharge base: landing marker or beacon for precision landing, charging contacts or battery swap, weather lid | ArduPilot supports precision landing; commercial docks exist (DJI Dock). Battery swap beats charging for turnaround. A makercraft and boardcraft project; can sit on the robocar XL roof as a mobile base |
| Link | Long-range Wi-Fi and/or cellular (LTE) | Radio control link as the safety backup |

**Rules are the hard part, not the hardware.** EU drone rules (Regulation (EU) 2019/947) apply
in Austria, with Austro Control registering operators:

- A camera drone generally means operator registration and an online competency test.
- The open category: within visual line of sight, at most 120 m above ground, weight and
  distance-from-people limits; a self-built drone can fly there.
- **Dock-and-fly over cellular is the specific category.** Beyond visual line of sight or
  autonomous flights from a dock with no pilot watching need an operational authorisation
  based on a risk assessment (SORA). That is the drone's equivalent of builderbot's CE file.
- Privacy: a camera over neighbours' land is a data-protection (GDPR) and privacy matter,
  separate from aviation law.

Jobs in the fleet: site camera and progress mapping for builderbot, scout for the crawler at a
collapse site, roof and facade inspection.

### 2.5 Lane: clean-room Rust flight stack

Decided by Sandra, 2026-12-21: the quadcopter gets its own flight stack in Rust, written in a
clean room, not a translation of ArduPilot or PX4. ArduPilot (GPLv3) and PX4 stay the stack for
the first flights (P9) and the reference to test against; their source is never input.

**Why.** Agent-written code makes a new stack cheap; the old stacks carry decades of support for
hundreds of boards and vehicle types. A narrow stack for one airframe can be small, readable and
owned by the fleet (MIT OR Apache-2.0).

**Scope of version 1.**

- One board, one frame: a quad with one IMU, barometer, GPS, compass and a rangefinder. Board
  choice is open (an STM32H7-class flight controller or an ESP32-S3; decided in the lane spec).
- Rate and attitude control, a state estimator (EKF built from the published literature),
  position hold, waypoint missions, return to home, geofence, failsafes for link loss and low
  battery, precision landing on the dock.
- MAVLink as the interface, so existing ground stations and the planned MAVLink MCP server work
  unchanged. MAVLink is an open protocol with permissively licensed code generators and Rust
  bindings (licences checked in the lane spec).
- No support for planes, helicopters, rovers or other boards.

**Clean-room rules** (the fleet pattern from boardcraft's `easyeda-format` crate, after storytold
craft-contrib `standards/clean-room.md`):

- The implementing sessions MUST NOT read ArduPilot, PX4, Betaflight, INAV or any other flight
  stack's source, issue threads or commit diffs, and MUST NOT translate code from them.
- Allowed inputs: the lane spec, the MAVLink specification, sensor datasheets, and published
  control and estimation literature (textbooks, papers). User documentation of other stacks only
  for observable behaviour (what a failsafe does), never for code structure. Each source used is
  listed with its edition in the crate README.
- The spec writer and the implementer are different sessions; the spec writer may have read
  other stacks' documentation, the implementer works from the spec only.

**Testing against ArduPilot without reading it.** ArduPilot's simulator (SITL) runs as a
separate program and serves as a black-box reference: both stacks fly the same simulated
missions and disturbances, and a separate tester session compares logged behaviour (attitude
error, position track, failsafe timing) and reports numbers, never ArduPilot code. The
implementer sees only the tester's report. Running a GPL program and comparing outputs does not
make our stack a derivative work, but the role split keeps that line obvious.

**Sim first: the maze dojo in MuJoCo** (Sandra, 2026-12-21). The flight-test hours happen in
the fleet's physics simulators, the way humanoid makers train walking in simulation before the
real robot moves. ArduPilot SITL above stays the reference for basic flight behaviour only;
everything else is flown in MuJoCo through `mujoco-mcp` (model depot, population runner for
parallel runs, RL playground). `isaac-mcp` is the GPU option when training needs scale.

- **The flybot model.** A small quad with ring prop guards, written by us in MJCF (a Crazyflie-
  class size to start; MuJoCo Menagerie's quad models are a reference for scale, not to verify
  in the lane spec). The guard ring and frame are collision shapes.
- **Air, added by hand.** MuJoCo has no aerodynamics: each rotor is a force actuator (thrust and
  yaw torque from rotor speed) plus a motor lag model. Added as explicit forces: ground effect,
  wall and ceiling effect, rotor drag, battery voltage sag, IMU noise and vibration, LiDAR and
  camera noise, wind gusts. These are what make a maze hard, so they are the main modelling
  work.
- **Mazes.** Generated MJCF worlds: corridor widths down to about twice the guard diameter, dead
  ends, doorways, steps in ceiling height, varied lighting and textures for the camera.
  Thousands of them, flown in parallel.
- **Light bumps allowed.** Each contact's impulse is scored. Below a set threshold it is a
  bump (counted, allowed); above it, or any rotor-to-wall contact the guard does not take, the
  run is a crash. Scores per run: success, time, path length, bumps, crashes, energy used.
- **Domain randomisation.** Mass, inertia, motor strength, sensor noise, latency and wind vary
  per run, so what works in simulation survives the real airframe.
- **Two navigation paths, same mazes.** A classic one (map from LiDAR, plan a path, follow it)
  and a learned policy trained with RL (PPO or SAC in the `mujoco-mcp` playground) that outputs
  setpoints. Stabilisation stays classic in the Rust stack either way; only navigation is
  learned.
- **Software in the loop.** The Rust stack, compiled for the PC, reads simulated sensors and
  writes motor commands through a sim interface, so the same code flies the maze and later the
  real quad. Clean-room safe: MuJoCo is Apache-2.0 and the drone model is ours.
- **Back to reality.** The first real maze flights run in a netted room with guards on; their
  logs tune the simulated air model (sim-to-real loop).

**Real hardware last:** bench with props off, then a test stand with the frame tied down, then a
tethered hover, then free flight within visual line of sight in the open category. Until the
stack has flown these steps, the dock flights of section 2.4 run on ArduPilot or PX4.

Not researched yet: existing Rust flight-control projects (to learn from or reuse under their
licence), MAVLink licence details, board choice, EKF reference literature.

## 3. Architecture

| Layer | Part | Role |
|---|---|---|
| Low level | ESP32-S3 (one per drive group on L and XL) | Motor PWM, wheel encoders, IMU, servo bus, bumpers and ultrasonic, battery monitor, watchdog that stops the motors when the host goes quiet |
| Link | UART or CAN between ESP32 and host | Simple framed protocol; micro-ROS optional |
| High level | Raspberry Pi 5 with the robocar HAT | Vision, mapping, planning, MCP server, link to robotcraft |
| HAT | Robocar HAT (to design) | Power from the battery class, ESP32 socket or footprint, motor-driver connectors, E-stop input, fuses |
| Vision | Stereo camera and/or gimballed PTZ camera | Depth for grasping and obstacle avoidance |
| Safety | Hardware E-stop cutting motor power on every class; on L and XL also a bumper chain and speed limits | Not machine learning |

One firmware for all classes: the class only changes a configuration (wheel diameter, gear
ratio, voltage limits, which peripherals exist).

## 4. Phases

| Phase | Deliverable | Status |
|---|---|---|
| P0 | This PRD and build pack skeleton (`assets/robocar/`) | Done 2026-12-21 |
| P1 | Class S on an existing mecanum kit chassis: ESP32 firmware, host link, robotcraft telemetry | Planned |
| P2 | Robocar HAT (boardcraft), parametric frame model (SolidCraft or freecad-mcp) | Planned |
| P3 | Class M frame, front claw, stereo camera grasping | Planned |
| P4 | Class L with gimballed claw; bench rig for builderbot (`docs/builderbot/PRD.md` phase P2) | Planned |
| P5 | Class XL with track module | Planned |
| P6 | Crawler variant: flippers, tether, disaster sensor set on L or XL tracks | Planned |
| P7 | Snake class: segment prototype, then a short chain | Planned |
| P8 | Spider class on a hobby hexapod kit, then superbee scout and octopus arm (section 2.3) | Planned |
| P9 | Superbee quadcopter: ArduPilot or PX4 build within visual line of sight, then precision landing on a dock; dock-and-fly only with a specific-category authorisation (section 2.4) | Planned |
| P10 | Clean-room Rust flight stack: lane spec, MuJoCo maze dojo and ArduPilot SITL comparison, bench, tethered, then free flight and a netted-room maze (section 2.5) | Planned |

## 5. Decisions open for Sandra

1. Which class to build first (proposal: S on a kit chassis to get firmware and link working).
2. ESP32-host link: own framed protocol (simplest) or micro-ROS (ROS 2 ecosystem).
3. Frame material per class: aluminium extrusion for M and up, laser-cut aluminium plate for S.

## 6. Needs in other repos

- **boardcraft:** the robocar HAT PCB, the same way it owns the Saschirob PDU.
- **solidcraft / freecad-mcp:** parametric frame model per class.
- **makercraft:** nothing new; the build pack uses the existing format.
- **mcp-central-docs:** the Yahboom standard covers the Raspbot v2 only and is in review; the
  robocar needs its own section or a successor standard once P1 runs.
