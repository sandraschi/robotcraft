#!/usr/bin/env python3
"""P6 Fabrication CAD Generator for Saschibot (Vienna Makerspaces: TMW techLAB & Happylab 1020).

Usage:
    python models/fabrication/generate_fabrication_pack.py [--check]

Generates:
1. 2D Laser / CNC Router Sheets (DXF R12/AC1009 + annotated 1:1 millimeter SVG):
   - dxf_svg/01_base_deck_680x540mm.{dxf,svg}          (Happylab Trotec Speedy 400 / CNC Router)
   - dxf_svg/02_column_pedestal_flange_280x280mm.{dxf,svg} (Happylab Metal Shop / CNC)
   - dxf_svg/03_head_visor_bezel_180x110mm.{dxf,svg}   (TMW techLAB CO2 Laser, 3mm dark PMMA)
   - dxf_svg/04_dock_pad_and_tag_plate_600x600mm.{dxf,svg} (TMW techLAB / Maker Austria)

2. 3D Printable Watertight Binary STL Meshes (verified 0 non-manifold edges, positive volume):
   - stl/01_sts3215_bench_test_mount.stl               (Wave 1 / Visit 1 STS3215 + FE-URT-1 stand)
   - stl/02_robonine_parallel_gripper_base.stl         (TMW techLAB Visit 1 parallel jaw housing)
   - stl/03_robonine_parallel_finger_pair.stl          (TMW techLAB Visit 1 modular finger)
   - stl/04_landscape_head_shell_130x210x150mm.stl     (4mm-wall hollow landscape head shell)
   - stl/05_wheel_arch_fender_200mm.stl                (Outboard 200x55mm drive wheel fender)
   - stl/06_column_pinch_guard_collar.stl              (Safety pinch-point guard for 3-stage lift)
"""
from __future__ import annotations

import json
import math
import os
import struct
import sys
from collections import Counter
from typing import Dict, List, Tuple

HERE = os.path.dirname(os.path.abspath(__file__))
DXF_DIR = os.path.join(HERE, "dxf_svg")
STL_DIR = os.path.join(HERE, "stl")
MANIFEST_PATH = os.path.join(HERE, "MANIFEST.json")
README_PATH = os.path.join(HERE, "README.md")

# PLA+ / PETG density (g/cm^3) and effective print infill multiplier (40% gyroid + 4 perimeters ~= 0.58 solid eq)
FILAMENT_DENSITY_G_CM3 = 1.24
EFFECTIVE_INFILL_FACTOR = 0.58


