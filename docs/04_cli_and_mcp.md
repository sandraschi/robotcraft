# CLI Reference & 18-Tool MCP `2026-07-28` Server

RobotCraft exposes its entire L1 `Command::dispatch` bus over both `robotcraft-cli` and the stdio MCP server (`robotcraft-mcp --mcp`).

## CLI Quick Reference

```powershell
# Fleet & telemetry
robotcraft-cli status
robotcraft-cli robots
robotcraft-cli peers
robotcraft-cli telemetry yahboom_rover

# Confirm-gated teleop & immediate e-stop
robotcraft-cli teleop --robot yahboom_rover --x 0.2 --confirm
robotcraft-cli estop --reason "operator halt"

# 2D LIDAR Patrol Dojo & doorway clearance
robotcraft-cli lidar-scan --x 2.5 --y 3.7 --rays 72
robotcraft-cli plan-patrol --robot saschibot --start-x 1.5 --start-y 3.7 --goal-x 8.0 --goal-y 3.2
robotcraft-cli doorways --robot saschibot
```

## MCP Tool Surface (18 Tools)

`robot_status`, `robot_list`, `robot_telemetry`, `robot_teleop`, `robot_estop`, `robot_peers`, `yahboom_call`, `loona_call`, `vla_snapshot`, `vla_call`, `urdf_pose`, `isaac_snapshot`, `isaac_start`, `floorplan_twin`, `simulate_lidar_scan`, `plan_patrol_path`, `check_doorway_clearance`, and `robotcraft_skill_read`.
