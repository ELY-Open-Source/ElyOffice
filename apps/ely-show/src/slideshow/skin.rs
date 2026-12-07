//! Colors of what lies over a slide.

use std::sync::LazyLock;

use ely_gpui_component::theme::Palette;

// The audience sees one show, whatever the presenter's theme.
static DARK: LazyLock<Palette> = LazyLock::new(|| Palette::dark(false));

/// Ely's dark palette, the same on every system.
pub fn palette() -> &'static Palette {
    &DARK
}

#[cfg(test)]
mod tests {
    use ely_gpui_component::theme::Palette;

    #[test]
    fn overlays_take_ely_s_dark_palette() {
        let (fixed, dark, light) = (
            super::palette(),
            Palette::dark(false),
            Palette::light(false),
        );
        assert_eq!(
            (fixed.bg, fixed.surface, fixed.fg, fixed.focus),
            (dark.bg, dark.surface, dark.fg, dark.focus)
        );
        assert_ne!(
            fixed.surface, light.surface,
            "a light theme keeps the dark card"
        );
    }
}
