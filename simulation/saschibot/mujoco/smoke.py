#!/usr/bin/env python3
"""Headless P1 gate: MJCF loads, keyframes fit, 2s rollout stays finite.

Run:  <mujoco-mcp venv python> simulation/mujoco/smoke.py
No display needed. Exit 0 = skeleton is simulatable; nothing more is claimed.
"""
import os
import sys
import xml.etree.ElementTree as ET

HERE = os.path.dirname(os.path.abspath(__file__))
MJCF = os.path.join(HERE, "saschirob.xml")
URDF = os.path.join(HERE, "..", "..", "models", "saschirob.urdf")


def check_urdf():
    tree = ET.parse(URDF)
    root = tree.getroot()
    links = {l.get("name") for l in root.findall("link")}
    joints = root.findall("joint")
    bad = [j.get("name") for j in joints
           if j.find("parent").get("link") not in links
           or j.find("child").get("link") not in links]
    assert not bad, f"dangling joint refs: {bad}"
    # every link needs mass properties or Isaac/Gazebo importers complain
    thin = []
    for l in root.findall("link"):
        ine = l.find("inertial")
        if ine is None or ine.find("mass") is None:
            thin.append(l.get("name"))
    assert not thin, f"links without inertial/mass: {thin}"
    print(f"URDF ok: {len(links)} links, {len(joints)} joints, refs + inertias consistent")


def check_mjcf(path):
    import mujoco
    model = mujoco.MjModel.from_xml_path(path)
    data = mujoco.MjData(model)
    assert model.nq == 25, f"expected 25 qpos, got {model.nq}"
    assert model.nu == 18, f"expected 18 actuators, got {model.nu}"
    # keyframes must fit qpos exactly
    assert model.nkey == 2, f"expected 2 keyframes, got {model.nkey}"
    # settle at stow, then jump to reach_mid and roll 2s
    mujoco.mj_resetDataKeyframe(model, data, 0)
    mujoco.mj_forward(model, data)
    mujoco.mj_resetDataKeyframe(model, data, 1)
    for _ in range(1000):
        mujoco.mj_step(model, data)
    import math
    bad = [i for i in range(model.nq) if not math.isfinite(data.qpos[i])]
    assert not bad, f"non-finite qpos at {bad}"
    acc = [abs(a) for a in data.qacc]
    assert all(math.isfinite(a) for a in acc), "non-finite accelerations"
    zmin = min(data.geom_xpos[i][2] for i in range(model.ngeom))
    name = os.path.basename(path)
    print(f"MJCF ok [{name}]: nq=25 nu=18, 1000 steps finite, lowest geom z={zmin:.3f}m")
    assert zmin > -0.01, f"[{name}] geometry penetrates floor plane"


if __name__ == "__main__":
    check_urdf()
    try:
        check_mjcf(MJCF)
        exceed = os.path.join(HERE, "saschirob_exceed.xml")
        if os.path.exists(exceed):
            check_mjcf(exceed)
        else:
            print("exceed variant absent (run generate_models.py --variant exceed)")
    except ImportError:
        print("mujoco package missing; URDF check passed, MJCF load skipped")
        sys.exit(2)
    print("P1 skeleton gate: PASS")