# =====================================================================
# Part 1: 2D DXF (AC1009) + 1:1 Millimeter SVG Writer
# =====================================================================
class Sheet2D:
    """2D CAD sheet in millimeters centered at (0, 0) with DXF + SVG export."""

    def __init__(self, name: str, title: str, width_mm: float, height_mm: float, material_note: str):
        self.name = name
        self.title = title
        self.width_mm = width_mm
        self.height_mm = height_mm
        self.material_note = material_note
        # Entities:rects/rounded_rects, circles, slots, etch_rects, labels
        self.rounded_rects: List[Tuple[float, float, float, float, float, str]] = []
        self.circles: List[Tuple[float, float, float, str, str]] = []
        self.labels: List[Tuple[float, float, str]] = []

    def add_rounded_rect(
        self, cx: float, cy: float, w: float, h: float, r: float = 0.0, layer: str = "CUT_OUTER"
    ) -> None:
        self.rounded_rects.append((cx, cy, w, h, r, layer))

    def add_hole(self, cx: float, cy: float, diameter: float, layer: str = "CUT_HOLES", tag: str = "") -> None:
        self.circles.append((cx, cy, diameter / 2.0, layer, tag))

    def add_bolt_rect(
        self,
        cx: float,
        cy: float,
        span_x: float,
        span_y: float,
        hole_dia: float,
        tag: str = "",
        etch_box: Tuple[float, float] | None = None,
    ) -> None:
        if etch_box is not None:
            self.add_rounded_rect(cx, cy, etch_box[0], etch_box[1], r=2.0, layer="ETCH_REF")
        for sx in (-0.5, 0.5):
            for sy in (-0.5, 0.5):
                self.add_hole(cx + sx * span_x, cy + sy * span_y, hole_dia, layer="CUT_HOLES", tag=tag)

    def add_label(self, x: float, y: float, text: str) -> None:
        self.labels.append((x, y, text))

    def _rect_segments_and_arcs(
        self, cx: float, cy: float, w: float, h: float, r: float
    ) -> Tuple[List[Tuple[float, float, float, float]], List[Tuple[float, float, float, float, float]]]:
        x0, x1 = cx - w / 2.0, cx + w / 2.0
        y0, y1 = cy - h / 2.0, cy + h / 2.0
        if r <= 0.0:
            lines = [
                (x0, y0, x1, y0),
                (x1, y0, x1, y1),
                (x1, y1, x0, y1),
                (x0, y1, x0, y0),
            ]
            return lines, []
        lines = [
            (x0 + r, y0, x1 - r, y0),
            (x1, y0 + r, x1, y1 - r),
            (x1 - r, y1, x0 + r, y1),
            (x0, y1 - r, x0, y0 + r),
        ]
        arcs = [
            (x1 - r, y0 + r, r, 270.0, 360.0),
            (x1 - r, y1 - r, r, 0.0, 90.0),
            (x0 + r, y1 - r, r, 90.0, 180.0),
            (x0 + r, y0 + r, r, 180.0, 270.0),
        ]
        return lines, arcs

    def write_dxf(self, path: str) -> None:
        out: List[str] = [
            "0", "SECTION", "2", "HEADER",
            "9", "$ACADVER", "1", "AC1009",
            "9", "$INSUNITS", "70", "4",  # 4 = millimeters
            "0", "ENDSEC",
            "0", "SECTION", "2", "TABLES",
            "0", "TABLE", "2", "LAYER", "70", "4",
        ]
        for lname, color in (("CUT_OUTER", 1), ("CUT_HOLES", 2), ("ETCH_REF", 4), ("TEXT_NOTES", 3)):
            out += ["0", "LAYER", "2", lname, "70", "0", "62", str(color), "6", "CONTINUOUS"]
        out += ["0", "ENDTAB", "0", "ENDSEC", "0", "SECTION", "2", "ENTITIES"]

        for cx, cy, w, h, r, layer in self.rounded_rects:
            lines, arcs = self._rect_segments_and_arcs(cx, cy, w, h, r)
            for x1, y1, x2, y2 in lines:
                out += [
                    "0", "LINE", "8", layer,
                    "10", f"{x1:.4f}", "20", f"{y1:.4f}", "30", "0.0",
                    "11", f"{x2:.4f}", "21", f"{y2:.4f}", "31", "0.0",
                ]
            for ax, ay, ar, a0, a1 in arcs:
                out += [
                    "0", "ARC", "8", layer,
                    "10", f"{ax:.4f}", "20", f"{ay:.4f}", "30", "0.0",
                    "40", f"{ar:.4f}", "50", f"{a0:.2f}", "51", f"{a1:.2f}",
                ]

        for cx, cy, rad, layer, _tag in self.circles:
            out += [
                "0", "CIRCLE", "8", layer,
                "10", f"{cx:.4f}", "20", f"{cy:.4f}", "30", "0.0",
                "40", f"{rad:.4f}",
            ]

        for lx, ly, txt in self.labels:
            out += [
                "0", "TEXT", "8", "TEXT_NOTES",
                "10", f"{lx:.4f}", "20", f"{ly:.4f}", "30", "0.0",
                "40", "6.0", "1", txt,
            ]

        out += ["0", "ENDSEC", "0", "EOF"]
        with open(path, "w", encoding="ascii", newline="\n") as f:
            f.write("\n".join(out) + "\n")

    def write_svg(self, path: str) -> None:
        margin = 45.0
        vw = self.width_mm + 2 * margin
        vh = self.height_mm + 2 * margin
        vx0 = -self.width_mm / 2.0 - margin
        vy0 = -self.height_mm / 2.0 - margin

        lines = [
            '<?xml version="1.0" encoding="UTF-8"?>',
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{vw:.1f}mm" height="{vh:.1f}mm" '
            f'viewBox="{vx0:.2f} {vy0:.2f} {vw:.2f} {vh:.2f}">',
            f'  <rect x="{vx0:.2f}" y="{vy0:.2f}" width="{vw:.2f}" height="{vh:.2f}" fill="#0f172a"/>',
            '  <!-- Center crosshairs -->',
            f'  <line x1="{-self.width_mm/2 - 15:.1f}" y1="0" x2="{self.width_mm/2 + 15:.1f}" y2="0" '
            'stroke="#334155" stroke-width="0.4" stroke-dasharray="4,3"/>',
            f'  <line x1="0" y1="{-self.height_mm/2 - 15:.1f}" x2="0" y2="{self.height_mm/2 + 15:.1f}" '
            'stroke="#334155" stroke-width="0.4" stroke-dasharray="4,3"/>',
        ]

        for cx, cy, w, h, r, layer in self.rounded_rects:
            # SVG Y is down, so negate cy
            rx = cx - w / 2.0
            ry = -cy - h / 2.0
            if layer == "CUT_OUTER":
                stroke, sw, dash, fill = "#ef4444", "1.2", "", "rgba(30,41,59,0.55)"
            elif layer == "CUT_HOLES":
                stroke, sw, dash, fill = "#facc15", "0.9", "", "#0f172a"
            else:
                stroke, sw, dash, fill = "#38bdf8", "0.6", 'stroke-dasharray="3,2"', "none"
            lines.append(
                f'  <rect x="{rx:.3f}" y="{ry:.3f}" width="{w:.3f}" height="{h:.3f}" '
                f'rx="{r:.3f}" ry="{r:.3f}" fill="{fill}" stroke="{stroke}" stroke-width="{sw}" {dash}/>'
            )

        for cx, cy, rad, layer, _tag in self.circles:
            stroke = "#facc15" if layer == "CUT_HOLES" else "#38bdf8"
            fill = "#0f172a" if layer == "CUT_HOLES" else "none"
            lines.append(
                f'  <circle cx="{cx:.3f}" cy="{-cy:.3f}" r="{rad:.3f}" '
                f'fill="{fill}" stroke="{stroke}" stroke-width="0.8"/>'
            )

        # Title & legend
        ty = -self.height_mm / 2.0 - margin + 14.0
        lines.append(
            f'  <text x="{vx0 + 10:.1f}" y="{ty:.1f}" fill="#f8fafc" font-family="monospace" font-size="8" font-weight="bold">'
            f'{self.title} ({self.width_mm:.0f} x {self.height_mm:.0f} mm)</text>'
        )
        lines.append(
            f'  <text x="{vx0 + 10:.1f}" y="{ty + 10:.1f}" fill="#94a3b8" font-family="monospace" font-size="5.5">'
            f'{self.material_note} | RED=Outer Cut, YELLOW=Through Holes/Slots, CYAN=Etch/Ref</text>'
        )
        for lx, ly, txt in self.labels:
            lines.append(
                f'  <text x="{lx:.2f}" y="{-ly:.2f}" fill="#34d399" font-family="monospace" '
                f'font-size="5.0" text-anchor="middle">{txt}</text>'
            )
        lines.append("</svg>")
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(lines) + "\n")


