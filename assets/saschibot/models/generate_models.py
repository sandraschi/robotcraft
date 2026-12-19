#!/usr/bin/env python3
"""saschirob v0 skeleton generator: ONE dims dict -> URDF + MJCF (never hand-edit outputs).

Usage:  python generate_models.py
Writes: ../saschirob.urdf, ../../../simulation/saschibot/mujoco/saschirob{,_exceed}.xml
v0 honesty: primitive geoms only (boxes/cylinders/spheres), static base weld,
no ros2_control, no meshes. Matches DIY_A3_EQUIVALENT.md dims; detailed shells
and live-verified inertias are Tier 2b bench work.
"""
import os
import sys
import xml.etree.ElementTree as ET
from xml.dom import minidom

HERE = os.path.dirname(os.path.abspath(__file__))

# ---------------------------------------------------------------- single source
D = {
    "base": {"lx": 0.68, "ly": 0.54, "lz": 0.10, "cz": 0.105, "bx": 0.05},
    "wheel": {"r": 0.100, "w": 0.055, "y": 0.305, "x": 0.22},
    "caster": {"r": 0.040, "x_front": 0.355, "x_rear": -0.245, "y": 0.220},
    "col1": {"s": 0.16, "h": 0.56, "base": 0.16},       # fixed stage (nested telescoping overlap)
    "col2": {"s": 0.125, "h": 0.56, "base0": 0.28, "travel": 0.35},  # 0.5x mimic
    "col3": {"s": 0.10, "h": 0.56, "base0": 0.38, "travel": 0.70},  # main lift (stowed top = 0.94 m)
    "shoulder": {"y": 0.22, "dz": -0.04},               # upper chest below head
    "arm": {"upper": 0.25, "fore": 0.24, "wrist": 0.06},
    "gripper": {"palm": 0.06, "finger_l": 0.10, "stroke": 0.042},
    "head": {"lx": 0.13, "ly": 0.21, "lz": 0.15},
    "lidar": {"r": 0.035, "h": 0.05},
    # Dock station (the not-in-A3 part): floor pad + back pylon with charge
    # contacts at base-rear height + AprilTag plate. Passive in v0; the robot
    # drives to it in a later phase, not this file.
    "dock": {"pad": 0.60, "pad_h": 0.02, "x": -0.85,
             "pylon_w": 0.10, "pylon_d": 0.50, "pylon_h": 0.50, "x_pylon": -1.12,
             "tag": 0.16, "tag_z": 0.30},
}
COL3_TOP0 = D["col3"]["base0"] + D["col3"]["h"]   # stowed column top
SHOULDER_Z0 = COL3_TOP0 + D["shoulder"]["dz"]     # stowed shoulder height


def prettify(root):
    rough = ET.tostring(root, encoding="unicode")
    return minidom.parseString(rough).toprettyxml(indent="  ")


def arm_joints(side):
    """6R chain definition shared by URDF and MJCF writers."""
    s = side  # +1 left (y+), -1 right
    return [
        ("shoulder_pan", "z", (-2.6, 2.6)),
        ("shoulder_lift", "y", (-1.5, 1.5)),
        ("elbow", "y", (-2.2, 2.2)),
        ("wrist_pitch", "y", (-1.5, 1.5)),
        ("wrist_roll", "x", (-1.5, 1.5)),
        ("flange", "z", (-1.5, 1.5)),
    ], s


