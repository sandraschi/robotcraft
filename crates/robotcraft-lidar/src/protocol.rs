//! YDLIDAR SDK serial protocol (pure parsing, no I/O).
//!
//! Commands are two bytes: 0xA5 + code (0x60 scan, 0x65 stop, 0x90 device info,
//! 0x92 health). Answers start with a 7-byte header: A5 5A | uint32 LE
//! (bits 0..29 size, bits 30..31 subtype) | type (0x04 device info, 0x06 health,
//! 0x81 scan). Scan data arrives as AA 55 packets: 10-byte header (head, ct,
//! count, first angle, last angle, XOR checksum) + `count` nodes of 2, 3 or 4
//! bytes (width auto-detected via the checksum).

pub const CMD_STOP: u8 = 0x65;
pub const CMD_SCAN: u8 = 0x60;
pub const CMD_DEVICE_INFO: u8 = 0x90;
pub const CMD_HEALTH: u8 = 0x92;

pub const RESP_SYNC: [u8; 2] = [0xA5, 0x5A];
pub const RESP_HEADER_SIZE: usize = 7;
pub const RESP_TYPE_DEVICE_INFO: u8 = 0x04;
pub const RESP_TYPE_HEALTH: u8 = 0x06;
pub const RESP_TYPE_SCAN: u8 = 0x81;

pub const SCAN_PACKET_HEAD: [u8; 2] = [0xAA, 0x55];
pub const SCAN_PACKET_HEADER_SIZE: usize = 10;
const SCAN_NODE_WIDTHS: [usize; 3] = [2, 3, 4];

/// Default baud rates by model tier: X4/Tmini Plus 230400, X2 115200, G4 500000.
pub const BAUD_CANDIDATES: [u32; 3] = [230400, 115200, 500000];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnsHeader {
    pub size: usize,
    pub subtype: u8,
    pub kind: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScanPoint {
    pub quality: u8,
    pub angle_deg: f32,
    pub distance_mm: f32,
    pub is_sync: bool,
    pub is_valid: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedPacket {
    pub ct: u8,
    pub points: Vec<ScanPoint>,
    pub consumed: usize,
}

/// Model names from the YDLIDAR SDK enum (the Tmini Plus we verify against is 151).
pub fn model_name(model: u8) -> &'static str {
    match model {
        0 => "None",
        1 => "F4",
        2 => "T1",
        3 => "F2",
        4 => "S4",
        5 => "G4",
        6 => "X4",
        7 => "G4PRO",
        8 => "F4PRO",
        9 => "R2",
        10 => "G10",
        11 => "S4B",
        12 => "S2",
        13 => "G6",
        14 => "G2A",
        15 => "G2B",
        16 => "G2C",
        17 => "G4B",
        18 => "G4C",
        19 => "G1",
        20 => "G5",
        21 => "G7",
        22 => "SCL",
        23 => "R3",
        51 => "GS2",
        52 => "GS1",
        53 => "GS5",
        54 => "GS6",
        100 => "TG15",
        101 => "TG30",
        102 => "TG50",
        110 => "TEA",
        130 => "TSA",
        131 => "TSAPro",
        140 => "Tmini",
        150 => "TminiPro",
        151 => "TminiPlus",
        152 => "TminiPlusSH",
        160 => "SDM15",
        161 => "SDM18",
        200 => "T15",
        210 => "TIA",
        211 => "TIA-H",
        212 => "TIA-X",
        255 => "Tail",
        _ => "Unknown",
    }
}

/// Parse the 7-byte answer header.
pub fn parse_ans_header(raw: &[u8]) -> Result<AnsHeader, String> {
    if raw.len() < RESP_HEADER_SIZE {
        return Err(format!(
            "short answer header: {} bytes (need {RESP_HEADER_SIZE})",
            raw.len()
        ));
    }
    if raw[0] != RESP_SYNC[0] || raw[1] != RESP_SYNC[1] {
        return Err(format!(
            "bad response header: {:02x}{:02x} (expected a55a)",
            raw[0], raw[1]
        ));
    }
    let word = u32::from_le_bytes([raw[2], raw[3], raw[4], raw[5]]);
    let size = (word & 0x3FFF_FFFF) as usize;
    let subtype = (word >> 30) as u8;
    Ok(AnsHeader {
        size,
        subtype,
        kind: raw[6],
    })
}

/// Device info payload: model (1), firmware_version (u16 LE), hardware (1), serial[16].
pub fn parse_device_info(payload: &[u8]) -> Result<(u8, u16, u8, [u8; 16]), String> {
    if payload.len() < 5 {
        return Err(format!("device info too short: {} bytes", payload.len()));
    }
    let model = payload[0];
    let fw = u16::from_le_bytes([payload[1], payload[2]]);
    let hw = payload[3];
    let mut serial = [0u8; 16];
    let avail = payload.len().saturating_sub(4).min(16);
    serial[..avail].copy_from_slice(&payload[4..4 + avail]);
    Ok((model, fw, hw, serial))
}

/// Health payload: status (1) + error_code (u16 LE).
pub fn parse_health(payload: &[u8]) -> (u8, u16) {
    let status = payload.first().copied().unwrap_or(2);
    let err = if payload.len() >= 3 {
        u16::from_le_bytes([payload[1], payload[2]])
    } else {
        0
    };
    (status, err)
}

pub fn health_text(status: u8) -> &'static str {
    match status {
        0 => "good",
        1 => "warning",
        2 => "error",
        _ => "unknown",
    }
}

