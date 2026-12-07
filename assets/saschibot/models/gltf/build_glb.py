#!/usr/bin/env python3
"""saschirob v0 GLB handoff for Resonite / Overte (Vircadia) dojo import.

Usage:  python build_glb.py [--check]
Writes: saschirob.glb (next to this file). Stdlib only (struct, json, math).

v0 honesty: unit-box + 8-seg-cylinder meshes instanced per link, zero-pose
(arms down, lift stowed), dock station included. No rig, no animations.
Resonite and Overte both import .glb; drag it into a world and stand next to it.
"""
import json
import math
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "saschirob.glb")

# Rest-pose node transforms, mirroring generate_models.py DIMS (meters).
# Authored Z-up here, converted to Y-up glTF on write: file translation is
# (x, z, -y) and file scale is (sx, sz, sy) - a -90deg X rotation (det +1).
# Every target environ (Blender, Godot, Unity/VRChat, Resonite, Overte) is
# Y-up, so the file meets them all upright. Wheel quats are unnecessary: with
# no rotation the unit cylinder's file-Z axis already lands lateral.
# (node, mesh, scale_xyz_mine, translate_xyz_mine, quat_or_None, material)
NODES = [
    ("base", "box", (0.68, 0.54, 0.10), (0.05, 0, 0.105), None, "chassis"),
    ("base_top_deck", "box", (0.66, 0.52, 0.025), (0.05, 0, 0.155), None, "plastic"),
    ("column_pedestal", "box", (0.28, 0.28, 0.04), (0.0, 0, 0.175), None, "metal"),
    ("wheel_L", "wheel", (0.20, 0.055, 0.20), (0.22, 0.298, 0.100), None, "rubber"),
    ("wheel_R", "wheel", (0.20, 0.055, 0.20), (0.22, -0.298, 0.100), None, "rubber"),
    ("caster_L", "box", (0.08, 0.08, 0.08), (-0.245, 0.220, 0.04), None, "rubber"),
    ("caster_R", "box", (0.08, 0.08, 0.08), (-0.245, -0.220, 0.04), None, "rubber"),
    ("horn_L", "box", (0.06, 0.035, 0.04), (0.355, 0.220, 0.045), None, "chassis"),
    ("horn_R", "box", (0.06, 0.035, 0.04), (0.355, -0.220, 0.045), None, "chassis"),
    ("column_stage1", "box", (0.16, 0.16, 0.56), (0, 0, 0.440), None, "metal"),
    ("column_stage2", "box", (0.125, 0.125, 0.56), (0, 0, 0.560), None, "metal"),
    ("column_stage3", "box", (0.10, 0.10, 0.56), (0, 0, 0.660), None, "metal"),
    ("torso_shoulder_bar", "box", (0.11, 0.50, 0.07), (0, 0, 0.900), None, "plastic"),
    ("head", "box", (0.13, 0.21, 0.15), (0, 0, 1.045), None, "plastic"),
    ("screen", "box", (0.012, 0.175, 0.105), (0.064, 0, 1.045), None, "visor"),
    ("eye_L", "box", (0.014, 0.028, 0.042), (0.066, 0.042, 1.053), None, "screen"),
    ("eye_R", "box", (0.014, 0.028, 0.042), (0.066, -0.042, 1.053), None, "screen"),
    ("lidar", "cyl", (0.07, 0.07, 0.05), (0, 0, 1.150), None, "metal"),
]
for side, tag, sy in ((1, "left", 0.22), (-1, "right", -0.22)):
    sz = 0.900
    NODES.append((f"{tag}_mount", "box", (0.07, 0.07, 0.10), (0, sy, sz - 0.02), None, "plastic"))
    z = sz
    for nm, ln in (("upper", 0.25), ("fore", 0.24), ("wrist_stub", 0.06)):
        NODES.append((f"{tag}_{nm}", "box", (0.07, 0.07, ln), (0, sy, z - ln / 2), None, "plastic"))
        z -= ln
    NODES.append((f"{tag}_palm", "box", (0.05, 0.10, 0.03), (0, sy, z - 0.015), None, "metal"))
# (fingers + dock appended in build() below)

MATERIALS = {
    "plastic": [0.85, 0.88, 0.92, 1.0],
    "chassis": [0.16, 0.18, 0.22, 1.0],
    "metal": [0.55, 0.60, 0.68, 1.0],
    "rubber": [0.08, 0.08, 0.10, 1.0],
    "visor": [0.04, 0.06, 0.10, 1.0],
    "screen": [0.05, 0.82, 0.98, 1.0],
}


