# Working headless, CLI, MCP and shortcuts

## CLI (`robotcraft-cli`) and MCP server (27 tools)

```powershell
# Status, fleet peers, telemetry and direct USB LiDAR puck
robotcraft-cli status
robotcraft-cli peers
robotcraft-cli telemetry yahboom_rover
robotcraft-cli puck-status
robotcraft-cli puck-scan --timeout-s 3
robotcraft-cli fk 0.0 0.35 1.20 -0.45

# Confirm-gated tele-op, e-stop and IDEAI commitments
robotcraft-cli teleop --robot yahboom_rover --x 0.2 --confirm
robotcraft-cli estop --reason "operator halt"
robotcraft-cli intent list
robotcraft-cli intent commit --robot saschibot --purpose "Patrol Altbau hallway"

# Start MCP 2026-07-28 stdio server (27 tools)
robotcraft-cli --mcp
```

## Troubleshooting

- **YDLIDAR not detected on Windows**: check Device Manager -> Ports for **Silicon Labs CP210x USB to UART Bridge (COMx)**. If it shows a warning triangle, install the CP210x driver from Windows Update or Microsoft Update Catalog (`pnputil /add-driver silabser.inf /install`).
- **`urdf` returns `not_configured: true`**: pass `--path`, set `ROBOTCRAFT_NORI_URDF`, or pick a file via **File -> Open URDF...**.
- **Control port `14116`**: status identifier only; RobotCraft does not bind a listening TCP socket on `14116`.

## Keyboard shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + K` or `Ctrl + Shift + P` | Open Command Palette |
| `F1` or `Ctrl + /` | Open Keyboard Shortcuts |
| `Ctrl + J` | Toggle local-first AI Chat Dock |
