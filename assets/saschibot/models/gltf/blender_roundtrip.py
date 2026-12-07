#!/usr/bin/env python3
"""Blender roundtrip (run INSIDE blender, not system python):
  blender -b --python models/gltf/blender_roundtrip.py

Validates the dojo GLB in a real DCC: imports it, renders a thumbnail with
EEVEE, and exports an FBX for the Unity/VRChat path. Prints sizes; fails loud.
"""
import math
import os

import bpy
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
GLB = os.path.join(HERE, "saschirob.glb")
FBX = os.path.join(HERE, "saschirob.fbx")
PNG = os.path.normpath(os.path.join(HERE, "..", "..", "docs", "parity", "models", "saschirob.png"))

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=GLB)
imported = [o for o in bpy.context.scene.objects if o.type == "MESH"]
assert len(imported) == 35, f"expected 35 mesh objects, got {len(imported)}"
print(f"imported {len(imported)} mesh objects from saschirob.glb")

for light_name, energy, rot in (("Sun_key", 3.0, None), ("Sun_fill", 1.0, (0.6, 0.0, 2.2))):
    light = bpy.data.lights.new(light_name, type="SUN")
    light.energy = energy
    obj = bpy.data.objects.new(light_name, light)
    bpy.context.collection.objects.link(obj)
    if rot is not None:
        obj.rotation_euler = rot

cam_data = bpy.data.cameras.new("Cam")
cam = bpy.data.objects.new("Cam", cam_data)
bpy.context.collection.objects.link(cam)
bpy.context.scene.camera = cam
cam.location = (3.4, -3.4, 2.3)
look = Vector((-0.2, 0.0, 0.6)) - cam.location
cam.rotation_euler = look.to_track_quat("-Z", "Y").to_euler()

scene = bpy.context.scene
scene.render.resolution_x = 1280
scene.render.resolution_y = 860
scene.render.film_transparent = False
os.makedirs(os.path.dirname(PNG), exist_ok=True)
scene.render.filepath = PNG
try:
    scene.render.engine = "BLENDER_EEVEE_NEXT"
except TypeError:
    scene.render.engine = "BLENDER_EEVEE"
bpy.ops.render.render(write_still=True)
print(f"rendered {PNG} ({os.path.getsize(PNG)} bytes)")

bpy.ops.export_scene.fbx(filepath=FBX, apply_unit_scale=True, bake_space_transform=True)
print(f"exported {FBX} ({os.path.getsize(FBX)} bytes)")
print(f"ROUNDTRIP PASS: {len(imported)} meshes in, PNG + FBX out")
