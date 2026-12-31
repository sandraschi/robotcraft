# RobotCraft User Guide

Welcome to RobotCraft, a pure-Rust robotics studio and cockpit in front of the `sandraschi` robotics MCP fleet. Load and pose URDF models in 3D, run planar forward kinematics, test a 2D LiDAR patrol dojo in simulation or with a live USB YDLIDAR puck, manage IDEAI intent commitments, and send confirm-gated tele-op to live robot peers.

![RobotCraft 3D view with a wheeled two-arm robot model and joint sliders](../screenshots/01_robotcraft_studio.png)

## Start here

1. [Getting started](getting-started.md): install RobotCraft, launch without hardware, inspect fleet peers, pose a URDF model and test the dry-run tele-op gate.
2. [3D URDF posing, kinematics and 2D LiDAR Dojo](urdf-kinematics-and-lidar.md): loading URDF + STL meshes, planar FK & reachability sphere, simulated floorplan dojo and plugging in a live USB YDLIDAR Tmini Plus puck.

## Fleet control, intent and automation

3. [Fleet peers, fixtures and IDEAI commitments](peers-and-ideai.md): live telemetry vs. studio fixtures, confirm-gated tele-op/VLA/Isaac/MuJoCo calls, atomic e-stop and IDEAI value-aligned intent commitments.
4. [Working headless, CLI, MCP and shortcuts](working-headless-and-troubleshooting.md): `robotcraft-cli` JSON commands, 27-tool MCP stdio server, CP210x driver notes and keyboard shortcuts.

## About this guide

- Every chapter here focuses on practical robotics tasks. Deep sub-guides stay in `docs/` (`01_studio_and_dojo.md` through `05_ideai_intent_commitments.md` and `HARDWARE_ONBOARDING.md`).
- The same chapters also build the offline PDF and EPUB 3 Owner's Manual in `docs/booklet/`.
