# Variations: stronger / faster / better-sensing saschirob

**Status:** thinking doc (2026-10-22). Match tier is the build; everything here
is a priced upgrade path with a *trigger condition* - no speculation ordering.
Grounding: `norirobotics-mcp/docs/ACTUATOR_ALTERNATIVES.md`,
`DIY_A3_EQUIVALENT.md`, `robotics-mcp/docs/hardware/`.

## Actuator ladder (per joint, weakest-first)

| Rung | Part | Torque | Cost | Trigger |
|---|---|---|---|---|
| Stock | STS3215 | 2.9 N-m | $16–24 | Wrist/gripper forever; shoulder never |
| Mid | STS3250 | 4.9 N-m | $48–55 | Elbow if 3215 stalls on the forearm |
| Match | STS3095 | 9.3 N-m | ~$70–120 (confirm!) | Shoulders + elbows, A3 parity |
| Exceed torque | Damiao DM-J4340 | 27 N-m | ~$116–214 | Shoulder trips at 1.5 kg, or 2 kg payload wanted |
| Exceed sense | RobStride 01/02 | 17 N-m + native FOC current | ~$260-class | Force feedback matters more than raw torque |
| Absurd | RobStride 04 / CubeMars AK80-64 | 48–120 N-m | $260+ | Never on v1; listed so nobody "discovers" it later |

**Speed note:** home manipulation is quasi-static (ACTUATOR_ALTERNATIVES §2) -
spend the budget on torque, not RPM. The one place speed matters is the
*base* (crossing the flat), not the arms: faster 12 V gear motors or 24 V
are a cheaper thrill than QDD shoulders. "Sport" variant = hot base, stock arms.

**What changes per rung:** bus voltage (12 V → 24–48 V at QDD), protocol
(TTL serial → CAN/EtherCAT), mounts (Feetech horn → round-body brackets),
firmware (our serial path → CAN driver). The `servo.*` bus API does NOT
change - that was the whole point of Tier 2a.

## Sensor ladder

| Slot | Match (build) | Exceed | Why upgrade |
|---|---|---|---|
| Gripper cam | OV9281 global shutter (histology mod) | + RealSense D405 close-range depth | Depth turns grasping from open-loop to closed-loop |
| Head cam | 720p commodity | IMX335 5 MP | Tag reading at distance (dock homing) |
| LiDAR | RPLidar A1 (12 m, 8–12 Hz) | S2/S3 (higher rate) | Faster yaw maneuvers in clutter; skip 3D LiDAR (cost) |
| IMU | **none on v0 - gap** | BNO085 (onboard fusion) vs ICM-42688 (raw + SW fusion) | Wheel odometry drifts; IMU closes the loop. Select at bench, not here |
| Mics | Dual-mic USB (duplex TBD) | Respeaker-class array | Far-field voice in a noisy kitchen |

The IMU gap is the only sensor slot with *no* v0 answer - everything else has
a named Match part. Bench decides BNO085-vs-ICM; both are cheap, the question
is fusion quality, and that needs the moving base to exist first.

## Compute ladder

Pi 5 (I/O + control loop, policy off-board) → Jetson Orin Nano (~$250, onboard
inference headroom) → nothing bigger; if the policy doesn't fit an Orin Nano,
the policy is wrong for a home robot, not the computer too small.

## Gripper ladder (already decided in GRIPPERS_HANDS.md)

Claw → parallel jaw → underactuated 3-finger. No change; listed for completeness.
Dexterous hands (LEAP/Allegro class) are a different robot's budget.

## How variations propagate

`generate_models.py --variant exceed` re-stamps MJCF/URDF/GLB with Exceed
masses + actuator limits. One flag, all environs. The dims don't change -
only the muscle and the senses.
