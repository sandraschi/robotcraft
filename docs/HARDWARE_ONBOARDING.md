# Hardware Onboarding: Turn RobotCraft from a Visualizer into a Workbench

**Status:** active guide, last reviewed 2026-12-17.

RobotCraft installs and runs with **no hardware at all**. That is deliberate: the
3D viewport, URDF posing, planar kinematics, IDEAI commitments, the fleet peer
registry, fixtures, and the 2D LIDAR Patrol Dojo in **Simulated floorplan** mode
all work out of the box on any Windows PC. Think of that state as a **pretty
visualizer** with honest fixtures: useful for learning the studio, trying the
patrol planner, and rehearsing telemetry logic.

**It comes into its own once at least one real device is attached**: live
telemetry from a peer robot, a URDF of a robot you actually own, or a real
sensor feeding the studio. The cheapest first hardware step is a USB LiDAR puck,
which RobotCraft now reads **directly** (no Python, no second MCP server, no
Claude Desktop needed).

## The LiDAR puck (YDLIDAR)

### What it is

A small motorised 2D laser rangefinder on a USB cable that sweeps 360 degrees
at a few rotations per second and reports distances and signal strength per
angle. RobotCraft shows those returns live in the 2D Dojo, and exposes them to
scripts through the CLI and MCP tools.

### What to buy

| Item | Detail |
|---|---|
| Model (verified) | **YDLIDAR Tmini Plus** - model code 151, 230400 baud, 3-byte intensity nodes. This is the unit RobotCraft's direct driver (`robotcraft-lidar`) was tested against. |
| Also expected to work | Other YDLIDAR models that follow the same SDK serial protocol (X2, X4, G1, G4, S2, S4, S2B, S4B). The protocol driver auto-detects baud rate and packet node width, but only the Tmini Plus has been tested on real hardware in RobotCraft so far - see `docs/gaps.md`. |
| Where to buy | AliExpress or Amazon: search **"YDLIDAR Tmini Plus"** and prefer the official YDLIDAR store listings. Budget sensor class; listings vary from roughly USD 30 to 80 depending on model and cable, and prices change - check the listing at purchase time. |
| What arrives | The sensor head with spinning motor, a USB-to-UART adapter board (Silicon Labs CP2102 on the tested unit) and a USB cable. Some bundles also include a small USB-TTL board; either way the PC sees a serial COM port, not a USB device you click on. |
| Power | Bus powered over USB. Use a direct port or a powered hub; thin or long cables can stall the motor. |

RobotCraft never auto-installs a driver for you and never downloads firmware.
Nothing is sent to the sensor; it only streams readings.

### Install on Windows

1. Plug the USB cable into the computer and the adapter board. The motor
   should spin briefly or continuously.
2. Open **Device Manager -> Ports (COM and LPT)**. You want to see
   **"Silicon Labs CP210x USB to UART Bridge (COMx)"**.
   - If you see **"CP2102 USB to UART Bridge Controller"** with a yellow warning
     triangle instead, the driver is missing: right-click it, **Update driver**,
     and let Windows search (Windows Update optional drivers carry the Silicon
     Labs CP210x driver). If Windows finds nothing, install the Silicon Labs
     CP210x driver from the Microsoft Update Catalog (search "Silicon Labs
     CP210x"), or run `pnputil /add-driver silabser.inf /install` from an
     elevated terminal after extracting the driver package.
   - Bluetooth ports (COM3, COM4, ...) are a common false lead at this step;
     the LiDAR adapter is a USB port.
3. Verify from a terminal:

   ```powershell
   robotcraft-cli puck-status
   ```

   Expected: `success: true`, the port (for example COM9), `model_name:
   "TminiPlus"`, firmware, hardware, serial, and `health: good`.
4. Open RobotCraft -> **2D LIDAR Patrol Dojo** -> **Scan source** ->
   **Live YDLIDAR puck (USB)**. The panel connects automatically, shows the
   device line, and draws one frame per rotation with points, closest return
   and rpm. **Reconnect** retries; **Simulated floorplan** returns to the twin.

### No puck yet?

- Use **Simulated floorplan (no hardware)**: the patrol planner, doorway
  clearance, and raycasting all run on the built-in Vienna Altbau twin.
- Try the CLI simulator: `robotcraft-cli lidar-scan --x 2.5 --y 3.7 --rays 72`.
- When the puck arrives, nothing else needs installing: RobotCraft already has
  the direct driver.

### CLI and MCP for the puck

- CLI: `puck-status [--port COM9]`, `puck-scan [--timeout-s 3]`,
  `puck-watch --zone doorway --angle-min 150 --angle-max 210 --dist-max-mm 2500
  --timeout-s 30`.
- MCP tools: `lidar_status`, `lidar_scan`, `lidar_watch` (same arguments).
- The `lidar-mcp` peer (`:11228`) is still supported for its web console and
  recorded sessions, but it is **not required** for live LiDAR in RobotCraft.
- `lidar_watch` compares each rotation with the baseline rotation that started
  the watch: a zone is "present" when the nearest valid return inside the
  wedge/radial band exists, "clear" otherwise; a change is a present/clear flip
  or a nearest-distance delta larger than `tolerance_mm` (default 150 mm),
  confirmed on 2 consecutive rotations. Watch holds the USB port for its window.

### Other hardware

A YDLIDAR puck is a sensor, not a robot. For actuation and robot telemetry
RobotCraft still works through peers: `yahboom-mcp` (Raspbot / ROSMASTER),
`loona-mcp`, `vla-mcp`, `isaac-mcp`, `open-drone-mcp`, and the registry servers
in `crates/robotcraft-hal/peers.toml`. Those keep the fleet rule that physical
actuators belong to the server that owns the robot; the LiDAR puck is the one
sensor RobotCraft drives itself so that a fresh install can go live with a
single USB plug.