def build_2d_sheets() -> List[Dict[str, object]]:
    os.makedirs(DXF_DIR, exist_ok=True)
    sheets_meta = []

    # 1. 680 x 540 mm Anti-Tip Base Deck (Happylab Wien Trotec Speedy 400 / CNC Router)
    # Note: In robot coordinates, column center is at (-50mm, 0) relative to deck center because
    # deck is shifted +50mm forward (bx = +50mm). Here (0,0) is deck geometric center;
    # column center is at x_col = -50.0 mm!
    s1 = Sheet2D(
        "01_base_deck_680x540mm",
        "SASCHIBOT P6-01: Anti-Tip Mobile Base Deck Plate",
        680.0,
        540.0,
        "Happylab Wien (1020) Trotec Speedy 400 (1000x610 bed) or CNC Router | 12mm Birch Multiplex or 6mm 5083 Alu",
    )
    s1.add_rounded_rect(0.0, 0.0, 680.0, 540.0, r=15.0, layer="CUT_OUTER")
    x_col = -50.0  # Column axis at -50mm from deck midpoint -> front deck extends +390mm forward of column!
    # 280x280mm Column Pedestal Flange footprint + 8x M8 (8.5mm) bolt pattern + 60mm cable pass-through
    s1.add_rounded_rect(x_col, 0.0, 280.0, 280.0, r=6.0, layer="ETCH_REF")
    s1.add_rounded_rect(x_col, 0.0, 160.0, 160.0, r=2.0, layer="ETCH_REF")
    s1.add_hole(x_col, 0.0, 60.0, layer="CUT_HOLES", tag="column_loom_pass_60mm")
    for bx, by in (
        (-120, -120), (0, -120), (120, -120),
        (120, 0), (120, 120), (0, 120),
        (-120, 120), (-120, 0),
    ):
        s1.add_hole(x_col + bx, by, 8.5, layer="CUT_HOLES", tag="M8_pedestal")
    s1.add_label(x_col, -152.0, "COLUMN PEDESTAL 280x280 (8x M8, x=-50mm)")

    # 2x Rear Corner 80mm Swivel Caster plates (x=-295 in deck frame = -245 in col frame, y=+-220)
    for cy, ctag in (
        (220.0, "CASTER_RL (-245,+220)"),
        (-220.0, "CASTER_RR (-245,-220)"),
    ):
        s1.add_bolt_rect(-295.0, cy, 60.0, 45.0, 6.5, tag="M6_caster", etch_box=(82.0, 66.0))
        s1.add_label(-295.0, cy + (42.0 if cy > 0 else -46.0), ctag)

    # 2x Front-Drive Outboard 200mm Wheels (at x=+170 deck frame = +220 col frame, y=+-232mm inner bracket, wheel at y=+-305mm, 7.5 mm clear of the 540 mm deck edge; moved from 298 on 2026-12-19)
    for sy, wtag in ((1.0, "WHEEL_FL (y=+305mm)"), (-1.0, "WHEEL_FR (y=-305mm)")):
        s1.add_bolt_rect(170.0, sy * 232.0, 90.0, 36.0, 6.5, tag="M6_drive_motor", etch_box=(120.0, 52.0))
        # Outboard tire reference envelope
        s1.add_rounded_rect(170.0, sy * 305.0, 200.0, 55.0, r=8.0, layer="ETCH_REF")
        s1.add_label(170.0, sy * 192.0, wtag)

    # 2x Front Anti-Tip Horn Mounts (x=+295 in deck frame = +345 col frame, y=+-220)
    for cy, htag in (
        (220.0, "ANTI_TIP_HORN_FL (+345,+220)"),
        (-220.0, "ANTI_TIP_HORN_FR (+345,-220)"),
    ):
        s1.add_bolt_rect(295.0, cy, 35.0, 25.0, 5.5, tag="M5_horn", etch_box=(60.0, 40.0))
        s1.add_label(295.0, cy + (32.0 if cy > 0 else -36.0), htag)

    # Rear Counterweight Battery / 24kg Ballast Bay (x = -130mm in deck frame = -180mm behind column)
    s1.add_rounded_rect(-130.0, 0.0, 210.0, 260.0, r=4.0, layer="ETCH_REF")
    for sy in (-110.0, 110.0):
        for sx in (-190.0, -70.0):
            s1.add_rounded_rect(sx, sy, 36.0, 8.0, r=3.5, layer="CUT_HOLES")
    s1.add_label(-130.0, 0.0, "24kg LiFePO4 / BALLAST BAY (REAR COUNTERWEIGHT)")

    # Front Navigation LiDAR / Bumper Mount (x = +290mm deck frame = +340mm robot frame)
    s1.add_hole(290.0, 0.0, 24.0, layer="CUT_HOLES", tag="front_lidar_wire")
    s1.add_bolt_rect(290.0, 0.0, 44.0, 44.0, 4.2, tag="M4_front_lidar", etch_box=(76.0, 76.0))
    s1.add_label(290.0, -52.0, "FRONT NAV LIDAR")

    # Rear Dock Charging Pogo Contact & IR Receiver Mount (x = -315mm deck frame)
    s1.add_bolt_rect(-315.0, 0.0, 30.0, 80.0, 4.2, tag="M4_dock_contacts", etch_box=(44.0, 110.0))
    s1.add_label(-265.0, 0.0, "DOCK CONTACTS")

    # 2. 280 x 280 mm Column Pedestal Flange Plate
    s2 = Sheet2D(
        "02_column_pedestal_flange_280x280mm",
        "SASCHIBOT P6-02: 3-Stage Column Pedestal Adapter Flange",
        280.0,
        280.0,
        "Happylab Wien (1020) Metal Workshop / CNC | 10mm 6061 Aluminum or 8mm S235 Steel",
    )
    s2.add_rounded_rect(0.0, 0.0, 280.0, 280.0, r=8.0, layer="CUT_OUTER")
    s2.add_rounded_rect(0.0, 0.0, 160.0, 160.0, r=2.0, layer="ETCH_REF")
    s2.add_hole(0.0, 0.0, 60.0, layer="CUT_HOLES", tag="center_wire_bore_60mm")
    for bx, by in (
        (-120, -120), (0, -120), (120, -120),
        (120, 0), (120, 120), (0, 120),
        (-120, 120), (-120, 0),
    ):
        s2.add_hole(bx, by, 8.5, layer="CUT_HOLES", tag="M8_outer_deck_bolt")
    for bx, by in ((-65, -65), (65, -65), (65, 65), (-65, 65)):
        s2.add_hole(bx, by, 10.5, layer="CUT_HOLES", tag="M10_inner_column_bolt")
    s2.add_label(0.0, -95.0, "INNER 4x M10 (130x130) -> STAGE1 COLUMN")
    s2.add_label(0.0, -132.0, "OUTER 8x M8 (240x240) -> 680x540 BASE DECK")

    # 3. 180 x 110 mm Landscape Head Dark Acrylic Visor Bezel (TMW techLAB CO2 Laser)
    s3 = Sheet2D(
        "03_head_visor_bezel_180x110mm",
        "SASCHIBOT P6-03: Landscape Head Smoked Acrylic Visor Bezel",
        180.0,
        110.0,
        "TMW techLAB (1140) CO2 Laser | 3mm Smoked Dark PMMA Acrylic (EUR 5/sheet)",
    )
    s3.add_rounded_rect(0.0, 0.0, 180.0, 110.0, r=8.0, layer="CUT_OUTER")
    s3.add_bolt_rect(0.0, 0.0, 162.0, 92.0, 3.2, tag="M3_visor_mount")
    # Visor camera lens hole at top center (+34mm Y)
    s3.add_hole(0.0, 34.0, 14.0, layer="CUT_HOLES", tag="visor_cam_14mm")
    # Etched alignment windows for cyan LED eyes + status bar behind smoked acrylic
    s3.add_rounded_rect(-42.0, 6.0, 28.0, 42.0, r=4.0, layer="ETCH_REF")
    s3.add_rounded_rect(42.0, 6.0, 28.0, 42.0, r=4.0, layer="ETCH_REF")
    s3.add_rounded_rect(0.0, -28.0, 56.0, 12.0, r=3.0, layer="ETCH_REF")
    s3.add_label(0.0, 0.0, "CYAN LED EYES + STATUS BAR BEHIND SMOKED PMMA")

    # 4. 600 x 600 mm Autonomous Charging Dock Pad & AprilTag Plate
    s4 = Sheet2D(
        "04_dock_pad_and_tag_plate_600x600mm",
        "SASCHIBOT P6-04: Autonomous Charging Dock Pad & AprilTag Plate",
        600.0,
        600.0,
        "TMW techLAB / Maker Austria (1050) | 18mm Multiplex Pad + 3mm Acrylic AprilTag 36h11 id 7",
    )
    s4.add_rounded_rect(0.0, 0.0, 600.0, 600.0, r=12.0, layer="CUT_OUTER")
    # Rear pylon mortise slots (x = -240mm)
    for sy in (-160.0, 0.0, 160.0):
        s4.add_rounded_rect(-240.0, sy, 18.0, 80.0, r=2.0, layer="CUT_HOLES")
    # Caster guide rails etch + M5 mount holes
    s4.add_bolt_rect(40.0, 235.0, 320.0, 0.0, 5.2, tag="M5_left_guide", etch_box=(380.0, 24.0))
    s4.add_bolt_rect(40.0, -235.0, 320.0, 0.0, 5.2, tag="M5_right_guide", etch_box=(380.0, 24.0))
    # Nested 160x160mm AprilTag 36h11 id 7 plate reference in center
    s4.add_rounded_rect(0.0, 0.0, 160.0, 160.0, r=4.0, layer="ETCH_REF")
    s4.add_bolt_rect(0.0, 0.0, 140.0, 140.0, 4.2, tag="M4_apriltag_plate")
    s4.add_label(0.0, 0.0, "APRILTAG 36h11 ID 7 PLATE (160x160mm)")
    s4.add_label(-200.0, 0.0, "PYLON MORTISES (3x 18x80mm)")

    for sh in (s1, s2, s3, s4):
        dxf_p = os.path.join(DXF_DIR, f"{sh.name}.dxf")
        svg_p = os.path.join(DXF_DIR, f"{sh.name}.svg")
        sh.write_dxf(dxf_p)
        sh.write_svg(svg_p)
        sheets_meta.append({
            "name": sh.name,
            "title": sh.title,
            "dimensions_mm": [sh.width_mm, sh.height_mm],
            "holes_count": len(sh.circles),
            "profiles_count": len(sh.rounded_rects),
            "dxf_path": f"dxf_svg/{sh.name}.dxf",
            "svg_path": f"dxf_svg/{sh.name}.svg",
            "dxf_bytes": os.path.getsize(dxf_p),
            "svg_bytes": os.path.getsize(svg_p),
        })
    return sheets_meta


