# CLI Reference & 24-Tool MCP `2026-07-28` Server

RobotCraft exposes its entire L1 `Command::dispatch` bus over both `robotcraft-cli` and the stdio MCP server (`robotcraft-mcp --mcp`).

## CLI Quick Reference

```powershell
# Fleet & telemetry
robotcraft-cli status
robotcraft-cli robots
robotcraft-cli peers                  # every registry peer with its state
robotcraft-cli peer mujoco            # spec, live probe, state history
robotcraft-cli peer-get ros topics    # whitelisted GET only
robotcraft-cli audit --limit 20       # gated and stop commands, held ones too
robotcraft-cli saschibot-spec lift    # design data, not telemetry
robotcraft-cli sim-step --seconds 2 --confirm   # Saschibot in mujoco-mcp, returns the pose
robotcraft-cli hil-boomy              # interactive: needs live Boomy and typing BOOMY
robotcraft-cli telemetry yahboom_rover

# Confirm-gated teleop & immediate e-stop
robotcraft-cli teleop --robot yahboom_rover --x 0.2 --confirm
robotcraft-cli estop --reason "operator halt"

# 2D LIDAR Patrol Dojo & doorway clearance
robotcraft-cli lidar-scan --x 2.5 --y 3.7 --rays 72
robotcraft-cli plan-patrol --robot saschibot --start-x 1.5 --start-y 3.7 --goal-x 8.0 --goal-y 3.2
robotcraft-cli doorways --robot saschibot

# IDEAI (Intent-Driven Embodied AI) explicit commitments
robotcraft-cli intent list [--status committed] [--robot saschibot]
robotcraft-cli intent show <intent_id>
robotcraft-cli intent commit --robot saschibot --purpose "Patrol Altbau hallway to balcony"
robotcraft-cli intent evaluate <intent_id>
robotcraft-cli intent revise <intent_id> --rationale "Hallway blocked; rerouting"
robotcraft-cli intent step <intent_id> [--confirm]
robotcraft-cli intent suspend <intent_id> --reason "operator pause"
robotcraft-cli intent abandon <intent_id> --reason "no longer needed"
robotcraft-cli intent history <intent_id> --limit 25
```

## MCP Tool Surface (24 Tools)

`robot_status`, `peer_detail`, `peer_get`, `audit_log`, `saschibot_spec`, `sim_step`, `robot_list`, `robot_telemetry`, `robot_teleop`, `robot_estop`, `robot_peers`, `yahboom_call`, `loona_call`, `vla_snapshot`, `vla_call`, `urdf_pose`, `isaac_snapshot`, `isaac_start`, `floorplan_twin`, `simulate_lidar_scan`, `plan_patrol_path`, `check_doorway_clearance`, `robot_intent`, and `robotcraft_skill_read`.

### `robot_intent` Portmanteau Actions

`robot_intent` accepts `action` in `["list", "show", "commit", "evaluate", "revise", "step", "suspend", "abandon", "history"]`. See [05_ideai_intent_commitments.md](05_ideai_intent_commitments.md) for the full schema, state machine, Layer 4 value invariants, and bibliography.
