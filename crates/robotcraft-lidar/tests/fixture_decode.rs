//! Golden-fixture tests: decode bytes captured from a real YDLIDAR Tmini Plus
//! (COM9 @230400) and compare with the expected values recorded at capture time.

use robotcraft_lidar as rl;
use serde_json::Value;

const FIXTURE: &str = include_str!("fixtures/tminiplus_capture.json");

fn fx() -> Value {
    serde_json::from_str(FIXTURE).unwrap_or(Value::Null)
}

fn hex_bytes(hex: &str) -> Vec<u8> {
    let clean: Vec<u8> = hex.bytes().filter(|b| b.is_ascii_hexdigit()).collect();
    clean
        .chunks(2)
        .filter_map(|pair| {
            let s = std::str::from_utf8(pair).ok()?;
            u8::from_str_radix(s, 16).ok()
        })
        .collect()
}

fn f32_of(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}

#[test]
fn device_info_header_and_payload_decode() {
    let f = fx();
    let hdr_hex = f["device_info"]["header_hex"].as_str().unwrap_or("");
    let hdr_bytes = hex_bytes(hdr_hex);
    let hdr = match rl::protocol::parse_ans_header(&hdr_bytes) {
        Ok(h) => h,
        Err(e) => panic!("header parse failed: {e}"),
    };
    let exp = &f["device_info"]["expected"];
    assert_eq!(hdr.kind, 0x04);
    assert_eq!(hdr.size, exp["size"].as_u64().unwrap_or(0) as usize);
    assert_eq!(hdr.subtype, 0);

    let payload = hex_bytes(f["device_info"]["payload_hex"].as_str().unwrap_or(""));
    let (model, fw, hw, serial) = match rl::protocol::parse_device_info(&payload) {
        Ok(v) => v,
        Err(e) => panic!("info parse failed: {e}"),
    };
    assert_eq!(model as u64, exp["model"].as_u64().unwrap_or(0));
    assert_eq!(fw as u64, exp["firmware_raw"].as_u64().unwrap_or(0));
    assert_eq!(hw as u64, exp["hardware"].as_u64().unwrap_or(0));
    assert_eq!(rl::model_name(model), "TminiPlus");
    let serial_hex: String = serial.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(serial_hex, exp["serial_hex"].as_str().unwrap_or(""));
}

#[test]
fn health_payload_decodes_good() {
    let f = fx();
    let payload = hex_bytes(f["health"]["payload_hex"].as_str().unwrap_or(""));
    let (status, err) = rl::protocol::parse_health(&payload);
    let exp = &f["health"]["expected"];
    assert_eq!(status as u64, exp["status"].as_u64().unwrap_or(99));
    assert_eq!(err as u64, exp["error_code"].as_u64().unwrap_or(99));
    assert_eq!(rl::protocol::health_text(status), "good");
}

#[test]
fn scan_response_header_is_0x81() {
    let f = fx();
    let hdr = hex_bytes(f["scan"]["response_hex"].as_str().unwrap_or(""));
    let parsed = match rl::protocol::parse_ans_header(&hdr) {
        Ok(h) => h,
        Err(e) => panic!("scan header failed: {e}"),
    };
    assert_eq!(parsed.kind, 0x81);
    assert_eq!(parsed.size, 5);
    assert_eq!(parsed.subtype, 1);
}

