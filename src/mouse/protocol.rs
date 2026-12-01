const FEATURE_REPORT_XOR_VALUE: u8 = 0xff;

#[derive(Debug, Clone, Copy)]
pub(super) struct FeatureReport {
    pub report_id: u8,
    pub command: u8,
    pub payload: [u8; 19],
}

#[derive(Debug, PartialEq, Eq)]
pub struct BatteryStatus {
    pub level: u8,
    pub charging: bool,
}

impl FeatureReport {
    pub(super) fn to_bytes(&self) -> [u8; 21] {
        let mut buf = [0u8; 21];

        buf[0] = self.report_id;
        buf[1] = self.command ^ FEATURE_REPORT_XOR_VALUE;

        for (idx, val) in self.payload.iter().enumerate() {
            buf[idx + 2] = val ^ FEATURE_REPORT_XOR_VALUE;
        }

        buf
    }
}

pub(super) fn decode_feature_report(raw: &[u8]) -> Vec<u8> {
    let mut decoded = raw.to_vec();

    for byte in decoded.iter_mut().skip(1) {
        *byte ^= FEATURE_REPORT_XOR_VALUE;
    }

    decoded
}

pub(super) fn parse_battery_status(decoded: &[u8]) -> Option<BatteryStatus> {
    if decoded.len() < 13 {
        return None;
    }

    if decoded[0] != 0x11 || decoded[1] != 0x06 {
        return None;
    }

    let vid = u16::from_le_bytes([decoded[2], decoded[3]]);
    let pid = u16::from_le_bytes([decoded[4], decoded[5]]);
    if vid == 0 || pid == 0 {
        return None;
    }

    let flags = decoded[10];

    // TODO: Add connection type label
    // Modes: 0 - usb, 1 - 2.4GHz, 2 - Bluetooth
    let connection_mode = flags & 0b0000_0111;

    let connected = connection_mode == 0 || (flags & 0b0000_1000) != 0;
    if !connected {
        return None;
    }

    let level = decoded[11];
    if level > 100 {
        return None;
    }

    let charging = decoded[12] != 0;

    Some(BatteryStatus { level, charging })
}
