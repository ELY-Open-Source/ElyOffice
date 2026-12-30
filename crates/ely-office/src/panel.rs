//! Kernel-bound controls the property panels share.

use ely_gpui_component::{
    buttons::{Button, ToggleButton, ToggleItem},
    forms::{Choice, ColorPalette, ColorPicker, ColorSwatch, Combobox, TextInput},
    overlays::Popover,
    primitives::{IconName, Tooltip},
    theme::{ActiveTheme as _, ControlSize},
};
use ely_lok::show::Paint;
use ely_ui::settings::fonts;
use gpui::{
    AnyElement, App, Context, Entity, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Rgba, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    div, rgb,
};

mod size;
pub use size::size_box;

/// Palette colors, 0xRRGGBB.
pub const COLORS: [u32; 10] = [
    0x000000, 0x808080, 0xFF0000, 0xFF8000, 0xFFFF00, 0x00A933, 0x00FFFF, 0x2A6099, 0x800080,
    0xFFFFFF,
];

/// `color` as 0xRRGGBB.
pub fn rgb_of(color: Hsla) -> u32 {
    let Rgba { r, g, b, .. } = Rgba::from(color);
    let byte = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u32;
    (byte(r) << 16) | (byte(g) << 8) | byte(b)
}

/// A panel that edits one document through table commands.
pub trait Panel: Sized + 'static {
    /// The kernel's state for `uno`.
    fn state(&self, uno: &str, cx: &App) -> Option<SharedString>;
    /// Runs table command `id` on the document.
    fn run(&mut self, id: &str, values: &[&str], cx: &mut Context<Self>);
    /// Why a command is off; `why` unless overruled.
    fn why<'a>(&self, why: &'a str) -> &'a str {
        why
    }
    /// Reads the kernel's font list again (#183).
    fn refresh_fonts(&mut self, cx: &mut Context<Self>);
}

fn text(cx: &App, key: &str) -> SharedString {
    ely_ui::i18n::text(cx, key, &[])
}

/// The kernel command behind a mapped one.
pub fn uno_of(command: &str) -> &'static str {
    ely_lok::commands::find(command)
        .expect("a table command")
        .uno
}

/// Runs `command` with `values` through `panel`.
pub fn send<P: Panel>(panel: &Entity<P>, command: &'static str, values: &[&str], cx: &mut App) {
    panel.update(cx, |panel, cx| panel.run(command, values, cx));
}

/// A kernel-lit toggle; `why` explains it when disabled.
pub fn toggle<P: Panel>(
    panel: &P,
    command: &'static str,
    (icon, label): (Option<IconName>, &str),
    (tip, why): (&str, &str),
    cx: &Context<P>,
) -> AnyElement {
    let this = cx.entity();
    let why = panel.why(why);
    let state = panel.state(uno_of(command), cx);
    let mut item = ToggleItem::new(command);
    if let Some(icon) = icon {
        item = item.icon(icon);
    }
    let (mixed, disabled) = (
        state.as_deref() == Some(ely_lok::MIXED),
        state.as_deref() == Some("disabled"),
    );
    // Named by action or label, then why off.
    let action = match label.trim() {
        "" => text(cx, tip),
        label => SharedString::from(label.to_string()),
    };
    let name = match disabled {
        true => ely_ui::i18n::text(
            cx,
            "office.props.disabled_named",
            &[("action", &action), ("why", &text(cx, why))],
        ),
        false => action.clone(),
    };
    if !label.trim().is_empty() {
        item = item.label(label.trim().to_string());
    }
    let shown_tip = match (disabled, tip.is_empty()) {
        (true, _) => Some(text(cx, why)),
        (false, false) => Some(text(cx, tip)),
        (false, true) => None,
    };
    if let Some(shown) = shown_tip {
        item = item.tooltip(shown);
    }
    item = item.name(name);
    ToggleButton::new(
        SharedString::from(command),
        item,
        state.as_deref() == Some("true"),
    )
    .mixed(mixed)
    .disabled(disabled)
    .size(ControlSize::Sm)
    .on_toggle(move |_, _, cx| send(&this, command, &[], cx))
    .into_any_element()
}

