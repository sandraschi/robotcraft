// Saschibot P6 parametric Feetech STS3215 serial bus servo mount (BOSL2)
include <BOSL2/std.scad>

/* [Servo Envelope (mm)] */
servo_len = 45.2;          // STS3215 body length (X)
servo_wid = 24.7;          // STS3215 body width (Y)
servo_clearance = 0.4;     // Print fit clearance per side

/* [Bracket Dimensions (mm)] */
wall = 4.0;                // Wall thickness
base_thick = 5.0;          // Base plate thickness
cradle_height = 28.0;      // Cradle support height
flange_extend = 14.0;      // Mounting ear extension each side
mount_hole_d = 4.4;        // M4 base mounting hole diameter
servo_hole_d = 3.2;        // M3 servo ear screw hole diameter
edge_rounding = 2.0;       // Exterior corner rounding
$fn = 36;                  // Curve tessellation

module sts3215_servo_mount() {
    pocket_x = servo_len + 2 * servo_clearance;
    pocket_y = servo_wid + 2 * servo_clearance;
    outer_x = pocket_x + 2 * wall;
    outer_y = pocket_y + 2 * wall;
    base_x = outer_x + 2 * flange_extend;
    base_y = outer_y + 6.0;

    diff() {
        union() {
            // Base mounting plate
            cuboid(
                [base_x, base_y, base_thick],
                rounding = edge_rounding,
                edges = "Z",
                anchor = BOTTOM
            );
            // U-cradle housing
            up(base_thick)
                cuboid(
                    [outer_x, outer_y, cradle_height],
                    rounding = edge_rounding,
                    edges = "Z",
                    anchor = BOTTOM
                );
        }

        // Central servo pocket
        tag("remove")
            up(base_thick + 0.01)
            cuboid([pocket_x, pocket_y, cradle_height + 2.0], anchor = BOTTOM);

        // Front cable relief slot
        tag("remove")
            up(base_thick + 4.0)
            fwd(outer_y / 2)
            cuboid([14.0, wall * 3, cradle_height], anchor = BOTTOM);

        // 4x M4 base mounting holes
        tag("remove")
            grid_copies(spacing = [base_x - flange_extend, base_y - 10.0], n = [2, 2])
            cyl(d = mount_hole_d, h = base_thick + 2.0, anchor = BOTTOM);

        // 4x M3 side clamping holes through cradle walls
        tag("remove")
            up(base_thick + cradle_height * 0.65)
            xcopies(spacing = pocket_x - 10.0, n = 2)
            xcyl(d = servo_hole_d, l = outer_x + 4.0);
    }
}

sts3215_servo_mount();