/// XOR checksum over header words and node data (YDLIDAR SDK calcCheckSum).
pub fn packet_checksum_ok(packet: &[u8], count: usize, node_bytes: usize) -> bool {
    let mut ccs: u16 = 0;
    let mut i = 0;
    while i < 8 {
        ccs ^= u16::from_le_bytes([packet[i], packet[i + 1]]);
        i += 2;
    }
    let stored = u16::from_le_bytes([packet[8], packet[9]]);
    let mut off = SCAN_PACKET_HEADER_SIZE;
    for _ in 0..count {
        if node_bytes == 3 {
            if off + 3 > packet.len() {
                return false;
            }
            ccs ^= u16::from(packet[off]);
            off += 1;
            ccs ^= u16::from_le_bytes([packet[off], packet[off + 1]]);
            off += 2;
        } else {
            if off + 2 > packet.len() {
                return false;
            }
            ccs ^= u16::from_le_bytes([packet[off], packet[off + 1]]);
            off += 2;
            if node_bytes == 4 {
                if off + 2 > packet.len() {
                    return false;
                }
                ccs ^= u16::from_le_bytes([packet[off], packet[off + 1]]);
                off += 2;
            }
        }
    }
    ccs == stored
}

fn decode_nodes(packet: &[u8], count: usize, node_bytes: usize) -> Vec<ScanPoint> {
    let ct = packet[2];
    let fsa = u16::from_le_bytes([packet[4], packet[5]]);
    let lsa = u16::from_le_bytes([packet[6], packet[7]]);
    let start_angle = f32::from(fsa >> 1) / 64.0;
    let mut end_angle = f32::from(lsa >> 1) / 64.0;
    if end_angle < start_angle {
        end_angle += 360.0;
    }
    let step = if count > 1 {
        (end_angle - start_angle) / (count as f32 - 1.0)
    } else {
        0.0
    };
    let is_ring_start = (ct & 1) == 1;

    let mut points = Vec::with_capacity(count);
    for i in 0..count {
        let off = SCAN_PACKET_HEADER_SIZE + i * node_bytes;
        let (quality, dist_raw): (u16, u16) = match node_bytes {
            3 => (
                u16::from(packet[off]),
                u16::from_le_bytes([packet[off + 1], packet[off + 2]]),
            ),
            4 => (
                u16::from_le_bytes([packet[off], packet[off + 1]]),
                u16::from_le_bytes([packet[off + 2], packet[off + 3]]),
            ),
            _ => (1, u16::from_le_bytes([packet[off], packet[off + 1]])),
        };
        let dist_raw = dist_raw & 0xFFFC;
        let distance_mm = f32::from(dist_raw) / 4.0;
        let mut angle = start_angle + step * i as f32;
        if angle > 360.0 {
            angle -= 360.0;
        }
        let is_valid = distance_mm > 0.0 && (node_bytes == 2 || quality > 0);
        points.push(ScanPoint {
            quality: quality.min(255) as u8,
            angle_deg: angle,
            distance_mm,
            is_sync: is_ring_start,
            is_valid,
        });
    }
    points
}

/// Try to parse one AA 55 scan packet from the front of `buf`.
pub fn try_parse_scan_packet(buf: &[u8]) -> Option<ParsedPacket> {
    if buf.len() < SCAN_PACKET_HEADER_SIZE {
        return None;
    }
    if buf[0] != SCAN_PACKET_HEAD[0] || buf[1] != SCAN_PACKET_HEAD[1] {
        return None;
    }
    let ct = buf[2];
    let count = usize::from(buf[3]);
    for width in SCAN_NODE_WIDTHS {
        let need = SCAN_PACKET_HEADER_SIZE + count.saturating_mul(width);
        if buf.len() < need {
            continue;
        }
        if packet_checksum_ok(&buf[..need], count, width) {
            return Some(ParsedPacket {
                ct,
                points: decode_nodes(buf, count, width),
                consumed: need,
            });
        }
    }
    None
}

/// Rotation frequency in rpm from the ring-start CT byte (CT[7:1] / 10 Hz).
pub fn rpm_from_ct(ct: u8) -> f32 {
    (f32::from(ct >> 1) / 10.0) * 60.0
}