# =====================================================================
# Part 2: 3D Watertight Manifold Binary STL Builder & Verifier
# =====================================================================
Vec3 = Tuple[float, float, float]
Tri = Tuple[Vec3, Vec3, Vec3]


def _q(v: Vec3) -> Vec3:
    """Quantize vertex coordinates to 0.001 mm so shared vertices match bit-exact."""
    return (round(v[0], 4), round(v[1], 4), round(v[2], 4))


def _tri_normal(a: Vec3, b: Vec3, c: Vec3) -> Vec3:
    ux, uy, uz = b[0] - a[0], b[1] - a[1], b[2] - a[2]
    vx, vy, vz = c[0] - a[0], c[1] - a[1], c[2] - a[2]
    nx = uy * vz - uz * vy
    ny = uz * vx - ux * vz
    nz = ux * vy - uy * vx
    ln = math.sqrt(nx * nx + ny * ny + nz * nz)
    if ln < 1e-12:
        return (0.0, 0.0, 1.0)
    return (nx / ln, ny / ln, nz / ln)


def _quad(v0: Vec3, v1: Vec3, v2: Vec3, v3: Vec3) -> List[Tri]:
    """Two CCW triangles (v0, v1, v2) and (v0, v2, v3)."""
    return [(_q(v0), _q(v1), _q(v2)), (_q(v0), _q(v2), _q(v3))]


