# Fleet Peers, Confirm Gates & Labeled Fixtures

Live hardware transports and safety policies stay isolated in peer MCP servers, while RobotCraft enforces strict confirm gates and honest fixture labeling.

## Fleet Peer Bridges (`robotcraft-hal`)

| Peer Server | Default Endpoint | Scope |
|---|---|---|
| **`yahboom-mcp`** | `http://127.0.0.1:10892` | Health, live telemetry, tool calls, confirm-gated `control/move`, un-gated `stop_all` |
| **`vla-mcp`** | `http://127.0.0.1:11024` | Status, fleet, episodes, allowed `vla_wall` / `vla_xvla` / `vla_weights` / `vla_world_model` calls |
| **`isaac-mcp`** | `http://127.0.0.1:11049` | Health, scene listing, confirm-gated `jobs/start` |
| **`loona-mcp`** | `http://127.0.0.1:11069` | Health, status, LAN probe & binary frame calls |
| **`open-drone-mcp`** | `http://127.0.0.1:11222` | Health probe only; flight stays in open-drone-mcp |

Disable any peer with `ROBOTCRAFT_<PEER>_URL=off` or point it at a custom base URL.

## Peer Registry (all 15 servers)

`crates/robotcraft-hal/peers.toml` lists every robotics server: the five above plus robotics-mcp, ros-mcp, gazebo-mcp, mujoco-mcp, unitree-mcp, bumi-mcp, norirobotics-mcp, limx-robotics-mcp, teleoperator-mcp and lidar-mcp. Each entry has a kind (robot, simulator, policy, tool, sensor), health and status paths, whitelisted GET reads, an optional e-stop path, and JSON-pointer rules that turn the server's answer into one state:

| State | Meaning |
|---|---|
| `disabled` | `ROBOTCRAFT_<ID>_URL=off` |
| `offline` | no answer |
| `up` | answers; nothing says a robot, engine or link is attached |
| `degraded` | answers, but its backend is missing (engine not installed, ROS absent) |
| `simulated` | answers with mock, dry-run or simulated data |
| `live` | the entry's live rule passed against what the server returned |

A user `peers.toml` (config dir, or `ROBOTCRAFT_PEERS_FILE`) replaces, adds or hides entries. Servers without a typed adapter get health, reads and e-stop only; anything else is `not_implemented`. universal-actuator-mcp is not in the registry (it is a media gateway, not robotics).

## Safety Confirm Gates & Honest Telemetry

- **Confirm Required**: `forward`, `backward`, `turn_left`, `turn_right`, `strafe_left`, `strafe_right`, VLA weight `download` (`X-VLA-Confirm: 1`), and Isaac `jobs/start` all return `confirm_required` until `confirm: true` is passed.
- **Un-Gated Emergency Stop**: Zero twists, `stop`, `stop_all`, and `estop` always execute immediately without confirmation. `estop` reports `success: true` only when a peer acknowledged the stop. It goes to every registry peer with an `estop_path`. A peer entry can also set `estop_body` (the JSON to post) and `estop_effect` (what the stop does, shown in the result). Anything that flies must ask for a hover there, never a motor cut.
- **Teleoperator Claims**: confirmed Boomy motion is refused with `refused: claimed` while teleoperator-mcp reports a claim on the robot.
- **Audit Log**: every gated or stop command, including the ones a gate held, is written to `robotcraft.db` in the data dir (`robotcraft-cli audit`, MCP `audit_log`).
- **Honest Fixtures**: Offline robots report `source: studio-fixture` and `live: false` - fixtures are never disguised as live hardware.
