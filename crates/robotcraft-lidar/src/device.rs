//! Serial device access for YDLIDAR sensors (USB CP210x / CH340 adapters).

use crate::protocol::{
    self, AnsHeader, ParsedPacket, ScanPoint, BAUD_CANDIDATES, CMD_DEVICE_INFO, CMD_HEALTH,
    CMD_SCAN, CMD_STOP, RESP_HEADER_SIZE, RESP_TYPE_DEVICE_INFO, RESP_TYPE_HEALTH, RESP_TYPE_SCAN,
    SCAN_PACKET_HEADER_SIZE,
};
use serialport::{ClearBuffer, SerialPort, SerialPortType};
use std::fs::File;
use std::io::Write;
use std::time::{Duration, Instant};

pub const LIDAR_VIDS: [u16; 2] = [0x10C4, 0x1A86];

#[derive(Debug, Clone, PartialEq)]
pub struct DeviceInfo {
    pub model: u8,
    pub firmware_raw: u16,
    pub hardware: u8,
    pub serial: [u8; 16],
}

impl DeviceInfo {
    pub fn model_name(&self) -> &'static str {
        protocol::model_name(self.model)
    }
    pub fn firmware_major(&self) -> u8 {
        (self.firmware_raw >> 8) as u8
    }
    pub fn firmware_minor(&self) -> u8 {
        (self.firmware_raw & 0xFF) as u8
    }
    pub fn serial_hex(&self) -> String {
        self.serial.iter().map(|b| format!("{b:02x}")).collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Health {
    pub status: u8,
    pub error_code: u16,
}

impl Health {
    pub fn status_text(&self) -> &'static str {
        protocol::health_text(self.status)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScanSummary {
    pub points: Vec<ScanPoint>,
    pub point_count: usize,
    pub valid_count: usize,
    pub duration_ms: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub rpm: f32,
    pub points: Vec<ScanPoint>,
    pub point_count: usize,
    pub valid_count: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClipSummary {
    pub frames: usize,
    pub points: usize,
    pub valid_points: usize,
    pub duration_ms: f32,
    pub path: String,
}

/// Candidate serial ports, most likely first: CP210x/CH340 USB adapters, then
/// other USB serial ports. Non-USB (Bluetooth/legacy) ports are only offered
/// when no USB serial port exists at all - probing them stalls for seconds.
pub fn candidate_ports() -> Vec<String> {
    let mut preferred = Vec::new();
    let mut usb_others = Vec::new();
    let mut non_usb = Vec::new();
    if let Ok(ports) = serialport::available_ports() {
        for p in ports {
            match &p.port_type {
                SerialPortType::UsbPort(info) => {
                    if LIDAR_VIDS.contains(&info.vid) {
                        preferred.push(p.port_name.clone());
                    } else {
                        usb_others.push(p.port_name.clone());
                    }
                }
                _ => non_usb.push(p.port_name.clone()),
            }
        }
    }
    if !preferred.is_empty() || !usb_others.is_empty() {
        preferred.extend(usb_others);
        preferred
    } else {
        non_usb
    }
}

/// One open YDLIDAR connection with a packet read buffer.
pub struct Lidar {
    pub port_name: String,
    pub baud: u32,
    pub info: DeviceInfo,
    pub health: Health,
    port: Box<dyn SerialPort>,
    buf: Vec<u8>,
    lap_points: Vec<ScanPoint>,
    lap_ct: u8,
    lap_open: bool,
    streaming: bool,
}

fn send_cmd(port: &mut dyn SerialPort, cmd: u8) -> Result<(), String> {
    port.write_all(&[0xA5, cmd])
        .map_err(|e| format!("write failed: {e}"))
}

fn clear_input(port: &mut dyn SerialPort) {
    let _ = port.clear(ClearBuffer::Input);
}

fn read_exact_until(
    port: &mut dyn SerialPort,
    n: usize,
    deadline: Instant,
) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(n);
    let mut tmp = [0u8; 256];
    while out.len() < n {
        if Instant::now() >= deadline {
            return Err(format!(
                "timed out reading from LiDAR (wanted {n} bytes, got {})",
                out.len()
            ));
        }
        let want = (n - out.len()).min(tmp.len());
        match port.read(&mut tmp[..want]) {
            Ok(0) => continue,
            Ok(k) => out.extend_from_slice(&tmp[..k]),
            Err(ref e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                ) =>
            {
                continue
            }
            Err(e) => return Err(format!("read failed: {e}")),
        }
    }
    Ok(out)
}

/// Read a scan-answer descriptor, resyncing on A5 5A. After a scan stop the
/// sensor can still flush a few AA 55 packets; those must be skipped instead of
/// being mistaken for the descriptor.
fn read_scan_descriptor(port: &mut dyn SerialPort, deadline: Instant) -> Result<AnsHeader, String> {
    let mut prev: Option<u8> = None;
    loop {
        let b = read_exact_until(port, 1, deadline)?[0];
        if prev == Some(0xA5) && b == 0x5A {
            let rest = read_exact_until(port, RESP_HEADER_SIZE - 2, deadline)?;
            let mut raw = vec![0xA5u8, 0x5A];
            raw.extend_from_slice(&rest);
            if let Ok(hdr) = protocol::parse_ans_header(&raw) {
                if hdr.kind == RESP_TYPE_SCAN {
                    return Ok(hdr);
                }
            }
            prev = None;
            continue;
        }
        prev = Some(b);
    }
}

/// Wait for an A5 5A answer of `expected_kind`, skipping any stray scan stream
/// bytes (a sensor left streaming after an aborted session flushes AA 55
/// packets that would otherwise be mistaken for a header). Resyncs until the
/// deadline.
fn read_ans_synced(
    port: &mut dyn SerialPort,
    expected_kind: u8,
    deadline: Instant,
) -> Result<(AnsHeader, Vec<u8>), String> {
    let mut prev: Option<u8> = None;
    loop {
        let b = read_exact_until(port, 1, deadline)?[0];
        if prev == Some(0xA5) && b == 0x5A {
            let rest = read_exact_until(port, RESP_HEADER_SIZE - 2, deadline)?;
            let mut raw = vec![0xA5u8, 0x5A];
            raw.extend_from_slice(&rest);
            if let Ok(hdr) = protocol::parse_ans_header(&raw) {
                if hdr.kind == expected_kind && hdr.size <= 512 {
                    let payload = if hdr.size > 0 {
                        read_exact_until(port, hdr.size, deadline)?
                    } else {
                        Vec::new()
                    };
                    return Ok((hdr, payload));
                }
            }
            prev = None;
            continue;
        }
        prev = Some(b);
    }
}

impl Lidar {
    /// Open the sensor: probe an explicit port (if given) or auto-discover a USB
    /// adapter across the common YDLIDAR baud rates.
    pub fn open_auto(port_hint: Option<&str>, io_timeout: Duration) -> Result<Lidar, String> {
        let hint = port_hint
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let candidates = match &hint {
            Some(p) => vec![p.clone()],
            None => candidate_ports(),
        };
        if candidates.is_empty() {
            return Err(
                "No serial ports found. Plug the YDLIDAR USB adapter in; on Windows install the Silicon Labs CP210x driver if no COM port appears."
                    .to_string(),
            );
        }
        let mut last_err = String::new();
        for port_name in &candidates {
            for baud in BAUD_CANDIDATES {
                match Self::open_at(port_name, baud, io_timeout) {
                    Ok(lidar) => return Ok(lidar),
                    Err(e) => last_err = e,
                }
            }
        }
        Err(format!(
            "No YDLIDAR answered on {:?} (bauds {:?}): {last_err}",
            candidates, BAUD_CANDIDATES
        ))
    }

    fn open_at(port_name: &str, baud: u32, io_timeout: Duration) -> Result<Lidar, String> {
        let mut port = serialport::new(port_name, baud)
            .timeout(io_timeout)
            .open()
            .map_err(|e| format!("cannot open {port_name} @{baud}: {e}"))?;
        clear_input(port.as_mut());
        send_cmd(port.as_mut(), CMD_STOP)?;
        std::thread::sleep(Duration::from_millis(150));
        clear_input(port.as_mut());

        let deadline = Instant::now() + Duration::from_millis(1500).max(io_timeout * 4);
        send_cmd(port.as_mut(), CMD_DEVICE_INFO)?;
        let (_h, payload) = read_ans_synced(port.as_mut(), RESP_TYPE_DEVICE_INFO, deadline)?;
        let (model, fw, hw, serial) = protocol::parse_device_info(&payload)?;
        let info = DeviceInfo {
            model,
            firmware_raw: fw,
            hardware: hw,
            serial,
        };

        let deadline = Instant::now() + Duration::from_millis(1500).max(io_timeout * 4);
        send_cmd(port.as_mut(), CMD_HEALTH)?;
        let (_h, hpayload) = read_ans_synced(port.as_mut(), RESP_TYPE_HEALTH, deadline)?;
        let (status, error_code) = protocol::parse_health(&hpayload);
        let health = Health { status, error_code };

        let _ = port.clear(ClearBuffer::Input);
        Ok(Lidar {
            port_name: port_name.to_string(),
            baud,
            info,
            health,
            port,
            buf: Vec::new(),
            lap_points: Vec::new(),
            lap_ct: 0,
            lap_open: false,
            streaming: false,
        })
    }

    fn fill_to(&mut self, n: usize, deadline: Instant) -> Result<(), String> {
        while self.buf.len() < n {
            if Instant::now() >= deadline {
                return Err(
                    "Timed out waiting for LiDAR scan data. Check the LiDAR is powered and in scan mode."
                        .to_string(),
                );
            }
            let mut tmp = [0u8; 512];
            let want = (n - self.buf.len()).min(tmp.len());
            match self.port.read(&mut tmp[..want]) {
                Ok(0) => continue,
                Ok(k) => self.buf.extend_from_slice(&tmp[..k]),
                Err(ref e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                    ) =>
                {
                    continue
                }
                Err(e) => return Err(format!("read failed: {e}")),
            }
        }
        Ok(())
    }

    fn read_packet(&mut self, deadline: Instant) -> Result<ParsedPacket, String> {
        loop {
            self.fill_to(SCAN_PACKET_HEADER_SIZE, deadline)?;
            if self.buf[0] != protocol::SCAN_PACKET_HEAD[0]
                || self.buf[1] != protocol::SCAN_PACKET_HEAD[1]
            {
                self.buf.remove(0);
                continue;
            }
            let count = usize::from(self.buf[3]);
            let mut parsed: Option<ParsedPacket> = None;
            for width in [2usize, 3, 4] {
                let need = SCAN_PACKET_HEADER_SIZE + count.saturating_mul(width);
                if self.buf.len() < need {
                    self.fill_to(need, deadline)?;
                }
                if let Some(p) = protocol::try_parse_scan_packet(&self.buf) {
                    parsed = Some(p);
                    break;
                }
            }
            match parsed {
                Some(p) => {
                    self.buf.drain(..p.consumed);
                    return Ok(p);
                }
                None => {
                    // bad checksum: resync on the next AA 55
                    self.buf.drain(..2.min(self.buf.len()));
                }
            }
        }
    }

    /// Point of this LiDAR port (for status JSON).
    pub fn port(&self) -> &str {
        &self.port_name
    }

    /// Start continuous scanning (stop, flush, scan, read the 0x81 answer).
    pub fn start_stream(&mut self) -> Result<(), String> {
        send_cmd(self.port.as_mut(), CMD_STOP)?;
        std::thread::sleep(Duration::from_millis(50));
        clear_input(self.port.as_mut());
        self.buf.clear();
        self.lap_points.clear();
        self.lap_open = false;
        self.streaming = false;
        send_cmd(self.port.as_mut(), CMD_SCAN)?;
        let deadline = Instant::now() + Duration::from_secs(2);
        let hdr = read_scan_descriptor(self.port.as_mut(), deadline)?;
        if hdr.kind != RESP_TYPE_SCAN {
            return Err(format!(
                "expected scan response (0x81), got 0x{:02x}",
                hdr.kind
            ));
        }
        self.streaming = true;
        Ok(())
    }

    /// Next complete rotation frame. Requires `start_stream()` first.
    pub fn next_frame(&mut self, timeout: Duration) -> Result<Frame, String> {
        let deadline = Instant::now() + timeout;
        loop {
            let pkt = self.read_packet(deadline)?;
            if (pkt.ct & 1) == 1 {
                if self.lap_open && !self.lap_points.is_empty() {
                    let pts = std::mem::take(&mut self.lap_points);
                    let frame = make_frame(self.lap_ct, pts);
                    self.lap_points = pkt.points;
                    self.lap_ct = pkt.ct;
                    self.lap_open = true;
                    return Ok(frame);
                }
                self.lap_open = true;
                self.lap_ct = pkt.ct;
            }
            self.lap_points.extend(pkt.points);
        }
    }

    /// Stop streaming and send the motor stop command.
    pub fn stop_stream(&mut self) {
        let _ = send_cmd(self.port.as_mut(), CMD_STOP);
        self.streaming = false;
    }

    /// Single 360-degree scan. Captures until the next ring-start packet or timeout.
    pub fn scan_once(&mut self, timeout: Duration) -> Result<ScanSummary, String> {
        let start = Instant::now();
        let deadline = start + timeout;
        send_cmd(self.port.as_mut(), CMD_STOP)?;
        std::thread::sleep(Duration::from_millis(50));
        clear_input(self.port.as_mut());
        self.buf.clear();
        self.lap_points.clear();
        self.lap_open = false;
        send_cmd(self.port.as_mut(), CMD_SCAN)?;
        let hdr_deadline =
            Instant::now() + Duration::from_secs(2).min(timeout.max(Duration::from_millis(500)));
        let hdr = read_scan_descriptor(self.port.as_mut(), hdr_deadline)?;
        if hdr.kind != RESP_TYPE_SCAN {
            return Err(format!(
                "expected scan response (0x81), got 0x{:02x}",
                hdr.kind
            ));
        }

        let mut points: Vec<ScanPoint> = Vec::new();
        let mut lap_started = false;
        loop {
            if Instant::now() >= deadline {
                break;
            }
            match self.read_packet(deadline) {
                Ok(pkt) => {
                    if (pkt.ct & 1) == 1 {
                        if lap_started {
                            break;
                        }
                        lap_started = true;
                    }
                    points.extend(pkt.points);
                }
                Err(_) => {
                    if Instant::now() >= deadline {
                        break;
                    }
                }
            }
        }
        let _ = send_cmd(self.port.as_mut(), CMD_STOP);
        if points.is_empty() {
            return Err(
                "Timed out waiting for LiDAR scan data. Check the LiDAR is powered and in scan mode."
                    .to_string(),
            );
        }
        let valid_count = points.iter().filter(|p| p.is_valid).count();
        Ok(ScanSummary {
            point_count: points.len(),
            valid_count,
            duration_ms: start.elapsed().as_secs_f32() * 1000.0,
            points,
        })
    }

    /// Record continuous rotations for `duration` into a JSONL clip file.
    pub fn record_clip(
        &mut self,
        duration: Duration,
        path: &std::path::Path,
    ) -> Result<ClipSummary, String> {
        self.start_stream()?;
        let mut file =
            File::create(path).map_err(|e| format!("cannot create {}: {e}", path.display()))?;
        let start = Instant::now();
        let deadline = start + duration;
        let mut frames = 0usize;
        let mut points = 0usize;
        let mut valid_points = 0usize;
        let mut seq = 0u64;
        while Instant::now() < deadline {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let frame = match self.next_frame(remaining.max(Duration::from_millis(200))) {
                Ok(f) => f,
                Err(_) => {
                    if Instant::now() >= deadline {
                        break;
                    }
                    continue;
                }
            };
            seq += 1;
            frames += 1;
            points += frame.point_count;
            valid_points += frame.valid_count;
            let pts: Vec<serde_json::Value> = frame
                .points
                .iter()
                .map(|p| {
                    serde_json::json!([
                        (p.angle_deg * 100.0).round() / 100.0,
                        (p.distance_mm * 10.0).round() / 10.0,
                        p.quality,
                        u8::from(p.is_valid),
                        u8::from(p.is_sync)
                    ])
                })
                .collect();
            let line = serde_json::json!({"seq": seq, "rpm": frame.rpm, "points": pts});
            let _ = writeln!(file, "{line}");
        }
        let _ = file.flush();
        self.stop_stream();
        Ok(ClipSummary {
            frames,
            points,
            valid_points,
            duration_ms: start.elapsed().as_secs_f32() * 1000.0,
            path: path.display().to_string(),
        })
    }
}

pub fn make_frame(ct: u8, points: Vec<ScanPoint>) -> Frame {
    let valid_count = points.iter().filter(|p| p.is_valid).count();
    Frame {
        rpm: protocol::rpm_from_ct(ct),
        point_count: points.len(),
        valid_count,
        points,
    }
}

/// One-shot zone check on an already-open device.
pub fn check_zones(
    lidar: &mut Lidar,
    zones: &[crate::zones::Zone],
    timeout: Duration,
) -> Result<(Vec<crate::zones::ZoneState>, usize), String> {
    let scan = lidar.scan_once(timeout)?;
    Ok((
        crate::zones::evaluate_zones(&scan.points, zones),
        scan.point_count,
    ))
}
