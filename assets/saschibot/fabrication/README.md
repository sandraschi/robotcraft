# P6 Fabrication CAD Package (Vienna Makerspaces: Happylab 1020 & TMW techLAB 1140)

All files in this folder are **deterministically generated and verified** by `generate_fabrication_pack.py`.

## 1. 2D Laser & CNC Router Sheets (`dxf_svg/`)

| Sheet | Dimensions (mm) | Holes | Target Vienna Facility & Machine | Files |
|---|---|---|---|---|
| **01_base_deck_680x540mm** | `680 x 540` | `42` | SASCHIBOT P6-01: Anti-Tip Mobile Base Deck Plate | [`dxf_svg/01_base_deck_680x540mm.dxf`](dxf_svg/01_base_deck_680x540mm.dxf) / [`dxf_svg/01_base_deck_680x540mm.svg`](dxf_svg/01_base_deck_680x540mm.svg) |
| **02_column_pedestal_flange_280x280mm** | `280 x 280` | `13` | SASCHIBOT P6-02: 3-Stage Column Pedestal Adapter Flange | [`dxf_svg/02_column_pedestal_flange_280x280mm.dxf`](dxf_svg/02_column_pedestal_flange_280x280mm.dxf) / [`dxf_svg/02_column_pedestal_flange_280x280mm.svg`](dxf_svg/02_column_pedestal_flange_280x280mm.svg) |
| **03_head_visor_bezel_180x110mm** | `180 x 110` | `5` | SASCHIBOT P6-03: Landscape Head Smoked Acrylic Visor Bezel | [`dxf_svg/03_head_visor_bezel_180x110mm.dxf`](dxf_svg/03_head_visor_bezel_180x110mm.dxf) / [`dxf_svg/03_head_visor_bezel_180x110mm.svg`](dxf_svg/03_head_visor_bezel_180x110mm.svg) |
| **04_dock_pad_and_tag_plate_600x600mm** | `600 x 600` | `12` | SASCHIBOT P6-04: Autonomous Charging Dock Pad & AprilTag Plate | [`dxf_svg/04_dock_pad_and_tag_plate_600x600mm.dxf`](dxf_svg/04_dock_pad_and_tag_plate_600x600mm.dxf) / [`dxf_svg/04_dock_pad_and_tag_plate_600x600mm.svg`](dxf_svg/04_dock_pad_and_tag_plate_600x600mm.svg) |

## 2. 3D Printable Watertight Binary `.stl` Parts (`stl/`)

| Part | BBox (mm) | Triangles | Watertight | Est. Mass (g) | TMW techLAB Cost (EUR 0.10-0.30/g) |
|---|---|---|---|---|---|
| [`stl/01_sts3215_bench_test_mount.stl`](stl/01_sts3215_bench_test_mount.stl) | `76.0 x 36.0 x 46.0` | `56` | `True` (`0` non-manifold) | **`39.1 g`** | `EUR 3.91 - 11.73` |
| [`stl/02_robonine_parallel_gripper_base.stl`](stl/02_robonine_parallel_gripper_base.stl) | `56.0 x 108.0 x 38.0` | `56` | `True` (`0` non-manifold) | **`124.5 g`** | `EUR 12.45 - 37.35` |
| [`stl/03_robonine_parallel_finger_pair.stl`](stl/03_robonine_parallel_finger_pair.stl) | `22.0 x 96.0 x 100.0` | `48` | `True` (`0` non-manifold) | **`55.3 g`** | `EUR 5.53 - 16.59` |
| [`stl/04_landscape_head_shell_130x210x150mm.stl`](stl/04_landscape_head_shell_130x210x150mm.stl) | `130.0 x 226.0 x 154.0` | `68` | `True` (`0` non-manifold) | **`411.5 g`** | `EUR 41.15 - 123.45` |
| [`stl/05_wheel_arch_fender_200mm.stl`](stl/05_wheel_arch_fender_200mm.stl) | `236.0 x 64.0 x 118.0` | `228` | `True` (`0` non-manifold) | **`163.1 g`** | `EUR 16.31 - 48.93` |
| [`stl/06_column_pinch_guard_collar.stl`](stl/06_column_pinch_guard_collar.stl) | `172.0 x 172.0 x 24.0` | `32` | `True` (`0` non-manifold) | **`223.4 g`** | `EUR 22.34 - 67.02` |
| [`stl/07_front_anti_tip_horn_pair.stl`](stl/07_front_anti_tip_horn_pair.stl) | `85.0 x 84.0 x 25.0` | `72` | `True` (`0` non-manifold) | **`58.8 g`** | `EUR 5.88 - 17.64` |
| [`stl/08_wrist_micro_cam_ring_mount.stl`](stl/08_wrist_micro_cam_ring_mount.stl) | `56.0 x 40.0 x 28.0` | `76` | `True` (`0` non-manifold) | **`20.0 g`** | `EUR 2.00 - 6.00` |
| [`stl/09_base_modular_caddy_receiver_bracket_pair.stl`](stl/09_base_modular_caddy_receiver_bracket_pair.stl) | `44.0 x 88.0 x 30.0` | `96` | `True` (`0` non-manifold) | **`33.0 g`** | `EUR 3.30 - 9.90` |
| [`stl/10_easy_grip_tool_and_spray_adapter.stl`](stl/10_easy_grip_tool_and_spray_adapter.stl) | `55.0 x 52.0 x 45.0` | `68` | `True` (`0` non-manifold) | **`42.2 g`** | `EUR 4.22 - 12.66` |

**Total Print Queue Mass (1 set of above 6 parts):** **`1170.9 g`** (`EUR 117.09 - 351.27` at TMW techLAB).