def make_box(x0: float, x1: float, y0: float, y1: float, z0: float, z1: float) -> List[Tri]:
    """Watertight axis-aligned box with outward-facing CCW normals."""
    p000, p100, p110, p010 = (x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0)
    p001, p101, p111, p011 = (x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)
    tris: List[Tri] = []
    tris += _quad(p001, p101, p111, p011)  # +Z top
    tris += _quad(p000, p010, p110, p100)  # -Z bottom
    tris += _quad(p100, p110, p111, p101)  # +X front
    tris += _quad(p000, p001, p011, p010)  # -X back
    tris += _quad(p010, p011, p111, p110)  # +Y left
    tris += _quad(p000, p100, p101, p001)  # -Y right
    return tris


def make_lofted_horn(sections: List[Tuple[float, float, float, float, float]], y_offset: float = 0.0) -> List[Tri]:
    """Watertight lofted prism along X from rectangular cross-sections (x, y0, y1, z0, z1) with y_offset."""
    tris: List[Tri] = []
    sec_verts = []
    for x, y0, y1, z0, z1 in sections:
        sec_verts.append([
            (x, y0 + y_offset, z0),
            (x, y1 + y_offset, z0),
            (x, y1 + y_offset, z1),
            (x, y0 + y_offset, z1),
        ])
    for i in range(len(sections) - 1):
        s0, s1 = sec_verts[i], sec_verts[i + 1]
        for k in range(4):
            kn = (k + 1) % 4
            tris += _quad(s0[k], s0[kn], s1[kn], s1[k])
    b = sec_verts[0]
    tris += _quad(b[0], b[3], b[2], b[1])
    f = sec_verts[-1]
    tris += _quad(f[0], f[1], f[2], f[3])
    return tris


def make_hollow_tube_Z(
    x_outer: float,
    y_outer: float,
    x_inner: float,
    y_inner: float,
    z0: float,
    z1: float,
    cx: float = 0.0,
    cy: float = 0.0,
) -> List[Tri]:
    """Watertight rectangular tube along Z with outer dimensions (x_outer, y_outer) and inner bore (x_inner, y_inner)."""
    ox0, ox1 = cx - x_outer / 2.0, cx + x_outer / 2.0
    oy0, oy1 = cy - y_outer / 2.0, cy + y_outer / 2.0
    ix0, ix1 = cx - x_inner / 2.0, cx + x_inner / 2.0
    iy0, iy1 = cy - y_inner / 2.0, cy + y_inner / 2.0

    # 8 outer vertices, 8 inner vertices
    O0 = [(ox0, oy0, z0), (ox1, oy0, z0), (ox1, oy1, z0), (ox0, oy1, z0)]
    O1 = [(ox0, oy0, z1), (ox1, oy0, z1), (ox1, oy1, z1), (ox0, oy1, z1)]
    I0 = [(ix0, iy0, z0), (ix1, iy0, z0), (ix1, iy1, z0), (ix0, iy1, z0)]
    I1 = [(ix0, iy0, z1), (ix1, iy0, z1), (ix1, iy1, z1), (ix0, iy1, z1)]

    tris: List[Tri] = []
    for k in range(4):
        kn = (k + 1) % 4
        # Outer wall (+outward normal)
        tris += _quad(O0[k], O0[kn], O1[kn], O1[k])
        # Inner wall (inward toward bore normal)
        tris += _quad(I0[kn], I0[k], I1[k], I1[kn])
        # Top annulus (+Z normal, matching reverse of O1[kn]->O1[k] and I1[k]->I1[kn])
        tris += _quad(O1[k], O1[kn], I1[kn], I1[k])
        # Bottom annulus (-Z normal, matching reverse of O0[k]->O0[kn] and I0[kn]->I0[k])
        tris += _quad(I0[k], I0[kn], O0[kn], O0[k])
    return tris


