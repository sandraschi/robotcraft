# Fleet peers, fixtures and IDEAI commitments

## Live peers vs. studio fixtures

RobotCraft talks to typed HTTP peers (`yahboom-mcp :10892`, `vla-mcp :11024`, `isaac-mcp :11049`, `loona-mcp :11069`, `open-drone-mcp :11222`) plus 10 additional servers in `peers.toml` (`ros-mcp`, `mujoco-mcp`, `gazebo-mcp`, `unitree-mcp`, `lidar-mcp`, etc.). Disable any peer with `ROBOTCRAFT_<ID>_URL=off`.

- **Honest fixture labels**: only `yahboom_rover` returns `"live": true` when `yahboom-mcp` reports live hardware. Offline peers and built-in studio models return `"source": "studio-fixture"` (`FIXTURE-` ID, `is_armed: false`, zero velocity). AI motion workflows return `"mode": "canned"` and never move hardware.
- **Confirm gate**: all motion (`forward`, `backward`, `turn_*`, `strafe_*`), `sim-step`, VLA weight downloads and Isaac job starts return `confirm_required` unless `confirm: true` is passed. `stop` / `stop_all` / e-stop always execute immediately without confirmation.

## IDEAI (Intent-Driven Embodied AI) Commitments

The **IDEAI Commitments** workspace stores explicit, inspectable commitments in `robotcraft.db`:
- Separates a stable **purpose** from a revisable **plan**.
- **Layer 4 value invariants** (`NoFixtureIllusion`, `TeleopUnclaimed`, `RequireOperatorConfirm`, `MaxStepBudget`) always override task execution - attempting a hardware move on a fixture transitions to `blocked_by_value`, and any e-stop or tele-op claim suspends active commitments immediately.
- **Anti-thrashing cap**: `max_revisions` (default `3`) prevents infinite LLM replan loops and escalates to a human operator. See [docs/05_ideai_intent_commitments.md](../05_ideai_intent_commitments.md).