/// A button for `command`; `why` explains it when disabled.
pub fn button<P: Panel>(
    panel: &P,
    command: &'static str,
    key: &str,
    why: &str,
    cx: &Context<P>,
) -> AnyElement {
    let this = cx.entity();
    let off = panel.state(uno_of(command), cx).as_deref() == Some("disabled");
    let button = Button::new(SharedString::from(command), text(cx, key))
        .size(ControlSize::Sm)
        .on_click(move |_, _, cx| send(&this, command, &[], cx));
    guarded(button, command, off.then(|| text(cx, why)))
}

/// A clear button: label key, command, value.
pub type Clear = (&'static str, &'static str, &'static str);

/// A color swatch; `empty` names no color.
pub fn palette<P: Panel>(
    panel: &Entity<P>,
    command: &'static str,
    (current, empty): (Paint, &str),
    clear: Option<Clear>,
    cx: &App,
) -> AnyElement {
    palette_with(panel, "", command, (current, empty), clear, cx)
}

/// A color swatch with `prefix` scoping its widget ids.
pub fn palette_with<P: Panel>(
    panel: &Entity<P>,
    prefix: &'static str,
    command: &'static str,
    (current, empty): (Paint, &str),
    clear: Option<Clear>,
    cx: &App,
) -> AnyElement {
    let (shown, tip) = match current {
        Paint::Color(color) => (Hsla::from(rgb(color)), format!("#{color:06X}").into()),
        Paint::Mixed => (gpui::transparent_black(), text(cx, "office.props.mixed")),
        Paint::None => (gpui::transparent_black(), text(cx, empty)),
    };
    let label = (current == Paint::Mixed).then(|| muted(tip.clone(), cx));
    let clear = clear.map(|(key, run, value)| (text(cx, key), run, value));
    let this = panel.clone();
    let popover = Popover::with_opener(
        SharedString::from(format!("{prefix}{command}-popover")),
        move |toggle| {
            ColorSwatch::new(
                SharedString::from(format!("{prefix}{command}-swatch")),
                shown,
            )
            .tooltip(tip)
            .on_click(move |window, cx| toggle(window, cx))
        },
        move |close, window, cx| {
            let start = match current {
                Paint::Color(color) => Hsla::from(rgb(color)),
                _ => gpui::black(),
            };
            let custom = window.use_keyed_state(
                SharedString::from(format!("{prefix}{command}-custom")),
                cx,
                |_, _| start,
            );
            let shown = *custom.read(cx);
            let picker = ColorPicker::new(
                SharedString::from(format!("{prefix}{command}-picker")),
                shown,
            )
            .opaque()
            .on_change({
                let custom = custom.clone();
                move |color, _, cx| {
                    custom.update(cx, |custom, cx| {
                        *custom = color;
                        cx.notify();
                    })
                }
            });
            let apply = Button::new(
                SharedString::from(format!("{prefix}{command}-apply")),
                text(cx, "office.props.apply"),
            )
            .size(ControlSize::Sm)
            .on_click({
                let (close, this) = (close.clone(), this.clone());
                move |_, window, cx| {
                    let color = rgb_of(*custom.read(cx));
                    log::info!("panel: {command} takes custom #{color:06X}");
                    close(window, cx);
                    send(&this, command, &[&color.to_string()], cx)
                }
            });
            let swatches = COLORS.map(|color| (format!("#{color:06X}"), Hsla::from(rgb(color))));
            let picked = this.clone();
            let mut palette = ColorPalette::new(
                SharedString::from(format!("{prefix}{command}")),
                swatches.clone(),
            )
            .columns(5)
            .on_change({
                let close = close.clone();
                move |color, window, cx| {
                    let at = swatches
                        .iter()
                        .position(|(_, swatch)| *swatch == color)
                        .expect("the palette hands back its own colors");
                    close(window, cx);
                    send(&picked, command, &[&COLORS[at].to_string()], cx)
                }
            });
            if let Paint::Color(color) = current
                && COLORS.contains(&color)
            {
                palette = palette.selected(rgb(color));
            }
            let this = this.clone();
            let clear = clear.clone().map(|(label, run, value)| {
                Button::new(
                    SharedString::from(format!("{prefix}{command}-clear")),
                    label,
                )
                .size(ControlSize::Sm)
                .on_click(move |_, window, cx| {
                    close(window, cx);
                    send(&this, run, &[value], cx)
                })
            });
            div()
                .flex()
                .flex_col()
                .gap_2()
                .p_2()
                .child(palette)
                .child(muted(text(cx, "office.props.custom"), cx))
                .child(picker)
                .child(apply)
                .children(clear)
        },
    );
    row([popover.into_any_element()].into_iter().chain(label))
}

/// The kernel's state for `uno` as a color.
pub fn color_state<P: Panel>(panel: &P, uno: &str, cx: &App) -> Paint {
    let state = panel.state(uno, cx);
    if state.as_deref() == Some(ely_lok::MIXED) {
        return Paint::Mixed;
    }
    state
        .and_then(|color| color.parse::<u32>().ok())
        .map_or(Paint::None, Paint::Color)
}

/// The font box; `id` keys its text field.
pub fn font_box<P: Panel>(
    panel: &P,
    (id, label): (&'static str, SharedString),
    families: &[SharedString],
    window: &mut Window,
    cx: &mut Context<P>,
) -> AnyElement {
    fonts::need_names(cx);
    let this = cx.entity();
    let input = window.use_keyed_state(
        SharedString::from(format!("{id}-input")),
        cx,
        TextInput::new,
    );
    let owner = this.downgrade();
    let name = panel.state(".uno:CharFontName", cx);
    let lacking = lacking_font(families, name.as_deref());
    // The document's own name shows as it is.
    let own = lacking
        .iter()
        .map(|font| Choice::new(font.clone(), font.clone()));
    let listed = families.iter().map(|font| fonts::choice(font, cx));
    let choices: Vec<Choice> = own.chain(listed).collect();
    let mut font = Combobox::new(id, &input, choices)
        .size(ControlSize::Sm)
        // Fonts installed since the last list (#183).
        .on_open(move |cx| {
            fonts::read_names(cx);
            owner.update(cx, |panel, cx| panel.refresh_fonts(cx)).ok();
        })
        .on_change(move |value, _, cx| {
            // Shown only: the kernel sets listed fonts alone.
            if lacking.as_ref() != Some(value) {
                send(&this, "format.font", &[value.as_ref()], cx)
            }
        });
    let hint = match name.as_deref() == Some(ely_lok::MIXED) {
        true => text(cx, "office.props.mixed"),
        false => SharedString::default(),
    };
    if input.read(cx).label_text() != &label {
        input.update(cx, |input, cx| input.set_label(label, cx));
    }
    if input.read(cx).placeholder_text() != &hint {
        input.update(cx, |input, cx| input.set_placeholder(hint, cx));
    }
    if let Some(name) = name.filter(|name| known(name)) {
        font = font.selected(name);
    }
    font.into_any_element()
}

/// A document's font name the list lacks, shown first (#226).
pub fn lacking_font(fonts: &[SharedString], state: Option<&str>) -> Option<SharedString> {
    state
        .filter(|name| known(name) && !fonts.iter().any(|font| font == name))
        .map(SharedString::from)
}

/// Controls side by side, wrapping when narrow.
pub fn row(items: impl IntoIterator<Item = AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1()
        .children(items)
        .into_any_element()
}

/// `button`, or it disabled with `why` on hover.
pub fn guarded(button: Button, id: &str, why: Option<SharedString>) -> AnyElement {
    match why {
        None => button.into_any_element(),
        Some(why) => div()
            .id(SharedString::from(format!("{id}-why")))
            .child(button.disabled(true))
            .tooltip(Tooltip::text(why))
            .into_any_element(),
    }
}

/// Quiet text in place of a control.
pub fn muted(text: SharedString, cx: &App) -> AnyElement {
    div()
        .text_color(cx.theme().colors.fg_muted)
        .child(text)
        .into_any_element()
}

/// A real kernel value: neither empty nor mixed.
pub fn known(state: &str) -> bool {
    !state.is_empty() && state != ely_lok::MIXED
}

/// Sizes by points; one the kernel words oddly shows last.
fn ordered(sizes: Vec<SharedString>) -> Vec<SharedString> {
    let (mut sized, mut odd) = (Vec::new(), Vec::new());
    for size in sizes {
        match size.parse::<f64>() {
            Ok(points) => sized.push((points, size)),
            Err(_) => odd.push(size),
        }
    }
    sized.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut sizes: Vec<SharedString> = sized.into_iter().map(|(_, size)| size).collect();
    sizes.append(&mut odd);
    sizes
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_odd_size_shows_last_and_panics_nothing() {
        let sizes = ["12", "disabled", "9", "10.5"]
            .map(gpui::SharedString::from)
            .to_vec();
        assert_eq!(super::ordered(sizes), ["9", "10.5", "12", "disabled"]);
    }

    /// The real font box; keeps the commands it ran.
    struct Fonts(Vec<Vec<String>>, &'static str, Vec<gpui::SharedString>);

    fn fonts(now: &'static str, listed: &[&'static str]) -> Fonts {
        Fonts(
            Vec::new(),
            now,
            listed.iter().map(|&font| font.into()).collect(),
        )
    }

    const LISTED: [&str; 3] = ["SimSun", "Noto Sans", "Ely Alias Sans"];

    impl super::Panel for Fonts {
        fn state(&self, uno: &str, _: &gpui::App) -> Option<gpui::SharedString> {
            (uno == ".uno:CharFontName").then(|| self.1.into())
        }

        fn run(&mut self, id: &str, values: &[&str], _: &mut gpui::Context<Self>) {
            let ran = values.iter().map(|value| value.to_string());
            self.0
                .push([id.to_string()].into_iter().chain(ran).collect());
        }

        fn refresh_fonts(&mut self, _: &mut gpui::Context<Self>) {}
    }

    impl gpui::Render for Fonts {
        fn render(
            &mut self,
            window: &mut gpui::Window,
            cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            let fonts = self.2.clone();
            super::font_box(self, ("font", "Font".into()), &fonts, window, cx)
        }
    }

    /// Speaks Chinese; `alias.ttf` alone is installed.
    fn one_font() -> gpui::TestAppContext {
        let cx = gpui::TestAppContext::single();
        cx.update(|cx| {
            ely_gpui_component::init_for_tests(cx);
            ely_ui::i18n::install_as("zh-CN", cx);
            let font = "../../tests/fixtures/office/alias.ttf";
            let font = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(font);
            super::fonts::set_names_of(&font, cx);
        });
        cx
    }

    #[test]
    fn the_shown_name_sends_nothing_and_a_listed_font_goes() {
        let mut cx = one_font();
        let window = cx.add_window(|_, _| fonts("宋体", &LISTED));
        let mut cx = gpui::VisualTestContext::from_window(window.into(), &cx);
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("enter");
        let ran = |cx: &mut gpui::VisualTestContext| {
            window
                .update(cx, |fonts, _, _| fonts.0.clone())
                .expect("the window lives")
        };
        assert_eq!(
            ran(&mut cx),
            Vec::<Vec<String>>::new(),
            "宋体 is shown only"
        );
        cx.simulate_keystrokes("down down enter");
        assert_eq!(ran(&mut cx), [["format.font", "SimSun"]]);
    }

    #[test]
    fn a_font_is_found_by_either_name_and_goes_out_as_listed() {
        // Chosen, the first holds the name typed.
        let alike = ["新别名黑体", "SimSun", "Ely Alias Sans"];
        let searches = [
            ("宋体", LISTED, "别名"),
            ("宋体", LISTED, "alias"),
            ("新别名黑体", alike, "别名黑体"),
        ];
        for (now, listed, typed) in searches {
            let mut cx = one_font();
            let window = cx.add_window(|_, _| fonts(now, &listed));
            let mut cx = gpui::VisualTestContext::from_window(window.into(), &cx);
            cx.update(|window, cx| window.focus_next(cx));
            cx.simulate_keystrokes("secondary-a");
            cx.simulate_input(typed);
            cx.simulate_keystrokes("enter");
            let ran = window
                .update(&mut cx, |fonts, _, _| fonts.0.clone())
                .expect("the window lives");
            assert_eq!(
                ran,
                [["format.font", "Ely Alias Sans"]],
                "{typed} from {now}"
            );
        }
    }

    #[test]
    fn only_a_real_name_the_list_lacks_is_lacking() {
        let fonts = ["SimSun", "Noto Sans"].map(gpui::SharedString::from);
        let lacking = |state| super::lacking_font(&fonts, state);
        assert_eq!(lacking(Some("宋体")).as_deref(), Some("宋体"));
        for state in [None, Some(""), Some("SimSun"), Some(ely_lok::MIXED)] {
            assert_eq!(lacking(state), None, "{state:?}");
        }
    }

    #[test]
    fn a_picked_color_goes_out_as_its_own_rgb() {
        for color in [0x000000, 0x123456, 0xABCDEF, 0xFFFFFF] {
            assert_eq!(super::rgb_of(gpui::Hsla::from(gpui::rgb(color))), color);
        }
    }
}
