use serde::{Deserialize, Deserializer, de::Error};

#[derive(Debug, Clone, Deserialize)]
pub struct MouseConfig {
    pub name: String,

    #[serde(deserialize_with = "deserialize_hex")]
    pub vid: u16,

    #[serde(deserialize_with = "deserialize_hex")]
    pub pid: u16,

    #[serde(deserialize_with = "deserialize_hex")]
    pub usage_page: u16,

    #[serde(deserialize_with = "deserialize_hex")]
    pub usage: u16,

    pub interface_num: i32,
}

pub fn load() -> Result<Vec<MouseConfig>, serde_json::Error> {
    const DATA: &str = include_str!("../../config/devices.json");

    serde_json::from_str(DATA)
}

fn deserialize_hex<'de, D>(deserializer: D) -> Result<u16, D::Error>
where
    D: Deserializer<'de>,
{
    let value = String::deserialize(deserializer)?;

    let hex = value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
        .unwrap_or(&value);

    u16::from_str_radix(hex, 16).map_err(D::Error::custom)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID_CONFIG: &str = r#"
    [
        {
            "name": "MCHOSE AX5 V2",
            "vid": "0x5253",
            "pid": "0x1020",
            "usage_page": "0xFF01",
            "usage": "0x0001",
            "interface_num": 2
        }
    ]
    "#;

    fn parse(json: &str) -> Result<Vec<MouseConfig>, serde_json::Error> {
        serde_json::from_str(json)
    }

    #[test]
    fn deserialize_valid_config() {
        let configs = parse(VALID_CONFIG).unwrap();

        assert_eq!(configs.len(), 1);

        let cfg = &configs[0];

        assert_eq!(cfg.name, "MCHOSE AX5 V2");
        assert_eq!(cfg.vid, 0x5253);
        assert_eq!(cfg.pid, 0x1020);
        assert_eq!(cfg.usage_page, 0xFF01);
        assert_eq!(cfg.usage, 0x0001);
        assert_eq!(cfg.interface_num, 2);
    }

    #[test]
    fn deserialize_invalid_hex() {
        let json = VALID_CONFIG.replace("0x5253", "0xG123");

        assert!(parse(&json).is_err());
    }

    #[test]
    fn deserialize_hex_overflow() {
        let json = VALID_CONFIG.replace("0x5253", "0x10000");

        assert!(parse(&json).is_err());
    }

    #[test]
    fn deserialize_max_u16() {
        let json = VALID_CONFIG.replace("0x5253", "0xFFFF");

        let configs = parse(&json).unwrap();

        assert_eq!(configs[0].vid, u16::MAX);
    }

    #[test]
    fn deserialize_missing_required_field() {
        let json = VALID_CONFIG.replace(r#""interface_num": 2"#, r#""other_field": 2"#);

        assert!(parse(&json).is_err());
    }

    #[test]
    fn deserialize_empty_list() {
        let configs = parse("[]").unwrap();

        assert!(configs.is_empty());
    }

    #[test]
    fn load_embedded_config() {
        let configs = load().expect("embedded devices.json must be valid");

        assert!(
            !configs.is_empty(),
            "devices.json must contain at least one device"
        );
    }
}
