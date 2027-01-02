// Saschibot P6 parametric 2020/3030 extrusion cable-chain L-bracket (BOSL2)
include <BOSL2/std.scad>

/* [Extrusion & Bracket (mm)] */
extrusion_size = 20.0;     // Aluminum profile width (20 for 2020, 30 for 3030)
leg_len = 42.0;            // Horizontal and vertical leg length
wall = 5.0;                // Plate thickness
gusset_thick = 4.0;        // Side reinforcement rib thickness
bolt_d = 5.3;              // M5 clearance hole diameter
zip_slot_w = 5.0;          // Cable tie slot width
zip_slot_l = 10.0;         // Cable tie slot length
$fn = 24;                  // Curve tessellation

module cable_chain_bracket() {
    width = extrusion_size;

    diff() {
        union() {
            // Horizontal leg
            cuboid([leg_len, width, wall], chamfer = 0.8, anchor = BOTTOM + LEFT);
            // Vertical leg
            cuboid([wall, width, leg_len], chamfer = 0.8, anchor = BOTTOM + LEFT);
            // Left and right triangular gussets
            for (sy = [-1, 1]) {
                translate([wall, sy * (width / 2 - gusset_thick / 2), wall])
                    zrot(-90)
                        wedge(
                            [gusset_thick, leg_len - wall - 4.0, leg_len - wall - 4.0],
                            anchor = BOTTOM + BACK
                        );
            }
        }

        // Horizontal M5 mounting hole
        tag("remove")
            translate([leg_len * 0.62, 0, -0.5])
            cyl(d = bolt_d, h = wall + 2.0, anchor = BOTTOM);

        // Vertical M5 mounting hole
        tag("remove")
            translate([-0.5, 0, leg_len * 0.62])
            xcyl(d = bolt_d, l = wall + 2.0, anchor = LEFT);

        // Cable-tie slot near outer tip of horizontal leg
        tag("remove")
            translate([leg_len - 7.5, 0, -0.5])
            cuboid([zip_slot_w, zip_slot_l, wall + 2.0], anchor = BOTTOM);
    }
}

cable_chain_bracket();
