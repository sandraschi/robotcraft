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
| S tabletop | about 20 x 15 cm (Raspbot size) | under 1 kg | 2S Li-ion, 7.4 V | 60-80 mm mecanum | front claw (servo) |
| M | about 50 x 40 cm | about 10 kg | 4S, 14.8 V or 12.8 V LiFePO4 | 100-150 mm mecanum | front claw, optional pan-tilt claw |
| L | about 1 x 0.8 m | about 50 kg | 24-25.6 V LiFePO4 | 200 mm mecanum | gimballed claw (2-3 axis) |
| XL monstrous | about 2 x 1.5 m | 200 kg and up | 48 V LiFePO4 | tracks or pneumatic wheels outdoors, mecanum indoors | gimballed claw or arm; candidate base for builderbot block laying |

Mecanum wheels need hard, flat floors. On a building site (gravel, mud) the XL class takes a
swappable track or pneumatic-wheel drive module; the controller does not care which.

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
