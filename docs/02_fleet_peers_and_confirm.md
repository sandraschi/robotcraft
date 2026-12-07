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

## Safety Confirm Gates & Honest Telemetry

- **Confirm Required**: `forward`, `backward`, `turn_left`, `turn_right`, `strafe_left`, `strafe_right`, VLA weight `download` (`X-VLA-Confirm: 1`), and Isaac `jobs/start` all return `confirm_required` until `confirm: true` is passed.
- **Un-Gated Emergency Stop**: Zero twists, `stop`, `stop_all`, and `estop` always execute immediately without confirmation. `estop` reports `success: true` only when a peer acknowledged the stop; today only yahboom-mcp receives it.
- **Honest Fixtures**: Offline robots report `source: studio-fixture` and `live: false` - fixtures are never disguised as live hardware.
