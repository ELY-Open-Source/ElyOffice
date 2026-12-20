//! Kernel-free parts of a full-screen show.

use std::rc::Rc;

use ely_platform::AppId;
use gpui::{Bounds, Keystroke, Pixels, PlatformDisplay, Window, WindowBounds, WindowOptions, px};

/// Page numbers past this many digits are not typed.
pub const DIGITS: usize = 6;

/// What a show key does.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Next,
    Previous,
    First,
    Last,
    /// Goes to number, counted from one.
    Jump(usize),
    Digit(char),
    Clear,
    Black,
    Laser,
    Close,
}

/// The step `keystroke` takes, with `typed` digits so far.
pub fn step(keystroke: &Keystroke, typed: &str) -> Option<Step> {
    let held = &keystroke.modifiers;
    if held.platform || held.control || held.alt || held.function {
        return None;
    }
    Some(match keystroke.key.as_str() {
        "right" | "down" | "space" | "pagedown" | "n" => Step::Next,
        "enter" if typed.is_empty() => Step::Next,
        "enter" => Step::Jump(typed.parse().ok()?),
        "left" | "up" | "pageup" | "backspace" | "p" => Step::Previous,
        "home" => Step::First,
        "end" => Step::Last,
        "b" | "." => Step::Black,
        "l" => Step::Laser,
        "escape" if !typed.is_empty() => Step::Clear,
        "escape" => Step::Close,
        digit if digit.len() == 1 && digit.chars().all(|c| c.is_ascii_digit()) => {
            Step::Digit(digit.chars().next()?)
        }
        _ => return None,
    })
}

/// The largest `page` size within `room`.
pub fn fit(page: (f32, f32), room: (Pixels, Pixels)) -> (Pixels, Pixels) {
    let scale = (f32::from(room.0) / page.0).min(f32::from(room.1) / page.1);
    (px(page.0 * scale), px(page.1 * scale))
}

/// `m:ss`, or `h:mm:ss` past an hour.
pub fn clock(seconds: u64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    match h {
        0 => format!("{m}:{s:02}"),
        _ => format!("{h}:{m:02}:{s:02}"),
    }
}

/// Indices of the audience's screen and the presenter's.
pub fn pick(origins: &[(f32, f32)], own: Option<usize>) -> Option<(usize, Option<usize>)> {
    let mut order: Vec<usize> = (0..origins.len()).collect();
    order.sort_by(|a, b| {
        let (a, b) = (origins[*a], origins[*b]);
        a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
    });
    let other = order.into_iter().find(|at| Some(*at) != own);
    match (own.filter(|own| *own < origins.len()), other) {
        (Some(own), Some(other)) => Some((other, Some(own))),
        (Some(own), None) => Some((own, None)),
        (None, other) => other.map(|other| (other, None)),
    }
}

/// macOS covers its menu bar and Dock by simple fullscreen.
pub const SIMPLE: bool = cfg!(target_os = "macos");

/// A show window on `display`, for `app`.
pub fn options(display: &Rc<dyn PlatformDisplay>, app: AppId) -> WindowOptions {
    let area: Bounds<Pixels> = display.bounds();
    WindowOptions {
        window_bounds: Some(match SIMPLE {
            true => WindowBounds::Windowed(area),
            false => WindowBounds::Fullscreen(area),
        }),
        display_id: Some(display.id()),
        titlebar: None,
        focus: true,
        app_id: Some(app.slug().into()),
        ..Default::default()
    }
}

/// Hides the menu bar and Dock over a macOS show.
pub fn cover(window: &mut Window) {
    if SIMPLE {
        window.toggle_simple_fullscreen();
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Keystroke, px};

    use super::{Step, clock, fit, pick, step};

    fn key(text: &'static str) -> Keystroke {
        Keystroke::parse(text).expect("a keystroke")
    }

    #[test]
    fn keys_turn_jump_black_point_and_close() {
        for (text, typed, wanted) in [
            ("right", "", Some(Step::Next)),
            ("space", "", Some(Step::Next)),
            ("enter", "", Some(Step::Next)),
            ("pageup", "", Some(Step::Previous)),
            ("backspace", "", Some(Step::Previous)),
            ("home", "", Some(Step::First)),
            ("end", "", Some(Step::Last)),
            ("7", "", Some(Step::Digit('7'))),
            ("enter", "12", Some(Step::Jump(12))),
            ("b", "", Some(Step::Black)),
            (".", "", Some(Step::Black)),
            ("l", "", Some(Step::Laser)),
            ("escape", "3", Some(Step::Clear)),
            ("escape", "", Some(Step::Close)),
            ("cmd-right", "", None),
            ("ctrl-l", "", None),
            ("x", "", None),
        ] {
            assert_eq!(step(&key(text), typed), wanted, "{text} after {typed:?}");
        }
    }

    #[test]
    fn the_audience_takes_another_screen_and_the_presenter_this_one() {
        assert_eq!(pick(&[], None), None, "no screens, no show");
        assert_eq!(pick(&[(0.0, 0.0)], Some(0)), Some((0, None)));
        assert_eq!(pick(&[(0.0, 0.0)], None), Some((0, None)));
        let two = [(1920.0, 0.0), (0.0, 0.0)];
        assert_eq!(pick(&two, Some(1)), Some((0, Some(1))));
        assert_eq!(pick(&two, Some(0)), Some((1, Some(0))));
        let three = [(1920.0, 0.0), (0.0, 0.0), (-1920.0, 0.0)];
        assert_eq!(
            pick(&three, Some(1)),
            Some((2, Some(1))),
            "the leftmost other"
        );
    }

    #[test]
    fn a_show_window_covers_its_display_on_every_platform() {
        let cx = gpui::TestAppContext::single();
        cx.update(|cx| {
            let display = cx.primary_display().expect("a display");
            let options = super::options(&display, ely_platform::AppId::Show);
            let area = display.bounds();
            let want = match cfg!(target_os = "macos") {
                true => gpui::WindowBounds::Windowed(area),
                false => gpui::WindowBounds::Fullscreen(area),
            };
            assert_eq!(options.window_bounds, Some(want));
            assert_eq!(options.display_id, Some(display.id()));
            assert_eq!(options.app_id.as_deref(), Some("ely-show"));
            assert!(options.titlebar.is_none() && options.focus);
        });
    }

    #[test]
    fn pages_fit_and_the_clock_reads() {
        let (w, h) = fit((612.0, 792.0), (px(1920.0), px(1080.0)));
        assert_eq!(h, px(1080.0), "a portrait page fills the height");
        assert!((f32::from(w) - 834.5).abs() < 0.1, "{w:?}");
        let read = (clock(59), clock(61), clock(3661));
        assert_eq!(read, ("0:59".into(), "1:01".into(), "1:01:01".into()));
    }
}
