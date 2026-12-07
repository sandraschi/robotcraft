"""saschirob v0 FreeCAD skeleton (headless macro).

Run:  freecadcmd.exe models/freecad/skeleton.py
Saves: models/freecad/saschirob_skeleton.FCStd (next to this file)

DIMS mirror models/generate_models.py DIMS (meters -> mm here). If the two
disagree, the generator wins and this macro gets re-stamped. Spreadsheet
`params` holds the master numbers inside the document itself.
v0 honesty: primitive boxes/cylinders/spheres, zero-pose (arms down,
lift stowed). Detailed printable shells are later CAD work, not this file.
"""
import os

import FreeCAD
import Part  # noqa: F401  (Part workbench registers document object types)

MM = 1000.0
D = {
    "base_lx": 0.68, "base_ly": 0.54, "base_lz": 0.10, "base_cz": 0.105, "base_bx": 0.05,
    "wheel_r": 0.100, "wheel_w": 0.055, "wheel_y": 0.298, "wheel_x": 0.05,
    "caster_r": 0.040, "caster_xf": 0.345, "caster_xr": -0.245, "caster_y": 0.235,
    "col1_s": 0.16, "col1_h": 0.56, "col1_base": 0.16,
    "col2_s": 0.125, "col2_h": 0.56, "col2_base": 0.28,
    "col3_s": 0.10, "col3_h": 0.56, "col3_base": 0.38,
    "shoulder_y": 0.22, "shoulder_dz": -0.04,
    "arm_upper": 0.25, "arm_fore": 0.24, "arm_wrist": 0.06,
    "finger_l": 0.10, "stroke": 0.042,
    "head_lx": 0.13, "head_ly": 0.21, "head_lz": 0.15,
    "lidar_r": 0.035, "lidar_h": 0.05,
}

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                   "saschirob_skeleton.FCStd")


def box(doc, name, dx, dy, dz, x, y, z):
    o = doc.addObject("Part::Box", name)
    o.Length, o.Width, o.Height = dx * MM, dy * MM, dz * MM
    o.Placement = FreeCAD.Placement(FreeCAD.Vector(x * MM, y * MM, z * MM),
                                    FreeCAD.Rotation())
    return o


def cylinder(doc, name, r, h, x, y, z, axis="z"):
    o = doc.addObject("Part::Cylinder", name)
    o.Radius, o.Height = r * MM, h * MM
    rot = FreeCAD.Rotation()
    if axis == "y":
        rot = FreeCAD.Rotation(FreeCAD.Vector(1, 0, 0), 90)
    o.Placement = FreeCAD.Placement(FreeCAD.Vector(x * MM, y * MM, z * MM), rot)
    return o


def sphere(doc, name, r, x, y, z):
    o = doc.addObject("Part::Sphere", name)
    o.Radius = r * MM
    o.Placement = FreeCAD.Placement(FreeCAD.Vector(x * MM, y * MM, z * MM),
                                    FreeCAD.Rotation())
    return o


def main():
    doc = FreeCAD.newDocument("saschirob_skeleton")
    sheet = doc.addObject("Spreadsheet::Sheet", "params")
    for i, (k, v) in enumerate(sorted(D.items()), start=1):
        sheet.set(f"A{i}", k)
        sheet.set(f"B{i}", str(v))

    b = {k: D[k] for k in ("base_lx", "base_ly", "base_lz", "base_cz", "base_bx")}
    box(doc, "base", b["base_lx"], b["base_ly"], b["base_lz"],
        b["base_bx"] - b["base_lx"] / 2, -b["base_ly"] / 2, b["base_cz"] - b["base_lz"] / 2)
    for s, tag in ((1, "L"), (-1, "R")):
        cylinder(doc, f"wheel_{tag}", D["wheel_r"], D["wheel_w"],
                 D["wheel_x"], s * D["wheel_y"] - D["wheel_w"] / 2, D["wheel_r"], axis="y")
    for i, (cx, cy) in enumerate(((D["caster_xf"], D["caster_y"]),
                                 (D["caster_xf"], -D["caster_y"]),
                                 (D["caster_xr"], D["caster_y"]),
                                 (D["caster_xr"], -D["caster_y"]))):
        sphere(doc, f"caster_{i}", D["caster_r"], cx, cy, D["caster_r"])

    box(doc, "column_stage1", D["col1_s"], D["col1_s"], D["col1_h"],
        -D["col1_s"] / 2, -D["col1_s"] / 2, D["col1_base"])
    box(doc, "column_stage2", D["col2_s"], D["col2_s"], D["col2_h"],
        -D["col2_s"] / 2, -D["col2_s"] / 2, D["col2_base"])
    box(doc, "column_stage3", D["col3_s"], D["col3_s"], D["col3_h"],
        -D["col3_s"] / 2, -D["col3_s"] / 2, D["col3_base"])

    col3top = D["col3_base"] + D["col3_h"]
    box(doc, "head", D["head_lx"], D["head_ly"], D["head_lz"],
        -D["head_lx"] / 2, -D["head_ly"] / 2, col3top)
    box(doc, "screen", 0.01, 0.16, 0.10, D["head_lx"] / 2, -0.08,
        col3top + 0.06)
    cylinder(doc, "lidar", D["lidar_r"], D["lidar_h"], 0, 0,
             col3top + D["head_lz"])

    for s, tag in ((1, "left"), (-1, "right")):
        sy = s * D["shoulder_y"]
        sz = col3top + D["shoulder_dz"]
        box(doc, f"{tag}_mount", 0.07, 0.07, 0.10,
            -0.035, sy - 0.035, sz - 0.05)
        z = sz
        for nm, ln in (("upper", D["arm_upper"]), ("fore", D["arm_fore"]),
                       ("wrist_stub", 0.06)):
            box(doc, f"{tag}_{nm}", 0.07, 0.07, ln,
                -0.035, sy - 0.035, z - ln)
            z -= ln
        box(doc, f"{tag}_palm", 0.05, 0.10, 0.03,
            -0.025, sy - 0.05, z - 0.03)
        for fs, fn in ((1, "l"), (-1, "r")):
            box(doc, f"{tag}_finger_{fn}", 0.02, 0.02, D["finger_l"],
                -0.01, sy + fs * D["stroke"] - 0.01, z - 0.03 - D["finger_l"])

    doc.recompute()
    doc.saveAs(OUT)
    print(f"saved {OUT} with {len(doc.Objects)} objects")


main()