#[test]
fn every_captured_packet_decodes_like_the_python_driver() {
    let f = fx();
    let stream = hex_bytes(f["scan"]["stream_hex"].as_str().unwrap_or(""));
    let expected = match f["scan"]["packets"].as_array() {
        Some(a) => a.clone(),
        None => Vec::new(),
    };
    assert!(expected.len() >= 10, "fixture should carry >=10 packets");
    let mut buf = stream.clone();
    let mut idx = 0usize;
    while idx < expected.len() {
        let parsed = match rl::protocol::try_parse_scan_packet(&buf) {
            Some(p) => p,
            None => break,
        };
        let exp = &expected[idx];
        assert_eq!(
            parsed.ct as u64,
            exp["ct"].as_u64().unwrap_or(999),
            "ct @{idx}"
        );
        assert_eq!(
            parsed.consumed as u64,
            exp["consumed"].as_u64().unwrap_or(0),
            "consumed @{idx}"
        );
        assert_eq!(
            parsed.points.len() as u64,
            exp["point_count"].as_u64().unwrap_or(0),
            "count @{idx}"
        );
        let valid = parsed.points.iter().filter(|p| p.is_valid).count();
        assert_eq!(
            valid as u64,
            exp["valid_count"].as_u64().unwrap_or(0),
            "valid @{idx}"
        );
        let avg_rpm = (f32::from(parsed.ct >> 1) / 10.0) * 60.0;
        let exp_rpm = f32_of(&exp["rpm"]);
        assert!(
            (avg_rpm - exp_rpm).abs() < 0.11,
            "rpm @{idx}: {avg_rpm} vs {exp_rpm}"
        );

        let first = &parsed.points[0];
        let ef = &exp["first_point"];
        assert!(
            (first.angle_deg - f32_of(&ef["angle_deg"])).abs() < 0.02,
            "angle @{idx}"
        );
        assert!(
            (first.distance_mm - f32_of(&ef["distance_mm"])).abs() < 0.15,
            "dist @{idx}"
        );
        assert_eq!(
            u64::from(first.quality),
            ef["quality"].as_u64().unwrap_or(0)
        );
        assert_eq!(first.is_valid, ef["is_valid"].as_bool().unwrap_or(false));
        assert_eq!(first.is_sync, ef["is_sync"].as_bool().unwrap_or(false));

        let mid = &parsed.points[parsed.points.len() / 2];
        let em = &exp["mid_point"];
        assert!(
            (mid.angle_deg - f32_of(&em["angle_deg"])).abs() < 0.02,
            "mid angle @{idx}"
        );
        assert!(
            (mid.distance_mm - f32_of(&em["distance_mm"])).abs() < 0.15,
            "mid dist @{idx}"
        );

        let last = &parsed.points[parsed.points.len() - 1];
        let el = &exp["last_point"];
        assert!(
            (last.angle_deg - f32_of(&el["angle_deg"])).abs() < 0.02,
            "last angle @{idx}"
        );
        assert!(
            (last.distance_mm - f32_of(&el["distance_mm"])).abs() < 0.15,
            "last dist @{idx}"
        );

        buf.drain(..parsed.consumed);
        idx += 1;
    }
    assert_eq!(
        idx,
        expected.len(),
        "not all captured packets decoded (decoded {idx} of {})",
        expected.len()
    );
    let consumed_total = f["scan"]["consumed_total"].as_u64().unwrap_or(0) as usize;
    assert_eq!(stream.len() - buf.len(), consumed_total);
    let tail = hex_bytes(f["scan"]["tail_unparsed_hex"].as_str().unwrap_or(""));
    assert_eq!(buf.len(), tail.len());
}

#[test]
fn checksum_rejects_corruption_and_node_width_autodetects_plain() {
    let f = fx();
    let stream = hex_bytes(f["scan"]["stream_hex"].as_str().unwrap_or(""));
    let mut corrupted = stream[..130].to_vec();
    if let Some(last) = corrupted.last_mut() {
        *last ^= 0xFF;
    }
    // corrupted packet must not validate at any width
    assert!(rl::protocol::try_parse_scan_packet(&corrupted).is_none());

    // Synthetic plain (2-byte node) packet: 2 nodes at distances 400 and 800 raw
    let mut head = vec![0xAA, 0x55, 0, 2, 0, 0, 64, 0];
    let mut body = Vec::new();
    body.extend_from_slice(&400u16.to_le_bytes());
    body.extend_from_slice(&800u16.to_le_bytes());
    let mut ccs: u16 = 0;
    for i in (0..8).step_by(2) {
        ccs ^= u16::from_le_bytes([head[i], head[i + 1]]);
    }
    ccs ^= 400;
    ccs ^= 800;
    head.extend_from_slice(&ccs.to_le_bytes());
    head.extend_from_slice(&body);
    let parsed = match rl::protocol::try_parse_scan_packet(&head) {
        Some(p) => p,
        None => panic!("plain packet should parse"),
    };
    assert_eq!(parsed.consumed, 10 + 2 * 2);
    assert_eq!(parsed.points.len(), 2);
    assert!((parsed.points[0].distance_mm - 100.0).abs() < 0.01);
    assert!((parsed.points[1].distance_mm - 200.0).abs() < 0.01);
    assert!(parsed.points[0].is_valid);
}

#[test]
fn ring_start_ct_gives_rpm() {
    assert!((rl::protocol::rpm_from_ct(0x51) - 240.0).abs() < 0.01);
    assert!((rl::protocol::rpm_from_ct(0x39) - 168.0).abs() < 0.01);
    assert_eq!(rl::protocol::rpm_from_ct(0x00), 0.0);
}
