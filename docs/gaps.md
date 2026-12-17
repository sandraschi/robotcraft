# RobotCraft - Known Gaps

Dated, specific; remove an item only when it is fixed and tested.

## 2026-12-17

- **LiDAR hardware coverage:** the direct `robotcraft-lidar` driver is verified on one real model only: **YDLIDAR Tmini Plus** (model 151, 230400 baud, 3-byte intensity nodes; capture in `crates/robotcraft-lidar/tests/fixtures/tminiplus_capture.json`). X2 (115200 baud), X4 and G4 (500000) and plain 2-byte-node models are implemented by protocol rules (baud candidates, checksum-based node-width auto-detect) but have **not been tested on real hardware**. A model that answers `puck-status` with an unknown model code may still scan; report the code and a raw capture.
- **Live Dojo is sensor-frame polar only:** the Live YDLIDAR source draws returns around the sensor (range rings at 2/4/6 m, 0 deg up). It does not localise the puck in the apartment twin, does not map a room, and does not feed the A* patrol planner. Only the Simulated floorplan uses the twin coordinates.
- **Clip recording is API-only:** `Lidar::record_clip` writes JSONL frames to a path; there is no UI button or MCP tool for it yet.
- **No zones editor in the studio yet:** zone watch is exposed through MCP `lidar_watch` and CLI `puck-watch` with explicit angle/distance arguments; the Dojo does not draw or store named zones.
- **One sensor at a time:** auto-discovery takes the first answering YDLIDAR; there is no multi-puck selection in the studio (CLI/MCP accept an explicit `--port`).
- **Windows driver step is manual:** the Silicon Labs CP210x driver is not bundled or auto-installed by RobotCraft; without it Device Manager shows "CP2102 USB to UART Bridge Controller" with a warning icon and no COM port appears. Steps are in `docs/HARDWARE_ONBOARDING.md` and HELP.md.
- **Licence/runtime:** RobotCraft still does not drive robot actuators directly; actuation stays with the fleet peer servers (yahboom-mcp, loona-mcp, vla-mcp, isaac-mcp, open-drone-mcp). The USB LiDAR puck is the single direct sensor exception.