# -------------------------------------------------------------------- URDF
def build_urdf():
    robot = ET.Element("robot", name="saschirob")
    mat = {
        "plastic": "0.84 0.86 0.90 1.0",
        "chassis": "0.18 0.20 0.25 1.0",
        "metal": "0.60 0.65 0.72 1.0",
        "rubber": "0.09 0.09 0.11 1.0",
        "visor": "0.05 0.07 0.11 1.0",
        "screen": "0.08 0.75 0.96 1.0",
    }
    for name, rgba in mat.items():
        ET.SubElement(ET.SubElement(robot, "material", name=name), "color", rgba=rgba)

    def link(name, geoms, mass=None, idims=None):
        ln = ET.SubElement(robot, "link", name=name)
        if mass is not None and idims is not None:
            # Box-approximation inertias (documented estimates - real CAD + scale
            # measurements replace these before any torque-critical sim).
            dx, dy, dz = idims
            ix = mass / 12.0 * (dy * dy + dz * dz)
            iy = mass / 12.0 * (dx * dx + dz * dz)
            iz = mass / 12.0 * (dx * dx + dy * dy)
            ine = ET.SubElement(ln, "inertial")
            ET.SubElement(ine, "origin", xyz="0 0 0")
            ET.SubElement(ine, "mass", value=f"{mass:.4f}")
            ET.SubElement(ine, "inertia", ixx=f"{ix:.6f}", ixy="0", ixz="0",
                          iyy=f"{iy:.6f}", iyz="0", izz=f"{iz:.6f}")
        for gtype, size, xyz, material in geoms:
            for tag in ("visual", "collision"):
                e = ET.SubElement(ln, tag)
                orig_attrs = {"xyz": " ".join(f"{v:.4f}" for v in xyz)}
                if gtype == "cylinder" and name.startswith("wheel_"):
                    orig_attrs["rpy"] = "1.5708 0 0"
                ET.SubElement(e, "origin", **orig_attrs)
                geo = ET.SubElement(e, "geometry")
                if gtype == "box":
                    ET.SubElement(geo, "box", size=" ".join(f"{v:.4f}" for v in size))
                elif gtype == "cylinder":
                    ET.SubElement(geo, "cylinder", radius=f"{size[0]:.4f}", length=f"{size[1]:.4f}")
                elif gtype == "sphere":
                    ET.SubElement(geo, "sphere", radius=f"{size[0]:.4f}")
                if tag == "visual":
                    ET.SubElement(e, "material", name=material)
        return ln

    def joint(name, jtype, parent, child, xyz, axis, lo=None, hi=None, mimic=None):
        jn = ET.SubElement(robot, "joint", name=name, type=jtype)
        ET.SubElement(jn, "parent", link=parent)
        ET.SubElement(jn, "child", link=child)
        ET.SubElement(jn, "origin", xyz=" ".join(f"{v:.4f}" for v in xyz))
        if axis:
            ET.SubElement(jn, "axis", xyz=axis)
        if lo is not None:
            ET.SubElement(jn, "limit", lower=f"{lo}", upper=f"{hi}",
                          effort="100", velocity="2.0")
        if mimic:
            ET.SubElement(jn, "mimic", joint=mimic[0], multiplier=f"{mimic[1]}")
        return jn

    b = D["base"]
    bx = b.get("bx", 0.0)
    c = D["caster"]
    cy_val = c["y"]
    caster_corners = (
        (c["x_front"], cy_val),
        (c["x_front"], -cy_val),
        (c["x_rear"], cy_val),
        (c["x_rear"], -cy_val),
    )
    base_geoms = [
        ("box", (b["lx"], b["ly"], b["lz"]), (bx, 0, b["cz"]), "chassis"),
        ("box", (b["lx"] - 0.03, b["ly"] - 0.02, 0.032), (bx, 0, b["cz"] + b["lz"] / 2 + 0.016), "plastic"),
        ("box", (0.26, b["ly"] + 0.07, 0.028), (D["wheel"]["x"], 0, b["cz"] + b["lz"] / 2 + 0.006), "metal"),
        ("box", (0.28, 0.28, 0.040), (0, 0, b["cz"] + b["lz"] / 2 + 0.036), "metal"),
        ("box", (0.024, b["ly"] - 0.06, 0.034), (bx + b["lx"] / 2 + 0.010, 0, b["cz"] - 0.01), "metal"),
        ("box", (0.024, b["ly"] - 0.06, 0.034), (bx - b["lx"] / 2 - 0.010, 0, b["cz"] - 0.01), "metal"),
        ("cylinder", (0.046, 0.018), (bx + b["lx"] / 2 - 0.075, 0, b["cz"] + b["lz"] / 2 + 0.040), "chassis"),
        ("cylinder", (0.038, 0.048), (bx + b["lx"] / 2 - 0.075, 0, b["cz"] + b["lz"] / 2 + 0.062), "screen"),
    ]
    for cx, cy in caster_corners:
        base_geoms.append(("cylinder", (0.030, 0.050), (cx, cy, c["r"] + 0.024), "metal"))
    link("base_link", base_geoms, 24.0, (b["lx"], b["ly"], b["lz"]))
    w = D["wheel"]
    for side, nm in ((1, "L"), (-1, "R")):
        link(f"wheel_{nm}", [
            ("cylinder", (w["r"], w["w"]), (0, 0, 0), "rubber"),
            ("cylinder", (w["r"] * 0.58, w["w"] + 0.006), (0, 0, 0), "metal"),
        ], 1.4, (2 * w["r"], w["w"], 2 * w["r"]))
        joint(f"wheel_{nm}_spin", "continuous", "base_link", f"wheel_{nm}",
              (w["x"], side * w["y"], w["r"]), "0 1 0")
    for i, (cx, cy) in enumerate(caster_corners):
        link(f"caster_{i}", [("sphere", (c["r"],), (0, 0, 0), "rubber")],
             0.35, (2 * c["r"], 2 * c["r"], 2 * c["r"]))
        joint(f"caster_{i}_fixed", "fixed", "base_link", f"caster_{i}",
              (cx, cy, c["r"]), None)
    c1 = D["col1"]
    link("column_stage1", [("box", (c1["s"], c1["s"], c1["h"]),
                                     (0, 0, c1["base"] + c1["h"] / 2), "metal")],
         3.0, (c1["s"], c1["s"], c1["h"]))
    joint("column_stage1_fixed", "fixed", "base_link", "column_stage1", (0, 0, 0), None)
    c2 = D["col2"]
    link("column_stage2", [("box", (c2["s"], c2["s"], c2["h"]), (0, 0, c2["h"] / 2), "metal")],
         2.0, (c2["s"], c2["s"], c2["h"]))
    joint("lift_stage2", "prismatic", "column_stage1", "column_stage2",
          (0, 0, c2["base0"]), "0 0 1", 0.0, c2["travel"])
    c3 = D["col3"]
    sh_y = D["shoulder"]["y"]
    sh_z = c3["h"] + D["shoulder"]["dz"]
    link("column_stage3", [
        ("box", (c3["s"], c3["s"], c3["h"]), (0, 0, c3["h"] / 2), "metal"),
        ("box", (0.11, 2 * sh_y, 0.07), (0, 0, sh_z), "metal"),
    ], 1.5, (c3["s"], c3["s"], c3["h"]))
    joint("lift_stage3", "prismatic", "column_stage1", "column_stage3",
          (0, 0, c3["base0"]), "0 0 1", 0.0, c3["travel"],
          mimic=("lift_stage2", 2.0))
    # NOTE: URDF mimic here expresses stage3 = 2x stage2 (= stage2 is 0.5x of
    # stage3, matching the measured 0.5x middle-stage ratio). Controllers must
    # command stage3 only; stage2 follows.
    h = D["head"]
    link("head", [
        ("box", (0.07, 0.08, 0.04), (0, 0, 0.02), "chassis"),
        ("box", (h["lx"], h["ly"], h["lz"]), (0, 0, 0.04 + h["lz"] / 2), "plastic"),
        ("box", (0.010, 0.175, 0.095), (h["lx"] / 2 - 0.001, 0, 0.04 + h["lz"] / 2), "visor"),
        ("box", (0.008, 0.028, 0.044), (h["lx"] / 2 + 0.003, 0.042, 0.122), "screen"),
        ("box", (0.008, 0.028, 0.044), (h["lx"] / 2 + 0.003, -0.042, 0.122), "screen"),
        ("box", (0.008, 0.048, 0.009), (h["lx"] / 2 + 0.003, 0, 0.082), "screen"),
        ("box", (0.055, 0.018, 0.065), (0, h["ly"] / 2 + 0.005, 0.04 + h["lz"] / 2), "metal"),
        ("box", (0.055, 0.018, 0.065), (0, -h["ly"] / 2 - 0.005, 0.04 + h["lz"] / 2), "metal"),
        ("box", (0.14, 0.18, 0.018), (0.010, 0, 0.04 + h["lz"] + 0.009), "metal"),
    ], 1.2, (h["lx"], h["ly"], h["lz"]))
    joint("head_fixed", "fixed", "column_stage3", "head",
          (0, 0, c3["h"]), None)
    ld = D["lidar"]
    link("lidar", [(("cylinder"), (ld["r"], ld["h"]), (0, 0, 0), "plastic")],
         0.19, (2 * ld["r"], 2 * ld["r"], ld["h"]))
    joint("lidar_fixed", "fixed", "head", "lidar", (0, 0, 0.058 + h["lz"] + ld["h"] / 2), None)

    a = D["arm"]
    g = D["gripper"]
    lengths = [0.0, a["upper"], a["fore"], a["wrist"], 0.0, 0.0]
    for side, tag in ((1, "left"), (-1, "right")):
        parent = "column_stage3"
        px, py, pz = 0.0, side * D["shoulder"]["y"], c3["h"] + D["shoulder"]["dz"]
        for i, (jn, ax, (lo, hi)) in enumerate(arm_joints(side)[0]):
            lname = f"{tag}_{jn}_link"
            drop = lengths[i]
            seg = max(drop, 0.05)
            shape = ("box", (0.07, 0.07, seg), (0, 0, -seg / 2), "plastic")
            link(lname, [shape], 0.6, (0.07, 0.07, seg))
            joint(f"{tag}_{jn}", "revolute", parent, lname,
                  (px, py, pz) if i == 0 else (0, 0, -lengths[i - 1] if i > 0 else 0),
                  {"x": "1 0 0", "y": "0 1 0", "z": "0 0 1"}[ax], lo, hi)
            parent, (px, py, pz) = lname, (0, 0, 0)
        # gripper: palm + 2 prismatic fingers closing along local y
        link(f"{tag}_palm", [("box", (0.05, 0.10, 0.03), (0, 0, -0.015), "metal")],
             0.2, (0.05, 0.10, 0.03))
        joint(f"{tag}_palm_fixed", "fixed", parent, f"{tag}_palm",
              (0, 0, -a["wrist"]), None)
        for fside, fn in ((1, "l"), (-1, "r")):
            link(f"{tag}_finger_{fn}",
                 [("box", (0.02, 0.02, g["finger_l"]), (0, 0, -g["finger_l"] / 2), "plastic")],
                 0.08, (0.02, 0.02, g["finger_l"]))
            joint(f"{tag}_finger_{fn}", "prismatic", f"{tag}_palm", f"{tag}_finger_{fn}",
                  (0, fside * g["stroke"], -0.03),
                  f"0 {-fside} 0", 0.0, g["stroke"])
    return prettify(robot)


