//! Curated modern minimalist palettes, in light and dark variants.

use ely_gpui_component::theme::{Mix as _, Mode, Palette, contrast};
use ely_platform::settings::ThemePreset;
use gpui::{Hsla, hsla, rgb};

const TEXT: f32 = 4.5;
const MARK: f32 = 3.0;
const BLACK: Hsla = hsla(0.0, 0.0, 0.0, 1.0);
const WHITE: Hsla = hsla(0.0, 0.0, 1.0, 1.0);

struct Spec {
    bg: u32,
    fg: u32,
    accent: u32,
    red: u32,
    green: u32,
    yellow: u32,
    blue: u32,
    magenta: u32,
    cyan: u32,
}

fn spec(preset: ThemePreset, mode: Mode) -> Option<Spec> {
    Some(match (preset, mode) {
        (ThemePreset::Default, _) => return None,
        (ThemePreset::Paper, Mode::Light) => Spec {
            bg: 0xF9F8F5,
            fg: 0x1D1B18,
            accent: 0xBF4E28,
            red: 0xC13B2A,
            green: 0x2E7348,
            yellow: 0x9C6514,
            blue: 0x2F5E9A,
            magenta: 0x8A3E78,
            cyan: 0x1F7178,
        },
        (ThemePreset::Paper, Mode::Dark) => Spec {
            bg: 0x23211E,
            fg: 0xECE8E1,
            accent: 0xDF7A57,
            red: 0xE57368,
            green: 0x7BC18F,
            yellow: 0xE1B066,
            blue: 0x7BA7DC,
            magenta: 0xCA8BC0,
            cyan: 0x6BB9BE,
        },
        (ThemePreset::Nordic, Mode::Light) => Spec {
            bg: 0xF4F6F9,
            fg: 0x1E2734,
            accent: 0x2F669E,
            red: 0xB83C4A,
            green: 0x2D7659,
            yellow: 0x996B1D,
            blue: 0x2F669E,
            magenta: 0x7D4F8E,
            cyan: 0x247488,
        },
        (ThemePreset::Nordic, Mode::Dark) => Spec {
            bg: 0x232832,
            fg: 0xE6EBF2,
            accent: 0x7DA3C9,
            red: 0xDF7A84,
            green: 0x83BE9D,
            yellow: 0xDFBA76,
            blue: 0x7DA3C9,
            magenta: 0xB893C7,
            cyan: 0x77B9C7,
        },
        (ThemePreset::Sage, Mode::Light) => Spec {
            bg: 0xF5F7F4,
            fg: 0x1D2420,
            accent: 0x2B7356,
            red: 0xB84038,
            green: 0x2B7356,
            yellow: 0x966B18,
            blue: 0x2F628E,
            magenta: 0x7D4D7B,
            cyan: 0x227275,
        },
        (ThemePreset::Sage, Mode::Dark) => Spec {
            bg: 0x202522,
            fg: 0xE5ECE7,
            accent: 0x6AB596,
            red: 0xDF7C74,
            green: 0x6AB596,
            yellow: 0xD8B468,
            blue: 0x78A6CC,
            magenta: 0xBE8FBB,
            cyan: 0x6DB8B9,
        },
        (ThemePreset::Graphite, Mode::Light) => Spec {
            bg: 0xF6F6F7,
            fg: 0x161618,
            accent: 0x2E2E32,
            red: 0xB93838,
            green: 0x2B7349,
            yellow: 0x966816,
            blue: 0x335F9B,
            magenta: 0x7A4988,
            cyan: 0x246F7A,
        },
        (ThemePreset::Graphite, Mode::Dark) => Spec {
            bg: 0x202023,
            fg: 0xECECF0,
            accent: 0xD0D0D6,
            red: 0xE07575,
            green: 0x78BD92,
            yellow: 0xDBB369,
            blue: 0x7FA6DA,
            magenta: 0xBD8EC8,
            cyan: 0x6FB7C1,
        },
        (ThemePreset::Indigo, Mode::Light) => Spec {
            bg: 0xF6F7FB,
            fg: 0x191B26,
            accent: 0x4B44D6,
            red: 0xBD384B,
            green: 0x297556,
            yellow: 0x986918,
            blue: 0x3A5BC7,
            magenta: 0x8244A3,
            cyan: 0x1F718A,
        },
        (ThemePreset::Indigo, Mode::Dark) => Spec {
            bg: 0x20222E,
            fg: 0xE9EBF4,
            accent: 0x858DF8,
            red: 0xE47686,
            green: 0x74BE9C,
            yellow: 0xDEB56B,
            blue: 0x80A0EE,
            magenta: 0xBE8BD8,
            cyan: 0x6BB7CE,
        },
    })
}