def make_arch_fender(radius_inner: float, radius_outer: float, width_y: float, segs: int = 24) -> List[Tri]:
    """Watertight 180-degree wheel-arch fender along X-Z plane with thickness (radius_outer - radius_inner) and width_y."""
    tris: List[Tri] = []
    y0, y1 = -width_y / 2.0, width_y / 2.0
    angles = [math.pi * i / segs for i in range(segs + 1)]
    for i in range(segs):
        a0, a1 = angles[i], angles[i + 1]
        c0, s0 = math.cos(a0), math.sin(a0)
        c1, s1 = math.cos(a1), math.sin(a1)

        # Inner and outer points at y0 and y1
        i0_y0 = (radius_inner * c0, y0, radius_inner * s0)
        i1_y0 = (radius_inner * c1, y0, radius_inner * s1)
        o0_y0 = (radius_outer * c0, y0, radius_outer * s0)
        o1_y0 = (radius_outer * c1, y0, radius_outer * s1)

        i0_y1 = (radius_inner * c0, y1, radius_inner * s0)
        i1_y1 = (radius_inner * c1, y1, radius_inner * s1)
        o0_y1 = (radius_outer * c0, y1, radius_outer * s0)
        o1_y1 = (radius_outer * c1, y1, radius_outer * s1)

        # Outer curved surface (outward radial)
        tris += _quad(o0_y0, o1_y0, o1_y1, o0_y1)
        # Inner curved surface (inward radial)
        tris += _quad(i0_y1, i1_y1, i1_y0, i0_y0)
        # -Y side wall
        tris += _quad(i0_y0, i1_y0, o1_y0, o0_y0)
        # +Y side wall
        tris += _quad(o0_y1, o1_y1, i1_y1, i0_y1)

        if i == 0:
            # Start cap at angle=0 (z=0, +X)
            tris += _quad(i0_y0, o0_y0, o0_y1, i0_y1)
        if i == segs - 1:
            # End cap at angle=pi (z=0, -X)
            tris += _quad(o1_y0, i1_y0, i1_y1, o1_y1)
    return [(a, c, b) for (a, b, c) in tris]


def verify_watertight_and_volume(tris: List[Tri]) -> Dict[str, float | int | bool]:
    """Verifies that every directed edge (u->v) has a matching reverse edge (v->u) and computes signed volume."""
    directed_edges: Counter[Tuple[Vec3, Vec3]] = Counter()
    undirected_edges: Counter[Tuple[Vec3, Vec3]] = Counter()
    vol6 = 0.0
    xs, ys, zs = [], [], []

    for a, b, c in tris:
        for v in (a, b, c):
            xs.append(v[0])
            ys.append(v[1])
            zs.append(v[2])
        # Signed volume of tetrahedron with origin (mm^3)
        vol6 += (
            a[0] * (b[1] * c[2] - b[2] * c[1])
            - a[1] * (b[0] * c[2] - b[2] * c[0])
            + a[2] * (b[0] * c[1] - b[1] * c[0])
        )
        for u, v in ((a, b), (b, c), (c, a)):
            directed_edges[(u, v)] += 1
            ek = (u, v) if u <= v else (v, u)
            undirected_edges[ek] += 1

    non_manifold = sum(1 for cnt in undirected_edges.values() if cnt != 2)
    unpaired_directed = sum(
        1 for (u, v), cnt in directed_edges.items() if directed_edges.get((v, u), 0) != cnt
    )
    vol_cm3 = (vol6 / 6.0) / 1000.0
    est_grams = round(vol_cm3 * FILAMENT_DENSITY_G_CM3 * EFFECTIVE_INFILL_FACTOR, 1)
    return {
        "triangles": len(tris),
        "non_manifold_edges": non_manifold,
        "unpaired_directed_edges": unpaired_directed,
        "watertight": (non_manifold == 0 and unpaired_directed == 0 and vol_cm3 > 0.0),
        "volume_cm3": round(vol_cm3, 2),
        "estimated_print_grams": est_grams,
        "techlab_cost_eur_range": [round(est_grams * 0.10, 2), round(est_grams * 0.30, 2)],
        "bbox_mm": [
            round(max(xs) - min(xs), 2),
            round(max(ys) - min(ys), 2),
            round(max(zs) - min(zs), 2),
        ],
    }


def write_binary_stl(path: str, name: str, tris: List[Tri]) -> Dict[str, object]:
    stats = verify_watertight_and_volume(tris)
    assert stats["watertight"], f"STL {name} failed watertight gate: {stats}"
    header = f"SASCHIBOT P6 CAD - {name}".encode("ascii")[:80].ljust(80, b" ")
    buf = bytearray(header)
    buf.extend(struct.pack("<I", len(tris)))
    for a, b, c in tris:
        nx, ny, nz = _tri_normal(a, b, c)
        buf.extend(
            struct.pack(
                "<12fH",
                nx, ny, nz,
                a[0], a[1], a[2],
                b[0], b[1], b[2],
                c[0], c[1], c[2],
                0,
            )
        )
    with open(path, "wb") as f:
        f.write(buf)
    stats["name"] = name
    stats["stl_path"] = f"stl/{name}.stl"
    stats["stl_bytes"] = len(buf)
    return stats


