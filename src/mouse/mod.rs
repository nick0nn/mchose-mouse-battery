use std::thread::sleep;
use std::time::Duration;

pub mod config;
mod protocol;

pub use self::protocol::BatteryStatus;

use hidapi::{HidApi, HidDevice, HidError};

pub struct Mouse {
    cfg: config::MouseConfig,
    device: HidDevice,
}

impl Mouse {
    pub fn connect(configs: &[config::MouseConfig]) -> Result<Option<Self>, HidError> {
        let api = HidApi::new()?;

        for device in api.device_list() {
            let cfg = configs.iter().find(|mouse| {
                mouse.vid == device.vendor_id()
                    && mouse.pid == device.product_id()
                    && mouse.usage_page == device.usage_page()
                    && mouse.usage == device.usage()
                    && mouse.interface_num == device.interface_number()
            });

            if let Some(mc) = cfg {
                let mouse = Mouse {
                    cfg: mc.clone(),
                    device: device.open_device(&api)?,
                };
                return Ok(Some(mouse));
            }
        }
        Ok(None)
    }

    pub fn get_battery_status(&self) -> Result<Option<BatteryStatus>, HidError> {
        let raw = self.read_battery_raw()?;
        let decoded = protocol::decode_feature_report(&raw);
        let status = protocol::parse_battery_status(&decoded);

        tracing::debug!(
            pid = format_args!("0x{:04X}", self.cfg.pid),
            raw = ?raw,
            decoded = ?decoded,
            parsed = ?status,
            "Battery HID response"
        );

        Ok(protocol::parse_battery_status(&decoded))
    }

    fn read_battery_raw(&self) -> Result<Vec<u8>, HidError> {
        let report = protocol::FeatureReport {
            report_id: 0x11,
            command: 0x06,
            payload: [0; 19],
        };

        let mut request = [0xFFu8; 65];
        request[..21].copy_from_slice(&report.to_bytes());

        self.device.send_feature_report(&request)?;

        let mut response = [0u8; 65];
        response[0] = 0x11;

        sleep(Duration::from_millis(120));
        let n = self.device.get_feature_report(&mut response)?;

        Ok(response[..n].to_vec())
    }

    pub fn name(&self) -> String {
        self.cfg.name.clone()
    }
}