def box_mesh():
    v, n, idx = [], [], []
    faces = [
        ((0, 0, 1), [(-.5, -.5, .5), (.5, -.5, .5), (.5, .5, .5), (-.5, .5, .5)]),
        ((0, 0, -1), [(-.5, -.5, -.5), (-.5, .5, -.5), (.5, .5, -.5), (.5, -.5, -.5)]),
        ((0, 1, 0), [(-.5, .5, -.5), (-.5, .5, .5), (.5, .5, .5), (.5, .5, -.5)]),
        ((0, -1, 0), [(-.5, -.5, -.5), (.5, -.5, -.5), (.5, -.5, .5), (-.5, -.5, .5)]),
        ((1, 0, 0), [(.5, -.5, -.5), (.5, .5, -.5), (.5, .5, .5), (.5, -.5, .5)]),
        ((-1, 0, 0), [(-.5, -.5, -.5), (-.5, -.5, .5), (-.5, .5, .5), (-.5, .5, -.5)]),
    ]
    for normal, quad in faces:
        base = len(v)
        v.extend(quad)
        n.extend([normal] * 4)
        idx.extend([base, base + 1, base + 2, base, base + 2, base + 3])
    return v, n, idx


def cylinder_mesh(seg=8):
    v, n, idx = [], [], []
    for i in range(seg):
        a = 2 * math.pi * i / seg
        x, y = 0.5 * math.cos(a), 0.5 * math.sin(a)
        v += [(x, y, -0.5), (x, y, 0.5)]
        n += [(math.cos(a), math.sin(a), 0.0)] * 2
    for i in range(seg):
        b = (2 * i, 2 * i + 1, 2 * ((i + 1) % seg), 2 * ((i + 1) % seg) + 1)
        idx.extend([b[0], b[2], b[1], b[1], b[2], b[3]])
    for cap_z, nz in ((-0.5, (0, 0, -1)), (0.5, (0, 0, 1))):
        base = len(v)
        v.append((0, 0, cap_z))
        n.append(nz)
        for i in range(seg):
            a = 2 * math.pi * i / seg
            na = 2 * math.pi * (i + 1) / seg
            v.append((0.5 * math.cos(a), 0.5 * math.sin(a), cap_z))
            n.append(nz)
        for i in range(seg):
            if nz[2] > 0:
                idx.extend([base, base + 1 + i, base + 1 + (i + 1) % seg])
            else:
                idx.extend([base, base + 1 + (i + 1) % seg, base + 1 + i])
    return v, n, idx