fn color(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// Preview colors `(bg, surface, accent)` for the theme picker.
pub fn swatch(preset: ThemePreset, mode: Mode) -> (Hsla, Hsla, Hsla) {
    let palette = palette(preset, mode).unwrap_or_else(|| match mode {
        Mode::Light => Palette::light(false),
        Mode::Dark => Palette::dark(false),
    });
    (palette.bg, palette.surface, palette.accent)
}

/// Built palette for `preset` and `mode`; None uses Ely's built-in.
pub fn palette(preset: ThemePreset, mode: Mode) -> Option<Palette> {
    let spec = spec(preset, mode)?;
    Some(build(spec, mode))
}

fn lift(color: Hsla, grounds: &[Hsla], via: Hsla, extreme: Hsla, need: f32) -> Hsla {
    let toward = |from: Hsla, to: Hsla, start: u32| {
        (start..=20).map(move |step| from.mix(&to, step as f32 / 20.0))
    };
    toward(color, via, 0)
        .chain(toward(via, extreme, 1))
        .find(|candidate| grounds.iter().all(|g| contrast(*candidate, *g) >= need))
        .unwrap_or(extreme)
}

fn build(spec: Spec, mode: Mode) -> Palette {
    let mut p = match mode {
        Mode::Light => Palette::light(false),
        Mode::Dark => Palette::dark(false),
    };
    let (bg, raw_fg, accent) = (color(spec.bg), color(spec.fg), color(spec.accent));
    let (red, green, yellow, blue, magenta, cyan) = (
        color(spec.red),
        color(spec.green),
        color(spec.yellow),
        color(spec.blue),
        color(spec.magenta),
        color(spec.cyan),
    );
    let (surface, overlay, sunken, hover, active, border, border_strong) = match mode {
        Mode::Light => (
            bg.mix(&WHITE, 0.58),
            bg.mix(&WHITE, 0.78),
            bg.mix(&raw_fg, 0.045),
            bg.mix(&raw_fg, 0.06),
            bg.mix(&raw_fg, 0.11),
            bg.mix(&raw_fg, 0.12),
            bg.mix(&raw_fg, 0.26),
        ),
        Mode::Dark => (
            bg.mix(&raw_fg, 0.045),
            bg.mix(&raw_fg, 0.075),
            bg.mix(&BLACK, 0.16),
            bg.mix(&raw_fg, 0.08),
            bg.mix(&raw_fg, 0.14),
            bg.mix(&raw_fg, 0.14),
            bg.mix(&raw_fg, 0.28),
        ),
    };
    let grounds = [bg, surface, overlay, sunken, hover, active];
    let worst = |c: Hsla| grounds.iter().map(|g| contrast(c, *g)).fold(f32::MAX, f32::min);
    let extreme = if worst(WHITE) > worst(BLACK) { WHITE } else { BLACK };
    let fg = lift(raw_fg, &grounds, extreme, extreme, TEXT);
    let lifted = |c: Hsla, on: &[Hsla], need: f32| lift(c, on, fg, extreme, need);
    let text = |c: Hsla| lifted(c, &grounds, TEXT);

    p.bg = bg;
    (p.surface, p.overlay, p.sunken, p.hover, p.active) = (surface, overlay, sunken, hover, active);
    (p.border, p.border_strong) = (border, border_strong);
    p.fg = fg;
    p.fg_muted = text(fg.mix(&bg, 0.28));
    p.fg_subtle = text(fg.mix(&bg, 0.44));
    p.fg_disabled = fg.mix(&bg, 0.62);
    p.accent = accent;
    p.on_accent = if contrast(WHITE, accent) > contrast(BLACK, accent) { WHITE } else { BLACK };
    let away = if p.on_accent == WHITE { BLACK } else { WHITE };
    p.accent_hover = [accent.mix(&away, 0.12), accent.mix(&fg, 0.12)]
        .into_iter()
        .find(|candidate| contrast(p.on_accent, *candidate) >= TEXT)
        .unwrap_or(accent);
    p.focus = lifted(accent, &[bg, surface], MARK);
    p.link = text(accent);
    p.selection = Hsla { a: 0.24, ..accent };
    p.success_subtle = bg.mix(&green, 0.14);
    p.warning_subtle = bg.mix(&yellow, 0.14);
    p.danger_subtle = bg.mix(&red, 0.14);
    p.info_subtle = bg.mix(&blue, 0.14);
    p.success = lifted(green, &[bg, p.success_subtle], TEXT);
    p.warning = lifted(yellow, &[bg, p.warning_subtle], TEXT);
    p.danger = lifted(red, &[bg, p.danger_subtle], TEXT);
    p.info = lifted(blue, &[bg, p.info_subtle], TEXT);
    p.tooltip_bg = fg;
    p.tooltip_fg = bg;
    p.chart = [accent, cyan, yellow, red, magenta, green, blue, fg.mix(&accent, 0.4)]
        .map(|hue| lifted(hue, &[bg], MARK));
    let s = &mut p.syntax;
    s.keyword = text(magenta);
    s.string = text(green);
    s.number = text(yellow);
    s.comment = p.fg_subtle;
    s.function = text(blue);
    s.type_name = text(yellow);
    s.constant = text(yellow);
    s.property = text(cyan);
    s.tag = text(red);
    s.attribute = text(yellow);
    s.operator = text(cyan);
    s.punctuation = p.fg_muted;
    s.variable = fg;
    p
}

#[cfg(test)]
mod tests {
    use ely_gpui_component::theme::{Mode, Syntax, contrast, over};
    use ely_platform::settings::ThemePreset;

    use super::{MARK, TEXT, palette};

    const SURFACES: &[&str] = &["bg", "surface", "sunken", "overlay", "hover", "active"];
    const PAIRS: &[(&str, &[&str])] = &[
        ("fg", SURFACES),
        ("fg_muted", SURFACES),
        ("fg_subtle", SURFACES),
        ("link", &["bg", "surface", "sunken"]),
        ("on_accent", &["accent", "accent_hover"]),
        ("tooltip_fg", &["tooltip_bg"]),
        ("success", &["bg", "success_subtle"]),
        ("warning", &["bg", "warning_subtle"]),
        ("danger", &["bg", "danger_subtle"]),
        ("info", &["bg", "info_subtle"]),
    ];

    #[test]
    fn every_preset_passes_contrast_in_light_and_dark() {
        for (preset, name) in ThemePreset::ALL {
            if preset == ThemePreset::Default {
                assert!(palette(preset, Mode::Light).is_none());
                assert!(palette(preset, Mode::Dark).is_none());
                continue;
            }
            for mode in [Mode::Light, Mode::Dark] {
                let p = palette(preset, mode).expect("preset builds");
                for (front, backs) in PAIRS {
                    for back in *backs {
                        let ground = p.token(back);
                        let ratio = contrast(over(p.token(front), ground), ground);
                        assert!(ratio >= TEXT, "{name} {mode:?}: {front} on {back} = {ratio:.2}");
                    }
                }
                for token in Syntax::NAMES {
                    for back in ["surface", "sunken", "hover"] {
                        let ground = p.token(back);
                        let ratio = contrast(over(p.syntax.token(token), ground), ground);
                        assert!(ratio >= TEXT, "{name} {mode:?}: syntax.{token} on {back} = {ratio:.2}");
                    }
                }
                for back in ["bg", "surface"] {
                    let ratio = contrast(p.focus, p.token(back));
                    assert!(ratio >= MARK, "{name} {mode:?}: focus on {back} = {ratio:.2}");
                }
            }
        }
    }
}
