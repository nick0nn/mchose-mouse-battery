use std::error::Error;

use image::{Rgba, RgbaImage};
use tray_icon::Icon;

use crate::mouse::BatteryStatus;

const BATTERY_X: u32 = 110;
const BATTERY_Y: u32 = 165;
const BATTERY_WIDTH: u32 = 108;
const BATTERY_HEIGHT: u32 = 61;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum IconState {
    Unknown,
    Low,
    Medium,
    High,
}

pub(super) struct IconCache {
    unknown: Icon,
    low: Icon,
    medium: Icon,
    high: Icon,
}

impl IconState {
    pub fn from_status(status: Option<&BatteryStatus>) -> Self {
        match status {
            None => Self::Unknown,
            Some(status) => match status.level {
                0..=20 => Self::Low,
                21..50 => Self::Medium,
                _ => Self::High,
            },
        }
    }
}

impl IconCache {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let base =
            image::load_from_memory(include_bytes!("../../assets/mouse_base.png"))?.into_rgba8();

        Ok(Self {
            unknown: render_icon(&base, &IconState::Unknown)?,
            low: render_icon(&base, &IconState::Low)?,
            medium: render_icon(&base, &IconState::Medium)?,
            high: render_icon(&base, &IconState::High)?,
        })
    }

    pub fn get(&self, state: &IconState) -> Icon {
        match state {
            IconState::Low => self.low.clone(),
            IconState::Medium => self.medium.clone(),
            IconState::High => self.high.clone(),
            _ => self.unknown.clone(),
        }
    }
}

pub(super) fn render_icon(base: &RgbaImage, state: &IconState) -> Result<Icon, Box<dyn Error>> {
    let mut img = base.clone();

    let color = match state {
        IconState::Low => Rgba([239, 68, 68, 255]),
        IconState::Medium => Rgba([234, 179, 8, 255]),
        IconState::High => Rgba([34, 197, 94, 255]),
        _ => Rgba([128, 128, 128, 255]),
    };

    for y in BATTERY_Y..BATTERY_Y + BATTERY_HEIGHT {
        for x in BATTERY_X..BATTERY_X + BATTERY_WIDTH {
            img.put_pixel(x, y, color);
        }
    }

    let img = image::imageops::resize(&img, 32, 32, image::imageops::FilterType::Lanczos3);

    let (width, height) = img.dimensions();

    Ok(Icon::from_rgba(img.into_raw(), width, height)?)
}
