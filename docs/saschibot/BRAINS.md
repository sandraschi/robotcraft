# Brains: ROS, VLA, and the false choice

**Question:** is ROS outdated, VLA where it's at? **Answer:** they are
different layers; the stack needs both, and the fleet already leans this way
(`ros-mcp`, `vla-mcp`, `teleoperator-mcp` all exist for a reason).

## What each layer is

- **ROS 2** (Humble/Jazzy) = plumbing. Hardware drivers (`ros2_control`
  hardware interface per joint family), URDF as lingua franca, transforms,
  rosbag for the dataset pipeline, Nav2 if the base ever needs it. Boring,
  standardized, and every sensor vendor speaks it. Not outdated - *settled*.
- **LeRobot** (HuggingFace) = the on-ramp. ACT / Diffusion Policy / SmolVLA
  trainable on SO-101-class arms with a consumer GPU, deployable fully local.
  Nori's own move (LeRobot-compatible datasets) concedes the point: the
  community's training pipelines beat any in-house stack at this price.
- **VLA** (OpenVLA, π0-class) = the aspiration. Vision-language-action policies
  that generalize across tasks. Hungry (data + compute), fast-moving, and the
  reason the robot records everything from day one.

## The stack, bottom to top

```
saschirob-mcp bus (servo.*, dock.*)   <- you are here (Tier 2a)
  ros2_control hardware interface      <- Tier 2b bench work
    ROS 2 topics / rosbag recording   <- dataset pipeline
      LeRobot (ACT/Diffusion/SmolVLA) <- first learned behaviors, local
        VLA policies                  <- when data + compute justify it
```

ROS moves joints; LeRobot/VLA decides motions. Skipping ROS means
re-implementing drivers, transforms, and recording badly. Skipping learning
means a teleop puppet forever. The failure mode to avoid is the reverse:
cloud-mediated control (Nori's WebRTC+Supabase) - our line is **local first**
at every layer, which ROS 2 + LeRobot both honor and VLA serving must be
held to.

## Consequences for this repo

1. URDF stays canonical and ros2_control-compatible (no exotic tags).
2. Every `servo.read` sample is shaped so it can land in a dataset later
   (timestamped, SI units, finite-checked - the smoke gate already enforces
   the last one).
3. Teleop comes before autonomy: `teleoperator-mcp` patterns first, learned
   policy second. The dock homing plan (IR → tag → contacts) is the first
   behavior specified at that boundary.
