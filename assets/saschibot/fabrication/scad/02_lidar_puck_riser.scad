// Saschibot P6 parametric YDLIDAR Tmini Plus / C1 puck riser mount (BOSL2)
include <BOSL2/std.scad>

/* [LiDAR Puck Geometry (mm)] */
puck_od = 56.0;            // LiDAR puck outer diameter
riser_height = 24.0;       // Elevation above deck plate
rim_height = 4.0;          // Retaining lip height
wall = 3.2;                // Cylindrical wall thickness
base_flange_od = 76.0;     // Deck mounting flange outer diameter
base_thick = 4.0;          // Flange plate thickness

/* [Fasteners & Routing (mm)] */
deck_bcd = 66.0;           // Bolt circle diameter for M4 deck bolts
deck_bolt_d = 4.3;         // M4 clearance hole diameter
puck_bcd = 42.0;           // Bolt circle diameter for M3 puck screws
puck_bolt_d = 3.2;         // M3 clearance hole diameter
cable_slot_w = 14.0;       // USB-C / JST cable routing slot width
$fn = 48;                  // Curve tessellation

module lidar_puck_riser() {
    outer_d = puck_od + 2 * wall;

    diff() {
        union() {
            // Deck flange
            cyl(d = base_flange_od, h = base_thick, chamfer2 = 1.0, anchor = BOTTOM);
            // Main riser pedestal
            up(base_thick)
                cyl(d = outer_d, h = riser_height + rim_height, chamfer2 = 0.8, anchor = BOTTOM);
        }

        // Top seat recess for the LiDAR puck
        tag("remove")
            up(base_thick + riser_height)
            cyl(d = puck_od + 0.6, h = rim_height + 2.0, anchor = BOTTOM);

        // Hollow weight-saving core + center cable pass-through
        tag("remove")
            down(0.5)
            cyl(d = puck_od - 16.0, h = base_thick + riser_height + 2.0, anchor = BOTTOM);

        // Side cable exit channel
        tag("remove")
            up(base_thick)
            fwd(outer_d / 2)
            cuboid([cable_slot_w, wall * 4.0, riser_height - 4.0], anchor = BOTTOM);

        // 4x M4 deck mounting holes
        tag("remove")
            down(0.5)
            zrot_copies(n = 4, r = deck_bcd / 2, sa = 45)
            cyl(d = deck_bolt_d, h = base_thick + 2.0, anchor = BOTTOM);

        // 4x M3 puck tie-down holes
        tag("remove")
            down(0.5)
            zrot_copies(n = 4, r = puck_bcd / 2)
            cyl(d = puck_bolt_d, h = base_thick + riser_height + 2.0, anchor = BOTTOM);
    }
}

lidar_puck_riser();
