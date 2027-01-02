// Saschibot P6 parametric RoboNine parallel gripper finger (BOSL2)
include <BOSL2/std.scad>

/* [Finger Geometry (mm)] */
finger_len = 86.0;         // Total finger length along X
finger_wid = 22.0;         // Finger width along Y
finger_thick = 14.0;       // Base thickness along Z
tip_thick = 9.0;           // Tapered tip thickness along Z
mount_len = 24.0;          // Rear mounting block length

/* [Grip Teeth & Fasteners (mm)] */
tooth_count = 6;           // Number of serrated grip ridges
tooth_depth = 1.6;         // Ridge height
mount_hole_d = 3.3;        // M3 mounting bolt hole diameter
mount_hole_spacing = 12.0; // Spacing between M3 mounting holes
edge_chamfer = 1.0;        // Edge chamfer
$fn = 24;                  // Curve tessellation

module parallel_gripper_finger() {
    blade_len = finger_len - mount_len;
    tooth_pitch = (blade_len - 10.0) / max(1, tooth_count);

    diff() {
        union() {
            // Mounting block at X in [0, mount_len]
            right(mount_len / 2)
                cuboid(
                    [mount_len, finger_wid, finger_thick],
                    chamfer = edge_chamfer,
                    anchor = BOTTOM
                );

            // Tapered gripping blade at X in [mount_len, finger_len]
            right(mount_len + blade_len / 2)
                cuboid(
                    [blade_len, finger_wid, tip_thick],
                    chamfer = edge_chamfer,
                    anchor = BOTTOM
                );

            // Serrated grip teeth on top face (+Z) of blade
            for (i = [0 : tooth_count - 1]) {
                tx = mount_len + 6.0 + i * tooth_pitch;
                translate([tx, 0, tip_thick])
                    prismoid(
                        size1 = [tooth_pitch * 0.65, finger_wid - 2.0],
                        size2 = [1.0, finger_wid - 2.0],
                        h = tooth_depth,
                        anchor = BOTTOM
                    );
            }
        }

        // 2x M3 mounting holes through the rear block
        tag("remove")
            right(mount_len / 2)
            ycopies(spacing = mount_hole_spacing, n = 2)
            down(0.5)
            cyl(d = mount_hole_d, h = finger_thick + 2.0, anchor = BOTTOM);

        // Weight-reduction window in blade
        tag("remove")
            right(mount_len + blade_len * 0.45)
            down(0.5)
            cuboid([blade_len * 0.45, finger_wid * 0.38, tip_thick + 2.0], rounding = 2.0, edges = "Z", anchor = BOTTOM);
    }
}

parallel_gripper_finger();
