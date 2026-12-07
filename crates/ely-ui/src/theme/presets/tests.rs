use ely_gpui_component::theme::{Mode, contrast};
use ely_platform::settings::ThemePreset;
use gpui::{Hsla, rgb};

use super::palette;

#[test]
fn every_preset_builds_through_the_omarchy_mapping() {
    for (preset, name) in ThemePreset::ALL {
        for mode in [Mode::Light, Mode::Dark] {
            // The mapping refuses any color that misses its contrast.
            let built = palette(preset, mode);
            assert_eq!(
                built.is_some(),
                preset != ThemePreset::Default,
                "{name} {mode:?}"
            );
        }
    }
}

#[test]
fn no_dark_ground_is_darker_than_ely_s() {
    let ely: Hsla = rgb(0x252525).into();
    let black: Hsla = rgb(0x000000).into();
    for (preset, name) in ThemePreset::ALL
        .into_iter()
        .filter(|(preset, _)| *preset != ThemePreset::Default)
    {
        let bg = palette(preset, Mode::Dark).expect("a preset").bg;
        // Further from black reads lighter; no slack.
        assert!(
            contrast(bg, black) >= contrast(ely, black),
            "{name}: {bg:?} is darker than #252525"
        );
    }
}
