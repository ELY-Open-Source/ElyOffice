//! Bundled themes, as Omarchy colors through the same mapping.

use ely_gpui_component::theme::{Mode, Palette};
use ely_platform::settings::ThemePreset;

/// The preset's colors, in Omarchy's `colors.toml` form.
fn colors(preset: ThemePreset, mode: Mode) -> Option<&'static str> {
    Some(match (preset, mode) {
        (ThemePreset::Default, _) => return None,
        (ThemePreset::Paper, Mode::Light) => {
            r##"
mode = "light"
background = "#F9F8F5"
foreground = "#1D1B18"
accent = "#BF4E28"
selection = "#EBCFC4"
red = "#C13B2A"
green = "#2E7348"
yellow = "#9C6514"
blue = "#2F5E9A"
magenta = "#8A3E78"
cyan = "#1F7178"
"##
        }
        (ThemePreset::Paper, Mode::Dark) => {
            r##"
mode = "dark"
background = "#272521"
foreground = "#ECE8E1"
accent = "#DF7A57"
selection = "#53392F"
red = "#E57368"
green = "#7BC18F"
yellow = "#E1B066"
blue = "#7BA7DC"
magenta = "#CA8BC0"
cyan = "#6BB9BE"
"##
        }
        (ThemePreset::Nordic, Mode::Light) => {
            r##"
mode = "light"
background = "#F4F6F9"
foreground = "#1E2734"
accent = "#2F669E"
selection = "#C5D3E3"
red = "#B83C4A"
green = "#2D7659"
yellow = "#996B1D"
blue = "#2F669E"
magenta = "#7D4F8E"
cyan = "#247488"
"##
        }
        (ThemePreset::Nordic, Mode::Dark) => {
            r##"
mode = "dark"
background = "#232832"
foreground = "#E6EBF2"
accent = "#7DA3C9"
selection = "#394656"
red = "#DF7A84"
green = "#83BE9D"
yellow = "#DFBA76"
blue = "#7DA3C9"
magenta = "#B893C7"
cyan = "#77B9C7"
"##
        }
        (ThemePreset::Sage, Mode::Light) => {
            r##"
mode = "light"
background = "#F5F7F4"
foreground = "#1D2420"
accent = "#2B7356"
selection = "#C5D7CE"
red = "#B84038"
green = "#2B7356"
yellow = "#966B18"
blue = "#2F628E"
magenta = "#7D4D7B"
cyan = "#227275"
"##
        }
        (ThemePreset::Sage, Mode::Dark) => {
            r##"
mode = "dark"
background = "#212723"
foreground = "#E5ECE7"
accent = "#6AB596"
selection = "#33483F"
red = "#DF7C74"
green = "#6AB596"
yellow = "#D8B468"
blue = "#78A6CC"
magenta = "#BE8FBB"
cyan = "#6DB8B9"
"##
        }
        (ThemePreset::Graphite, Mode::Light) => {
            r##"
mode = "light"
background = "#F6F6F7"
foreground = "#161618"
accent = "#2E2E32"
selection = "#C6C6C8"
red = "#B93838"
green = "#2B7349"
yellow = "#966816"
blue = "#335F9B"
magenta = "#7A4988"
cyan = "#246F7A"
"##
        }
        (ThemePreset::Graphite, Mode::Dark) => {
            r##"
mode = "dark"
background = "#252528"
foreground = "#ECECF0"
accent = "#D0D0D6"
selection = "#4E4E52"
red = "#E07575"
green = "#78BD92"
yellow = "#DBB369"
blue = "#7FA6DA"
magenta = "#BD8EC8"
cyan = "#6FB7C1"
"##
        }
        (ThemePreset::Indigo, Mode::Light) => {
            r##"
mode = "light"
background = "#F6F7FB"
foreground = "#191B26"
accent = "#4B44D6"
selection = "#CDCCF2"
red = "#BD384B"
green = "#297556"
yellow = "#986918"
blue = "#3A5BC7"
magenta = "#8244A3"
cyan = "#1F718A"
"##
        }
        (ThemePreset::Indigo, Mode::Dark) => {
            r##"
mode = "dark"
background = "#222531"
foreground = "#E9EBF4"
accent = "#858DF8"
selection = "#3A3D61"
red = "#E47686"
green = "#74BE9C"
yellow = "#DEB56B"
blue = "#80A0EE"
magenta = "#BE8BD8"
cyan = "#6BB7CE"
"##
        }
    })
}

/// The preset's palette; None keeps Ely's own.
pub fn palette(preset: ThemePreset, mode: Mode) -> Option<Palette> {
    let colors = colors(preset, mode)?;
    match super::omarchy::parse(colors, None, mode == Mode::Light) {
        Ok(theme) => Some(theme.palette),
        // The tests build every preset; this is never reached.
        Err(error) => {
            log::error!(
                "theme: preset {} {mode:?} did not build: {error:#}",
                preset.word()
            );
            None
        }
    }
}

/// Preview colors `(bg, surface, accent)` for the theme picker.
pub fn swatch(preset: ThemePreset, mode: Mode) -> (gpui::Hsla, gpui::Hsla, gpui::Hsla) {
    let palette = palette(preset, mode).unwrap_or_else(|| match mode {
        Mode::Light => Palette::light(false),
        Mode::Dark => Palette::dark(false),
    });
    (palette.bg, palette.surface, palette.accent)
}

#[cfg(test)]
mod tests;