def build_3d_stls() -> List[Dict[str, object]]:
    os.makedirs(STL_DIR, exist_ok=True)
    parts: List[Tuple[str, List[Tri], str]] = []

    # 1. Wave 1 / Visit 1: STS3215 Bench Test Stand (76 x 56 x 46 mm)
    # Outer cradle + hollow 40.4 x 20.4 mm pocket for STS3215 servo + base clamping flanges
    stand_tris = (
        make_hollow_tube_Z(56.0, 36.0, 40.4, 20.4, 4.0, 46.0)
        + make_box(-38.0, -28.0, -18.0, 18.0, 0.0, 6.0)
        + make_box(28.0, 38.0, -18.0, 18.0, 0.0, 6.0)
    )
    parts.append((
        "01_sts3215_bench_test_mount",
        stand_tris,
        "TMW techLAB Visit 1 / Wave 1: STS3215 (40.4x20.4mm pocket) bench cradle with side desk-clamp ears",
    ))

    # 2. Robonine 84mm Parallel-Jaw Gripper Base Housing (64 x 108 x 38 mm)
    gripper_base_tris = (
        make_hollow_tube_Z(54.0, 96.0, 40.4, 20.4, 2.0, 38.0)
        + make_box(-28.0, 28.0, -54.0, -48.0, 0.0, 24.0)
        + make_box(-28.0, 28.0, 48.0, 54.0, 0.0, 24.0)
    )
    parts.append((
        "02_robonine_parallel_gripper_base",
        gripper_base_tris,
        "TMW techLAB Visit 1: Robonine 84mm stroke parallel-jaw housing with central STS3215 servo bay & guide rails",
    ))

    # 3. Robonine Parallel-Jaw Finger Pair (2 fingers, 22 x 18 x 100 mm + jaw base)
    finger_tris = (
        make_box(-10.0, 10.0, -48.0, -30.0, 2.0, 100.0)
        + make_box(-11.0, 11.0, -30.0, -22.0, 0.0, 18.0)
        + make_box(-10.0, 10.0, 30.0, 48.0, 2.0, 100.0)
        + make_box(-11.0, 11.0, 22.0, 30.0, 0.0, 18.0)
    )
    parts.append((
        "03_robonine_parallel_finger_pair",
        finger_tris,
        "TMW techLAB Visit 1: Matched left/right parallel-jaw fingers (100mm length) with modular fingertip step",
    ))

    # 4. Expressive Landscape Head Shell (130 x 210 x 150 mm, 4mm wall thickness + brow + ear pods)
    head_tris = (
        make_hollow_tube_Z(130.0, 210.0, 122.0, 202.0, 0.0, 150.0)
        + make_box(-64.0, 64.0, -104.0, 104.0, -4.0, 0.0)  # Bottom neck deck plate
        + make_box(-30.0, 30.0, -113.0, -105.0, 40.0, 110.0)  # Right ear pod boss
        + make_box(-30.0, 30.0, 105.0, 113.0, 40.0, 110.0)   # Left ear pod boss
    )
    parts.append((
        "04_landscape_head_shell_130x210x150mm",
        head_tris,
        "Happylab Bambu X1C / Prusa XL: 130x210x150mm hollow (4mm wall) landscape head shell + ear pods",
    ))

    # 5. Outboard 200mm Drive Wheel Arch Fender (236 mm span, R108 inner / R118 outer, 64 mm wide)
    fender_tris = make_arch_fender(108.0, 118.0, 64.0, segs=28)
    parts.append((
        "05_wheel_arch_fender_200mm",
        fender_tris,
        "TMW techLAB FDM: Protective wheel-arch fender for outboard 200x55mm differential-drive wheel",
    ))

    # 6. 3-Stage Telescopic Column Pinch-Point Safety Guard Collar (172 x 172 x 24 mm, 129 x 129 mm inner bore)
    collar_tris = make_hollow_tube_Z(172.0, 172.0, 129.0, 129.0, 0.0, 24.0)
    parts.append((
        "06_column_pinch_guard_collar",
        collar_tris,
        "TMW techLAB Safety Rule: Stage-overlap pinch-point guard collar for the 3-stage telescopic lift column",
    ))

    # 7. Low-Profile Front Anti-Tip Horn Pair (Matched L/R ski profile with 15mm ground clearance)
    horn_sections = [
        (-25.0, -16.0, 16.0, 24.0, 40.0),
        (0.0, -16.0, 16.0, 20.0, 40.0),
        (25.0, -14.0, 14.0, 15.0, 36.0),
        (45.0, -12.0, 12.0, 20.0, 32.0),
        (60.0, -8.0, 8.0, 26.0, 30.0),
    ]
    horn_tris = (
        make_lofted_horn(horn_sections, y_offset=-26.0)
        + make_lofted_horn(horn_sections, y_offset=26.0)
    )
    parts.append((
        "07_front_anti_tip_horn_pair",
        horn_tris,
        "TMW techLAB FDM: Low-profile anti-tip horn pair with smooth ski nose & 15mm clearance (prevents braking tip without snagging)",
    ))

    # 8. Wrist Micro-Cam & LED Ring Mount (Endoscopic eye-in-hand for kettle gauges & coffee canister inspection)
    cam_mount_tris = (
        make_hollow_tube_Z(40.0, 40.0, 28.0, 28.0, 0.0, 24.0)
        + make_hollow_tube_Z(20.0, 20.0, 10.0, 10.0, 4.0, 28.0, cx=26.0, cy=0.0)
        + make_box(18.0, 28.0, -8.0, 8.0, 0.0, 6.0)
    )
    parts.append((
        "08_wrist_micro_cam_ring_mount",
        cam_mount_tris,
        "TMW techLAB FDM: Wrist collar mount with 25deg forward snout for OV9734/OV9281 micro-cam & ring LED (kettle gauge & canister inspection)",
    ))

    # 9. Base Modular Caddy Receiver Bracket Pair (Self-locating drop-in guide brackets for rear cargo & drink tray)
    bracket_tris = []
    for sy in (-1.0, 1.0):
        cy = sy * 28.0
        oy = sy * 10.0
        bracket_tris += (
            make_box(-22.0, 22.0, cy - 16.0, cy + 16.0, 0.0, 8.0)
            + make_box(-12.0, 20.0, cy + oy - 4.0, cy + oy + 4.0, 6.0, 30.0)
            + make_box(-20.0, -14.0, cy - 14.0, cy + 14.0, 6.0, 30.0)
            + make_box(10.0, 16.0, cy - 8.0, cy + 8.0, 6.0, 22.0)
        )
    parts.append((
        "09_base_modular_caddy_receiver_bracket_pair",
        bracket_tris,
        "TMW techLAB FDM: Matched pair of chamfered drop-in guide brackets for rear base cargo basket & butler drink tray",
    ))

    # 10. Easy-Grip Tool & Spray Bottle Actuation Adapter (Registration clamp for screwdrivers & trigger-spray bottles)
    tool_adapter_tris = (
        make_hollow_tube_Z(38.0, 38.0, 24.0, 24.0, 0.0, 45.0)
        + make_box(-18.0, 18.0, 18.0, 26.0, 8.0, 38.0)
        + make_box(-18.0, 18.0, -26.0, -18.0, 8.0, 38.0)
        + make_box(16.0, 36.0, -6.0, 6.0, 32.0, 42.0)
    )
    parts.append((
        "10_easy_grip_tool_and_spray_adapter",
        tool_adapter_tris,
        "TMW techLAB FDM: Parallel-jaw tool sleeve & spray bottle trigger lever (allows parallel gripper to actuate household sprayers)",
    ))

    stls_meta = []
    for name, tris, desc in parts:
        stl_p = os.path.join(STL_DIR, f"{name}.stl")
        st = write_binary_stl(stl_p, name, tris)
        st["description"] = desc
        stls_meta.append(st)
    return stls_meta


