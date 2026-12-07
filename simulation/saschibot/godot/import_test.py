#!/usr/bin/env python3
"""Godot 4 headless import gate: proves saschirob.glb opens in-engine.

Builds a throwaway project in TEMP (nothing committed), copies the GLB in,
runs `godot --headless --import`, and asserts the import landed in
.godot/imported/. Needs godot.exe on PATH. Exit 0 = Godot accepts the file.
"""
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
GLB = os.path.normpath(os.path.join(HERE, "..", "..", "models", "gltf", "saschirob.glb"))
GODOT = shutil.which("godot")
assert GODOT, "godot.exe not on PATH"


def main():
    tmp = tempfile.mkdtemp(prefix="saschirob_godot_")
    try:
        with open(os.path.join(tmp, "project.godot"), "w", encoding="utf-8") as f:
            f.write('[application]\nconfig/name="saschirob-import-test"\n')
            f.write('[rendering]\nrenderer/rendering_method="gl_compatibility"\n')
        shutil.copy(GLB, os.path.join(tmp, "saschirob.glb"))
        r = subprocess.run(
            [GODOT, "--headless", "--path", tmp, "--import"],
            capture_output=True, text=True, timeout=300,
        )
        imported = os.path.join(tmp, ".godot", "imported")
        hits = []
        for root, _dirs, files in os.walk(imported):
            hits += [f for f in files if "saschirob" in f]
        assert hits, f"import produced nothing (godot rc={r.returncode}): {r.stderr[-500:]}"
        print(f"Godot import PASS: {hits[0]} (+{len(hits) - 1} more)")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
