//! Colors of what lies over a slide.

use gpui::{Rgba, rgb};

// Fixed: a show looks alike on every system.
pub const SURFACE: u32 = 0x252527;
pub const HOVER: u32 = 0x2e2e30;
pub const BORDER: u32 = 0x3f3f41;
pub const FG: u32 = 0xf5f5f7;
pub const FG_MUTED: u32 = 0xbfbfc1;
pub const ACCENT: u32 = 0xff9f0a;
/// Digits on an alarm's orange or red.
pub const ON_ALARM: u32 = 0xffffff;

pub fn color(hex: u32) -> Rgba {
    rgb(hex)
}
