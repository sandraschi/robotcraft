//! Zone validation, evaluation and change-detection tests.

use robotcraft_lidar::zones::{angle_in_zone, evaluate_zones, validate_zone, zones_changed, Zone};
use robotcraft_lidar::ScanPoint;

fn pt(angle: f32, dist: f32, quality: u8) -> ScanPoint {
    ScanPoint {
        quality,
        angle_deg: angle,
        distance_mm: dist,
        is_sync: false,
        is_valid: dist > 0.0 && quality > 0,
    }
}

fn must_zone(name: &str, a: f32, b: f32, dmin: f32, dmax: f32) -> Zone {
    match validate_zone(name, a, b, dmin, dmax) {
        Ok(z) => z,
        Err(e) => panic!("zone should validate: {e}"),
    }
}

#[test]
fn validates_and_normalizes() {
    let z = must_zone("doorway", 350.0, 20.0, 100.0, 2500.0);
    assert_eq!(z.angle_min, 350.0);
    assert_eq!(z.angle_max, 20.0);
    assert!(validate_zone("", 0.0, 90.0, 0.0, 0.0).is_err());
    assert!(validate_zone("bad/name", 0.0, 90.0, 0.0, 0.0).is_err());
    assert!(validate_zone("eq", 45.0, 45.0, 0.0, 0.0).is_err());
    assert!(validate_zone("band", 0.0, 90.0, 500.0, 100.0).is_err());
    assert!(validate_zone("neg", 0.0, 90.0, -1.0, 0.0).is_err());
    assert!(validate_zone("huge", 0.0, 900.0, 0.0, 0.0).is_err());
}

#[test]
fn full_circle_and_seam_wrap() {
    let full = must_zone("all", 0.0, 360.0, 0.0, 0.0);
    assert_eq!(full.angle_min, 0.0);
    assert_eq!(full.angle_max, 360.0);
    for a in [0.0, 45.0, 180.0, 359.9] {
        assert!(
            angle_in_zone(a, full.angle_min, full.angle_max),
            "angle {a}"
        );
    }
    assert_eq!(must_zone("all2", 90.0, 450.0, 0.0, 0.0).angle_max, 360.0);
    assert!(angle_in_zone(355.0, 350.0, 20.0));
    assert!(angle_in_zone(10.0, 350.0, 20.0));
    assert!(angle_in_zone(0.0, 350.0, 20.0));
    assert!(!angle_in_zone(180.0, 350.0, 20.0));
    assert!(angle_in_zone(90.0, 0.0, 180.0));
    assert!(!angle_in_zone(270.0, 0.0, 180.0));
}

#[test]
fn evaluates_present_clear_and_radial_band() {
    let zone = must_zone("door", 150.0, 210.0, 200.0, 3000.0);
    let pts = vec![
        pt(180.0, 1500.0, 80),
        pt(190.0, 900.0, 70),
        pt(181.0, 50.0, 60),   // below dist_min
        pt(182.0, 4000.0, 60), // beyond dist_max
        pt(200.0, 500.0, 0),   // invalid quality
        pt(30.0, 700.0, 60),   // outside wedge
    ];
    let states = evaluate_zones(&pts, std::slice::from_ref(&zone));
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].state, "present");
    assert_eq!(states[0].distance_mm, Some(900.0));
    assert_eq!(states[0].angle_deg, Some(190.0));
    assert_eq!(states[0].points, 2);

    let clear = evaluate_zones(&[pt(182.0, 4000.0, 60), pt(30.0, 700.0, 60)], &[zone]);
    assert_eq!(clear[0].state, "clear");
    assert!(clear[0].distance_mm.is_none());
}

#[test]
fn change_detection_state_flip_and_tolerance() {
    let zone = must_zone("door", 150.0, 210.0, 0.0, 0.0);
    let before = evaluate_zones(&[pt(30.0, 800.0, 60)], std::slice::from_ref(&zone));
    let after = evaluate_zones(&[pt(180.0, 1200.0, 80)], std::slice::from_ref(&zone));
    let changes = zones_changed(&before, &after, 150.0);
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].name, "door");
    assert_eq!(changes[0].reason, "clear -> present");
    assert!(changes[0].delta_mm.is_none());

    let near = evaluate_zones(&[pt(180.0, 1100.0, 80)], std::slice::from_ref(&zone));
    let far = evaluate_zones(&[pt(180.0, 900.0, 80)], std::slice::from_ref(&zone));
    let changes = zones_changed(&near, &far, 150.0);
    assert_eq!(changes[0].delta_mm, Some(-200.0));
    assert!(changes[0].reason.contains("-200 mm"));
    assert!(zones_changed(&near, &far, 300.0).is_empty());
}