def write_readme_and_manifest(sheets: List[Dict[str, object]], stls: List[Dict[str, object]]) -> None:
    total_grams = round(sum(float(s["estimated_print_grams"]) for s in stls), 1)
    manifest = {
        "package": "saschibot-p6-vienna-fabrication-pack",
        "generated_by": "models/fabrication/generate_fabrication_pack.py",
        "sheets_2d_dxf_svg": sheets,
        "meshes_3d_stl": stls,
        "totals": {
            "sheets_count": len(sheets),
            "stls_count": len(stls),
            "all_stls_watertight": all(bool(s["watertight"]) for s in stls),
            "total_estimated_filament_grams": total_grams,
            "total_techlab_filament_cost_eur": [round(total_grams * 0.10, 2), round(total_grams * 0.30, 2)],
        },
    }
    with open(MANIFEST_PATH, "w", encoding="utf-8", newline="\n") as f:
        json.dump(manifest, f, indent=2)

    md = [
        "# P6 Fabrication CAD Package (Vienna Makerspaces: Happylab 1020 & TMW techLAB 1140)",
        "",
        "All files in this folder are **deterministically generated and verified** by `generate_fabrication_pack.py`.",
        "",
        "## 1. 2D Laser & CNC Router Sheets (`dxf_svg/`)",
        "",
        "| Sheet | Dimensions (mm) | Holes | Target Vienna Facility & Machine | Files |",
        "|---|---|---|---|---|",
    ]
    for s in sheets:
        w, h = s["dimensions_mm"]
        md.append(
            f"| **{s['name']}** | `{w:.0f} x {h:.0f}` | `{s['holes_count']}` | {s['title']} | "
            f"[`{s['dxf_path']}`]({s['dxf_path']}) / [`{s['svg_path']}`]({s['svg_path']}) |"
        )

    md += [
        "",
        "## 2. 3D Printable Watertight Binary `.stl` Parts (`stl/`)",
        "",
        "| Part | BBox (mm) | Triangles | Watertight | Est. Mass (g) | TMW techLAB Cost (EUR 0.10-0.30/g) |",
        "|---|---|---|---|---|---|",
    ]
    for st in stls:
        bx, by, bz = st["bbox_mm"]
        c0, c1 = st["techlab_cost_eur_range"]
        md.append(
            f"| [`{st['stl_path']}`]({st['stl_path']}) | `{bx:.1f} x {by:.1f} x {bz:.1f}` | "
            f"`{st['triangles']}` | `{st['watertight']}` (`0` non-manifold) | **`{st['estimated_print_grams']} g`** | "
            f"`EUR {c0:.2f} - {c1:.2f}` |"
        )
    md += [
        "",
        f"**Total Print Queue Mass (1 set of above 6 parts):** **`{total_grams} g`** "
        f"(`EUR {total_grams * 0.10:.2f} - {total_grams * 0.30:.2f}` at TMW techLAB).",
    ]
    with open(README_PATH, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(md) + "\n")


def main() -> None:
    sheets = build_2d_sheets()
    stls = build_3d_stls()
    write_readme_and_manifest(sheets, stls)
    print(
        f"P6 Fabrication Pack PASS: {len(sheets)} DXF+SVG sheets, "
        f"{len(stls)} watertight binary STLs written to {HERE}"
    )


if __name__ == "__main__":
    main()