# -------------------------------------------------------------------- MJCF
# Variant scaling: match = build-as-spec'd; exceed = QDD-class muscle
# (higher gains, heavier links for bigger servos). Dims never change.
VARIANTS = {
    "match": {"suffix": "", "kp_arm": 100, "kp_lift": 2000, "mass_mul": 1.0},
    "exceed": {"suffix": "_exceed", "kp_arm": 400, "kp_lift": 6000, "mass_mul": 1.5},
}


def build_mjcf(variant="match"):
    ex = VARIANTS[variant]
    mm = ex["mass_mul"]
    m = ET.Element("mujoco", model="saschirob")
    ET.SubElement(m, "compiler", angle="radian")
    ET.SubElement(m, "option", timestep="0.002", gravity="0 0 -9.81")
    default = ET.SubElement(m, "default")
    ET.SubElement(default, "joint", damping="2.0")
    ET.SubElement(default, "geom", contype="1", conaffinity="1", friction="0.8 0.1 0.1")
    ET.SubElement(default, "position", kp="100")
    vis = ET.SubElement(m, "visual")
    ET.SubElement(vis, "headlight", ambient="0.35 0.38 0.42",
                  diffuse="0.50 0.52 0.56", specular="0.25 0.25 0.30")
    ET.SubElement(vis, "rgba", haze="0.14 0.17 0.22 1")
    ET.SubElement(vis, "global", offwidth="1280", offheight="720")
    asset = ET.SubElement(m, "asset")
    ET.SubElement(asset, "texture", name="skybox", type="skybox", builtin="gradient",
                  rgb1="0.18 0.22 0.30", rgb2="0.06 0.08 0.12", width="512", height="512")
    ET.SubElement(asset, "texture", name="grid_tex", type="2d", builtin="checker",
                  rgb1="0.15 0.18 0.22", rgb2="0.20 0.24 0.29", width="512", height="512",
                  mark="edge", markrgb="0.28 0.33 0.40")
    ET.SubElement(asset, "material", name="floor_grid", texture="grid_tex",
                  texrepeat="4 4", texuniform="true", reflectance="0.10")
    for name, rgba, spec, shin, emi in (
        ("plastic", "0.84 0.86 0.90 1", "0.4", "0.4", "0.0"),
        ("chassis", "0.18 0.20 0.25 1", "0.3", "0.3", "0.0"),
        ("metal", "0.60 0.65 0.72 1", "0.7", "0.6", "0.0"),
        ("rubber", "0.09 0.09 0.11 1", "0.1", "0.1", "0.0"),
        ("visor", "0.05 0.07 0.11 1", "0.7", "0.8", "0.02"),
        ("screen", "0.08 0.75 0.96 1", "0.5", "0.8", "0.35"),
    ):
        ET.SubElement(asset, "material", name=name, rgba=rgba,
                      specular=spec, shininess=shin, emission=emi)
    wb = ET.SubElement(m, "worldbody")
    ET.SubElement(wb, "light", name="key_light", directional="true",
                  diffuse="0.85 0.85 0.82", specular="0.35 0.35 0.35",
                  pos="1.8 -1.6 2.6", dir="-0.55 0.50 -0.67", castshadow="true")
    ET.SubElement(wb, "light", name="fill_light", directional="true",
                  diffuse="0.45 0.48 0.55", specular="0.15 0.15 0.20",
                  pos="-1.5 -1.8 2.0", dir="0.45 0.55 -0.70", castshadow="false")
    ET.SubElement(wb, "light", name="rim_light", directional="true",
                  diffuse="0.50 0.52 0.58", specular="0.25 0.25 0.30",
                  pos="-1.6 1.8 2.4", dir="0.50 -0.55 -0.67", castshadow="false")
    ET.SubElement(wb, "geom", name="floor", type="plane", size="4 4 0.1",
                  material="floor_grid")

    # Dock station: static worldbody child (env, not robot - URDF stays robot-only).
    dk = D["dock"]
    dock = ET.SubElement(wb, "body", name="dock_station", pos="0 0 0")
    ET.SubElement(dock, "geom", type="box",
                  size=f"{dk['pad']/2:.4f} {dk['pad']/2:.4f} {dk['pad_h']/2:.4f}",
                  pos=f"{dk['x']:.4f} 0 {dk['pad_h']/2:.4f}",
                  material="rubber", mass="2")
    ET.SubElement(dock, "geom", type="box",
                  size=f"{dk['pylon_w']/2:.4f} {dk['pylon_d']/2:.4f} {dk['pylon_h']/2:.4f}",
                  pos=f"{dk['x_pylon']:.4f} 0 {dk['pylon_h']/2:.4f}",
                  material="metal", mass="3")
    ET.SubElement(dock, "geom", type="box",
                  size=f"0.0025 {dk['tag']/2:.4f} {dk['tag']/2:.4f}",
                  pos=f"{dk['x_pylon']+dk['pylon_w']/2+0.003:.4f} 0 {dk['tag_z']:.4f}",
                  material="screen", mass="0.01")
    ET.SubElement(dock, "site", name="dock_beacon", pos=f"{dk['x']:.4f} 0 0.05")
    ET.SubElement(dock, "site", name="dock_contacts",
                  pos=f"{dk['x_pylon']+dk['pylon_w']/2:.4f} 0 0.16")

    base = ET.SubElement(wb, "body", name="base", pos="0 0 0")
    ET.SubElement(base, "freejoint", name="base_free")
    b = D["base"]
    bx = b.get("bx", 0.0)
    ET.SubElement(base, "geom", type="box",
                  size=f"{b['lx']/2:.4f} {b['ly']/2:.4f} {b['lz']/2:.4f}",
                  pos=f"{bx:.4f} 0 {b['cz']:.4f}", material="chassis", mass="21.0")
    ET.SubElement(base, "geom", type="box",
                  size=f"{(b['lx']-0.03)/2:.4f} {(b['ly']-0.02)/2:.4f} 0.0160",
                  pos=f"{bx:.4f} 0 {b['cz']+b['lz']/2+0.016:.4f}", material="plastic",
                  contype="0", conaffinity="0", mass="1.2")
    ET.SubElement(base, "geom", type="box",
                  size=f"0.1300 {(b['ly']+0.07)/2:.4f} 0.0140",
                  pos=f"{D['wheel']['x']:.4f} 0 {b['cz']+b['lz']/2+0.006:.4f}", material="metal",
                  contype="0", conaffinity="0", mass="0.5")
    ET.SubElement(base, "geom", type="box",
                  size="0.1400 0.1400 0.0200",
                  pos=f"0 0 {b['cz']+b['lz']/2+0.036:.4f}", material="metal",
                  contype="0", conaffinity="0", mass="0.6")
    ET.SubElement(base, "geom", type="box",
                  size=f"0.0120 {(b['ly']-0.06)/2:.4f} 0.0170",
                  pos=f"{bx+b['lx']/2+0.010:.4f} 0 {b['cz']-0.01:.4f}", material="metal",
                  contype="0", conaffinity="0", mass="0.15")
    ET.SubElement(base, "geom", type="box",
                  size=f"0.0120 {(b['ly']-0.06)/2:.4f} 0.0170",
                  pos=f"{bx-b['lx']/2-0.010:.4f} 0 {b['cz']-0.01:.4f}", material="metal",
                  contype="0", conaffinity="0", mass="0.15")
    ET.SubElement(base, "geom", type="cylinder",
                  size="0.0460 0.0090",
                  pos=f"{bx+b['lx']/2-0.075:.4f} 0 {b['cz']+b['lz']/2+0.040:.4f}", material="chassis",
                  contype="0", conaffinity="0", mass="0.08")
    ET.SubElement(base, "geom", type="cylinder",
                  size="0.0380 0.0240",
                  pos=f"{bx+b['lx']/2-0.075:.4f} 0 {b['cz']+b['lz']/2+0.062:.4f}", material="screen",
                  contype="0", conaffinity="0", mass="0.22")
    w = D["wheel"]
    for side, nm in ((1, "L"), (-1, "R")):
        ET.SubElement(base, "geom", type="cylinder",
                      size=f"{w['r']:.4f} {w['w']/2:.4f}",
                      pos=f"{w['x']:.4f} {side*w['y']:.4f} {w['r']:.4f}",
                      quat="0.7071 0.7071 0 0", material="rubber", mass="1.0")
        ET.SubElement(base, "geom", type="cylinder",
                      size=f"{w['r']*0.58:.4f} {(w['w']+0.006)/2:.4f}",
                      pos=f"{w['x']:.4f} {side*w['y']:.4f} {w['r']:.4f}",
                      quat="0.7071 0.7071 0 0", material="metal",
                      contype="0", conaffinity="0", mass="0.4")
    c = D["caster"]
    cy_val = c["y"]
    caster_corners = (
        (c["x_front"], cy_val),
        (c["x_front"], -cy_val),
        (c["x_rear"], cy_val),
        (c["x_rear"], -cy_val),
    )
    for i, (cx, cy) in enumerate(caster_corners):
        ET.SubElement(base, "geom", type="cylinder",
                      size="0.0300 0.0250",
                      pos=f"{cx:.4f} {cy:.4f} {c['r']+0.024:.4f}", material="metal",
                      contype="0", conaffinity="0", mass="0.12")
        ET.SubElement(base, "geom", type="sphere", size=f"{c['r']:.4f}",
                      pos=f"{cx} {cy} {c['r']:.4f}", material="rubber", mass="0.25")
    ET.SubElement(base, "site", name="imu_site", pos=f"0 0 {b['cz']:.4f}")

    def box_geom(parent, name, sx, sy, sz, pos, material, mass):
        ET.SubElement(parent, "geom", type="box",
                      size=f"{sx/2:.4f} {sy/2:.4f} {sz/2:.4f}", pos=pos,
                      material=material, mass=f"{mass}")

    c1 = D["col1"]
    s1 = ET.SubElement(base, "body", name="column_stage1",
                       pos=f"0 0 {c1['base']:.4f}")
    box_geom(s1, None, c1["s"], c1["s"], c1["h"],
             f"0 0 {c1['h']/2:.4f}", "metal", 3.0)
    c2 = D["col2"]
    s2 = ET.SubElement(s1, "body", name="column_stage2",
                       pos=f"0 0 {c2['base0']-c1['base']:.4f}")
    ET.SubElement(s2, "joint", name="lift_stage2", type="slide", axis="0 0 1",
                  range=f"0 {c2['travel']}", damping="50")
    box_geom(s2, None, c2["s"], c2["s"], c2["h"],
             f"0 0 {c2['h']/2:.4f}", "metal", 2.0)
    c3 = D["col3"]
    s3 = ET.SubElement(s1, "body", name="column_stage3",
                       pos=f"0 0 {c3['base0']-c1['base']:.4f}")
    ET.SubElement(s3, "joint", name="lift_stage3", type="slide", axis="0 0 1",
                  range=f"0 {c3['travel']}", damping="50")
    box_geom(s3, None, c3["s"], c3["s"], c3["h"],
             f"0 0 {c3['h']/2:.4f}", "metal", 1.5)
    ET.SubElement(s3, "geom", type="box",
                  size=f"0.0550 {D['shoulder']['y']:.4f} 0.0350",
                  pos=f"0 0 {c3['h']+D['shoulder']['dz']:.4f}", material="metal",
                  contype="0", conaffinity="0", mass="0.2")
    ct = ET.SubElement(m, "contact")
    ET.SubElement(ct, "exclude", body1="column_stage1", body2="column_stage2")
    ET.SubElement(ct, "exclude", body1="column_stage1", body2="column_stage3")
    ET.SubElement(ct, "exclude", body1="column_stage2", body2="column_stage3")
    for tag in ("left", "right"):
        ET.SubElement(ct, "exclude", body1=f"{tag}_shoulder_pan", body2=f"{tag}_elbow")
        ET.SubElement(ct, "exclude", body1=f"{tag}_wrist_pitch", body2=f"{tag}_flange")
        ET.SubElement(ct, "exclude", body1=f"{tag}_wrist_roll", body2=f"{tag}_palm")
        ET.SubElement(ct, "exclude", body1=f"{tag}_flange", body2=f"{tag}_finger_l")
        ET.SubElement(ct, "exclude", body1=f"{tag}_flange", body2=f"{tag}_finger_r")
    eq = ET.SubElement(m, "equality")
    ET.SubElement(eq, "joint", joint1="lift_stage2", joint2="lift_stage3",
                  polycoef="0 0.5 0 0 0")

    h = D["head"]
    head = ET.SubElement(s3, "body", name="head", pos=f"0 0 {c3['h']:.4f}")
    ET.SubElement(head, "geom", type="box", size="0.0350 0.0400 0.0200",
                  pos="0 0 0.0200", material="chassis",
                  contype="0", conaffinity="0", mass="0.10")
    box_geom(head, None, h["lx"], h["ly"], h["lz"],
             f"0 0 {0.04+h['lz']/2:.4f}", "plastic", 0.95)
    ET.SubElement(head, "geom", type="box", size="0.0050 0.0875 0.0475",
                  pos=f"{h['lx']/2-0.001:.4f} 0 {0.04+h['lz']/2:.4f}",
                  material="visor", contype="0", conaffinity="0", mass="0.04")
    ET.SubElement(head, "geom", type="box", size="0.0040 0.0140 0.0220",
                  pos=f"{h['lx']/2+0.003:.4f} 0.0420 0.1220",
                  material="screen", contype="0", conaffinity="0", mass="0.01")
    ET.SubElement(head, "geom", type="box", size="0.0040 0.0140 0.0220",
                  pos=f"{h['lx']/2+0.003:.4f} -0.0420 0.1220",
                  material="screen", contype="0", conaffinity="0", mass="0.01")
    ET.SubElement(head, "geom", type="box", size="0.0040 0.0240 0.0045",
                  pos=f"{h['lx']/2+0.003:.4f} 0 0.0820",
                  material="screen", contype="0", conaffinity="0", mass="0.01")
    ET.SubElement(head, "geom", type="box", size="0.0275 0.0090 0.0325",
                  pos=f"0 {h['ly']/2+0.005:.4f} {0.04+h['lz']/2:.4f}",
                  material="metal", contype="0", conaffinity="0", mass="0.02")
    ET.SubElement(head, "geom", type="box", size="0.0275 0.0090 0.0325",
                  pos=f"0 {-h['ly']/2-0.005:.4f} {0.04+h['lz']/2:.4f}",
                  material="metal", contype="0", conaffinity="0", mass="0.02")
    ET.SubElement(head, "geom", type="box", size="0.0700 0.0900 0.0090",
                  pos=f"0.0100 0 {0.04+h['lz']+0.009:.4f}",
                  material="metal", contype="0", conaffinity="0", mass="0.04")
    ld = D["lidar"]
    ET.SubElement(head, "geom", type="cylinder",
                  size=f"{ld['r']:.4f} {ld['h']/2:.4f}",
                  pos=f"0 0 {0.058+h['lz']+ld['h']/2:.4f}", material="plastic", mass="0.19")
    ET.SubElement(head, "site", name="cam_head", pos="0.07 0 0.18")
    ET.SubElement(head, "site", name="cam_neck", pos="0.05 0 0.05")

    a = D["arm"]
    g = D["gripper"]
    lengths = [a["upper"], a["fore"], a["wrist"]]
    for side, tag in ((1, "left"), (-1, "right")):
        parent = s3
        pos = f"0 {side*D['shoulder']['y']:.4f} {c3['h']+D['shoulder']['dz']:.4f}"
        chain = [("shoulder_pan", "0 0 1", (-2.6, 2.6), 0.0, 0.06),
                 ("shoulder_lift", "0 1 0", (-1.5, 1.5), 0.0, lengths[0]),
                 ("elbow", "0 1 0", (-2.2, 2.2), lengths[0], lengths[1]),
                 ("wrist_pitch", "0 1 0", (-1.5, 1.5), lengths[1], lengths[2]),
                 ("wrist_roll", "1 0 0", (-1.5, 1.5), lengths[2], 0.05),
                 ("flange", "0 0 1", (-1.5, 1.5), 0.0, 0.05)]
        for i, (jn, axis, (lo, hi), drop, seg_len) in enumerate(chain):
            if i > 0:
                pos = f"0 0 {-drop:.4f}"
            body = ET.SubElement(parent, "body", name=f"{tag}_{jn}",
                                 pos=pos)
            ET.SubElement(body, "joint", name=f"{tag}_{jn}", type="hinge",
                          axis=axis, range=f"{lo} {hi}", damping="1.5")
            segsz = max(seg_len, 0.05)
            box_geom(body, None, 0.07, 0.07, segsz,
                     f"0 0 {-segsz/2:.4f}", "plastic", round(0.6 * mm, 3))
            parent = body
        palm = ET.SubElement(parent, "body", name=f"{tag}_palm",
                             pos=f"0 0 {-a['wrist']:.4f}")
        box_geom(palm, None, 0.05, 0.10, 0.03, "0 0 -0.015", "metal", round(0.2 * mm, 3))
        for fside, fn in ((1, "l"), (-1, "r")):
            fb = ET.SubElement(palm, "body", name=f"{tag}_finger_{fn}",
                               pos=f"0 {fside*g['stroke']:.4f} -0.03")
            ET.SubElement(fb, "joint", name=f"{tag}_finger_{fn}", type="slide",
                          axis=f"0 {-fside} 0", range=f"0 {g['stroke']}",
                          damping="5")
            box_geom(fb, None, 0.02, 0.02, g["finger_l"],
                     f"0 0 {-g['finger_l']/2:.4f}", "plastic", round(0.08 * mm, 3))
        ET.SubElement(parent, "site", name=f"cam_gripper_{tag}",
                      pos="0 0 -0.02")

    act = ET.SubElement(m, "actuator")
    for j in ("lift_stage2", "lift_stage3"):
        ET.SubElement(act, "position", name=f"m_{j}", joint=j, kp=f"{ex['kp_lift']}")
    for tag in ("left", "right"):
        for jn in ("shoulder_pan", "shoulder_lift", "elbow", "wrist_pitch",
                   "wrist_roll", "flange", "finger_l", "finger_r"):
            ET.SubElement(act, "position", name=f"m_{tag}_{jn}",
                          joint=f"{tag}_{jn}", kp=f"{ex['kp_arm']}")

    sens = ET.SubElement(m, "sensor")
    ET.SubElement(sens, "accelerometer", name="imu_accel", site="imu_site")
    ET.SubElement(sens, "gyro", name="imu_gyro", site="imu_site")
    ET.SubElement(sens, "framequat", name="imu_quat", objtype="site", objname="imu_site")
    ET.SubElement(sens, "jointpos", name="lift_stage3_pos", joint="lift_stage3")
    ET.SubElement(sens, "jointvel", name="lift_stage3_vel", joint="lift_stage3")
    ET.SubElement(sens, "actuatorfrc", name="lift_stage3_frc", actuator="m_lift_stage3")

    kf = ET.SubElement(m, "keyframe")
    nq = 7 + 1 + 1 + 6 * 2 + 2 * 2  # free(7) + lift2 + lift3 + arms + fingers
    stow = [0, 0, 0, 1, 0, 0, 0] + [0] * (nq - 7)
    ET.SubElement(kf, "key", name="stow", qpos=" ".join(f"{v:g}" for v in stow))
    # Forward-ready manipulation posture: TCP at x=+0.352 m in front of chest
    # (avoids the x=0 shoulder_pan singularity while keeping elbow comfortably bent)
    reach = ([0, 0, 0, 1, 0, 0, 0] + [0.175, 0.35]
             + [0, -0.35, -0.75, 0.35, 0, 0, 0.02, 0.02] * 2)
    # lift_stage2 = 0.5 * lift_stage3 per the equality constraint (measured
    # 0.5x middle-stage ratio), so the keyframe carries both consistently.
    ET.SubElement(kf, "key", name="reach_mid",
                  qpos=" ".join(f"{v:g}" for v in reach))
    return prettify(m)


def main():
    variant = "exceed" if "--variant" in sys.argv and "exceed" in sys.argv else "match"
    ex = VARIANTS[variant]
    urdf = build_urdf()
    mjcf = build_mjcf(variant)
    with open(os.path.join(HERE, "saschirob.urdf"), "w", encoding="utf-8", newline="\n") as f:
        f.write(urdf)
    mjdir = os.path.join(HERE, "..", "..", "..", "simulation", "saschibot", "mujoco")
    os.makedirs(mjdir, exist_ok=True)
    name = f"saschirob{ex['suffix']}.xml"
    with open(os.path.join(mjdir, name), "w", encoding="utf-8", newline="\n") as f:
        f.write(mjcf)
    print(f"wrote saschirob.urdf ({len(urdf)} chars)")
    print(f"wrote simulation/mujoco/{name} ({len(mjcf)} chars, variant={variant})")


if __name__ == "__main__":
    main()