def build():
    # finish node list: fingers (zero pose, mid-stroke) + dock station
    nodes = list(NODES)
    for side, tag, sy in ((1, "left", 0.22), (-1, "right", -0.22)):
        zf = 0.900 - 0.25 - 0.24 - 0.06
        for fs, fn in ((1, "l"), (-1, "r")):
            nodes.append((f"{tag}_finger_{fn}", "box", (0.02, 0.02, 0.10),
                          (0, sy + fs * 0.042, zf - 0.03 - 0.05), None, "plastic"))
    nodes.append(("dock_pad", "box", (0.60, 0.60, 0.02), (-0.85, 0, 0.01), None, "rubber"))
    nodes.append(("dock_pylon", "box", (0.10, 0.50, 0.50), (-1.12, 0, 0.25), None, "metal"))
    nodes.append(("dock_tag", "box", (0.005, 0.16, 0.16), (-1.065, 0, 0.30), None, "screen"))

    # wheel_mesh has its cylinder axis along glTF Z (robot lateral Y), while cyl has axis along glTF Y (robot vertical Z)
    wv, wn, wi = cylinder_mesh(seg=16)
    cv = [(x, z, -y) for (x, y, z) in wv]
    cn = [(x, z, -y) for (x, y, z) in wn]
    meshes = {"box": box_mesh(), "cyl": (cv, cn, wi), "wheel": (wv, wn, wi)}
    blob = bytearray()
    views, accs = [], []

    def push(data_fmt, values):
        off = len(blob)
        blob.extend(struct.pack(f"<{len(values)}{data_fmt}", *values))
        while len(blob) % 4:
            blob.append(0)
        return off, len(blob) - off

    mesh_defs = []
    mat_names = list(MATERIALS)
    gltf = {
        "asset": {"version": "2.0", "generator": "saschirob build_glb.py (v0 skeleton)"},
        "materials": [{"name": m, "pbrMetallicRoughness": {"baseColorFactor": MATERIALS[m],
                      "metallicFactor": 0.0, "roughnessFactor": 0.9}} for m in mat_names],
        "meshes": mesh_defs,
        "nodes": [],
        "scenes": [{"nodes": list(range(len(nodes)))}],
    }
    # Size is BAKED into each node's own vertices; nodes carry translation only.
    # Non-uniform node `scale` is legal glTF but OCCT-based viewers (Mayo,
    # FreeCAD import, CAD Assistant) cannot represent it in gp_Trsf and drop
    # it, collapsing every part to a 1 m unit block. Baked geometry is the
    # portable form every importer agrees on.
    for name, mesh, scale, trans, quat, mat in nodes:
        verts, norms, tris = meshes[mesh]
        sx, sy, sz = scale[0], scale[2], scale[1]          # Z-up dims -> Y-up file axes
        pos = [(x * sx, y * sy, z * sz) for (x, y, z) in verts]
        nrm = []
        for (nx, ny, nz) in norms:                          # inverse-transpose for normals
            tx, ty, tz = nx / sx, ny / sy, nz / sz
            ln = math.sqrt(tx * tx + ty * ty + tz * tz) or 1.0
            nrm.append((tx / ln, ty / ln, tz / ln))
        o_v, l_v = push("f", [c for p in pos for c in p])
        o_n, l_n = push("f", [c for p in nrm for c in p])
        o_i, l_i = push("H", tris)
        v_view = len(views)
        views += [
            {"buffer": 0, "byteOffset": o_v, "byteLength": l_v, "target": 34962},
            {"buffer": 0, "byteOffset": o_n, "byteLength": l_n, "target": 34962},
            {"buffer": 0, "byteOffset": o_i, "byteLength": l_i, "target": 34963},
        ]
        a_base = len(accs)
        accs += [
            {"bufferView": v_view, "componentType": 5126, "count": len(pos), "type": "VEC3",
             "max": [max(p[k] for p in pos) for k in range(3)],
             "min": [min(p[k] for p in pos) for k in range(3)]},
            {"bufferView": v_view + 1, "componentType": 5126, "count": len(nrm), "type": "VEC3"},
            {"bufferView": v_view + 2, "componentType": 5123, "count": len(tris), "type": "SCALAR"},
        ]
        mesh_idx = len(mesh_defs)
        mesh_defs.append({"name": name, "primitives": [{
            "attributes": {"POSITION": a_base, "NORMAL": a_base + 1},
            "indices": a_base + 2, "material": mat_names.index(mat)}]})
        node = {"name": name, "mesh": mesh_idx,
                "translation": [trans[0], trans[2], -trans[1]]}
        if quat:
            node["rotation"] = list(quat)
        gltf["nodes"].append(node)
    gltf.update({"buffers": [{"byteLength": len(blob)}],
                 "bufferViews": views, "accessors": accs})
    js = json.dumps(gltf, separators=(",", ":")).encode()
    while len(js) % 4:
        js += b" "
    total = 12 + 8 + len(js) + 8 + len(blob)
    out = struct.pack("<III", 0x46546C67, 2, total)
    out += struct.pack("<II", len(js), 0x4E4F534A) + js
    out += struct.pack("<II", len(blob), 0x004E4942) + bytes(blob)
    with open(OUT, "wb") as f:
        f.write(out)
    print(f"wrote {OUT} ({len(out)} bytes, {len(nodes)} nodes)")


def check():
    with open(OUT, "rb") as f:
        data = f.read()
    magic, ver, total = struct.unpack("<III", data[:12])
    assert magic == 0x46546C67 and ver == 2 and total == len(data), "bad GLB header"
    jlen, jtype = struct.unpack("<II", data[12:20])
    assert jtype == 0x4E4F534A, "bad JSON chunk"
    gltf = json.loads(data[20:20 + jlen])
    assert len(gltf["nodes"]) == len(gltf["scenes"][0]["nodes"]), "scene/node mismatch"
    names = [n["name"] for n in gltf["nodes"]]
    assert "dock_pylon" in names and "left_finger_l" in names, "missing expected nodes"
    bad = [n["name"] for n in gltf["nodes"]
           if not (0 <= n.get("mesh", -1) < len(gltf["meshes"]))]
    assert not bad, f"nodes with out-of-range mesh index: {bad}"
    # Regression guard: OCCT viewers (Mayo) drop non-uniform node scale.
    scaled = [n["name"] for n in gltf["nodes"] if "scale" in n or "matrix" in n]
    assert not scaled, f"nodes must not carry scale/matrix (bake into vertices): {scaled}"
    print(f"GLB check PASS: {len(names)} nodes, {len(gltf['meshes'])} meshes, "
          f"{len(gltf['materials'])} materials")


if __name__ == "__main__":
    if "--check" in sys.argv and os.path.exists(OUT):
        check()
    else:
        build()
        check()
