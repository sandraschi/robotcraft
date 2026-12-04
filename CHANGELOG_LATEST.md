# 0.3.0

- Wire KEYi Tech Loona (`KY004`, `loona-mcp :11069`) across HAL, core (`loona_call` with confirm gate), 3D viewport, and Three.js viewer.
- Add 2D Vienna Altbau Floorplan Digital Twin, 360-degree LIDAR raycaster, A* patrol planner, and doorway clearance analyzer (`dojo2d.rs` / `dojo_ui.rs`).
- Upgrade studio chrome to the 8-menu Craft bar, Help center + 3 bundled skills (`robotcraft_skill_read`), `Ctrl+J` AI chat dock, and `Ctrl+Wheel` / `Ctrl+0` zoom.
- Load the Nori expanded URDF and pose its links in the studio. Joint sliders drive those frames. Meshes are not loaded.
- Add `yahboom-mcp`, `vla-mcp`, `isaac-mcp`, and `loona-mcp` peers. Motion, active Loona TX, weight download, and Isaac job start require confirm.
- Bump MCP stdio protocol version to `2026-07-28`, update `rusqlite`/`url` dependencies, and fix PowerShell 5.1 launcher module resolution.
