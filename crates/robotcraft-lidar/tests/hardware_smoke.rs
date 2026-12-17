//! Hardware smoke test (ignored by default; needs a YDLIDAR on USB serial).
//! Run: cargo test -p robotcraft-lidar --test hardware_smoke -- --ignored --nocapture

use robotcraft_lidar as rl;
use std::time::Duration;

#[test]
#[ignore]
fn real_ydlidar_status_scan_frame_and_watch() {
    let mut lidar = match rl::Lidar::open_auto(None, Duration::from_millis(300)) {
        Ok(l) => l,
        Err(e) => panic!("open_auto failed: {e}"),
    };
    println!(
        "port={} @{} model={} ({}) fw=v{}.{} hw={} health={}",
        lidar.port(),
        lidar.baud,
        lidar.info.model_name(),
        lidar.info.model,
        lidar.info.firmware_major(),
        lidar.info.firmware_minor(),
        lidar.info.hardware,
        lidar.health.status_text()
    );
    assert_eq!(lidar.info.model, 151);

    let scan = match lidar.scan_once(Duration::from_secs(4)) {
        Ok(s) => s,
        Err(e) => panic!("scan_once failed: {e}"),
    };
    println!(
        "scan: {} points ({} valid) in {:.0} ms; first={:?}",
        scan.point_count,
        scan.valid_count,
        scan.duration_ms,
        scan.points.first()
    );
    assert!(scan.point_count > 100);
    assert!(scan.valid_count > 50);

    if let Err(e) = lidar.start_stream() {
        panic!("start_stream failed: {e}");
    }
    let f1 = match lidar.next_frame(Duration::from_secs(5)) {
        Ok(f) => f,
        Err(e) => panic!("next_frame 1 failed: {e}"),
    };
    let f2 = match lidar.next_frame(Duration::from_secs(5)) {
        Ok(f) => f,
        Err(e) => panic!("next_frame 2 failed: {e}"),
    };
    println!(
        "frames: {} pts @ {:.0} rpm; {} pts @ {:.0} rpm",
        f1.point_count, f1.rpm, f2.point_count, f2.rpm
    );
    assert!(f1.point_count > 100);
    assert!(f1.rpm > 60.0);
    lidar.stop_stream();

    let zone = match rl::validate_zone("hwtest", 0.0, 360.0, 0.0, 6000.0) {
        Ok(z) => z,
        Err(e) => panic!("zone: {e}"),
    };
    match rl::watch(&mut lidar, &[zone], Duration::from_secs(3), 150.0) {
        Ok(rl::WatchOutcome::NoChange {
            frames_seen, zones, ..
        }) => {
            println!("watch: no change in {frames_seen} frames; zones={zones:?}");
            assert!(frames_seen >= 2);
            assert_eq!(zones.first().map(|z| z.state.as_str()), Some("present"));
        }
        Ok(rl::WatchOutcome::Changed { event, .. }) => println!("watch: change {event:?}"),
        Err(e) => panic!("watch failed: {e}"),
    }
}
