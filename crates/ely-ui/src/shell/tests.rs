use gpui::{
    AnyView, AppContext as _, Context, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div,
};

use super::Shell;

/// A panel that names itself for `debug_bounds`.
struct Probe(&'static str);

impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let name = self.0;
        div().debug_selector(move || name.into()).size_full()
    }
}

/// A window with both panels, as the apps build it.
struct Framed(FocusHandle, AnyView, AnyView);

impl Render for Framed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .key_context(crate::commands::CONTEXT)
            .child(
                Shell::new("framed", &self.0)
                    .secondary()
                    .left(Some(self.1.clone()))
                    .right(Some(self.2.clone())),
            )
    }
}

/// Waits out the slide until `name` is drawn or not.
fn drawn(cx: &mut VisualTestContext, name: &'static str, want: bool) -> bool {
    for _ in 0..3000 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        if cx.debug_bounds(name).is_some() == want {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    false
}

#[gpui::test]
fn either_panel_folds_from_its_key(cx: &mut TestAppContext) {
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        crate::settings::install_defaults(cx);
        crate::i18n::install_as("en-US", cx);
        crate::commands::bind_keys(cx);
    });
    let window = cx.add_window(|_, cx| {
        let (left, right) = (
            cx.new(|_| Probe("left-probe")),
            cx.new(|_| Probe("right-probe")),
        );
        Framed(cx.focus_handle(), left.into(), right.into())
    });
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.update(|window, cx| {
        let focus = window
            .root::<Framed>()
            .flatten()
            .expect("the root")
            .read(cx)
            .0
            .clone();
        window.focus(&focus, cx);
    });
    cx.simulate_resize(gpui::size(gpui::px(1200.0), gpui::px(800.0)));
    assert!(
        drawn(&mut cx, "left-probe", true) && drawn(&mut cx, "right-probe", true),
        "both show"
    );
    cx.simulate_keystrokes("secondary-alt-s");
    assert!(drawn(&mut cx, "left-probe", false), "the left folds");
    assert!(drawn(&mut cx, "right-probe", true), "the right stays");
    cx.simulate_keystrokes("secondary-alt-b");
    assert!(drawn(&mut cx, "right-probe", false), "the right folds");
    cx.simulate_keystrokes("secondary-alt-s");
    assert!(drawn(&mut cx, "left-probe", true), "the left is back");
}

/// One frame, no waiting out a slide.
fn frame(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

#[gpui::test]
fn a_panel_without_room_goes_at_once(cx: &mut TestAppContext) {
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        crate::settings::install_defaults(cx);
        crate::i18n::install_as("en-US", cx);
    });
    let window = cx.add_window(|_, cx| {
        let (left, right) = (
            cx.new(|_| Probe("left-probe")),
            cx.new(|_| Probe("right-probe")),
        );
        Framed(cx.focus_handle(), left.into(), right.into())
    });
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.simulate_resize(gpui::size(gpui::px(1100.0), gpui::px(680.0)));
    assert!(drawn(&mut cx, "right-probe", true), "both show");
    cx.simulate_resize(gpui::size(gpui::px(800.0), gpui::px(680.0)));
    frame(&mut cx);
    cx.simulate_resize(gpui::size(gpui::px(799.0), gpui::px(680.0)));
    frame(&mut cx);
    let body = cx.debug_bounds("shell-body").expect("the content");
    assert!(
        body.size.width >= gpui::px(360.0),
        "the first frame squeezed the content to {:?}",
        body.size.width
    );
    assert!(
        cx.debug_bounds("right-probe").is_none(),
        "the right slid instead of going"
    );
    cx.simulate_resize(gpui::size(gpui::px(800.0), gpui::px(680.0)));
    assert!(
        drawn(&mut cx, "right-probe", true),
        "room again: it returns"
    );
}

/// Each frame of a fold keeps the content's least width.
fn folds_within(cx: &mut VisualTestContext, keys: &str, name: &'static str) {
    cx.simulate_keystrokes(keys);
    for _ in 0..6000 {
        frame(cx);
        let body = cx.debug_bounds("shell-body").expect("the content");
        assert!(
            body.size.width >= gpui::px(360.0),
            "{name} folding squeezed the content to {:?}",
            body.size.width
        );
        if cx.debug_bounds(name).is_none() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("{name} never folded");
}

#[gpui::test]
fn a_fold_at_a_narrow_width_never_squeezes_the_content(cx: &mut TestAppContext) {
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        crate::settings::install_defaults(cx);
        crate::i18n::install_as("en-US", cx);
        crate::commands::bind_keys(cx);
    });
    let window = cx.add_window(|_, cx| {
        let (left, right) = (
            cx.new(|_| Probe("left-probe")),
            cx.new(|_| Probe("right-probe")),
        );
        Framed(cx.focus_handle(), left.into(), right.into())
    });
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.update(|window, cx| {
        let focus = window
            .root::<Framed>()
            .flatten()
            .expect("the root")
            .read(cx)
            .0
            .clone();
        window.focus(&focus, cx);
    });
    cx.simulate_resize(gpui::size(gpui::px(800.0), gpui::px(680.0)));
    assert!(
        drawn(&mut cx, "left-probe", true) && drawn(&mut cx, "right-probe", true),
        "both show"
    );
    folds_within(&mut cx, "secondary-alt-b", "right-probe");
    cx.simulate_keystrokes("secondary-alt-b");
    assert!(drawn(&mut cx, "right-probe", true), "the right is back");
    folds_within(&mut cx, "secondary-alt-s", "left-probe");
}

/// A focused window with both panels shown at `width`.
fn both_at(cx: &mut TestAppContext, width: f32) -> VisualTestContext {
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        crate::settings::install_defaults(cx);
        crate::i18n::install_as("en-US", cx);
        crate::commands::bind_keys(cx);
    });
    let window = cx.add_window(|_, cx| {
        let (left, right) = (
            cx.new(|_| Probe("left-probe")),
            cx.new(|_| Probe("right-probe")),
        );
        Framed(cx.focus_handle(), left.into(), right.into())
    });
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.update(|window, cx| {
        let focus = window
            .root::<Framed>()
            .flatten()
            .expect("the root")
            .read(cx)
            .0
            .clone();
        window.focus(&focus, cx);
    });
    cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(680.0)));
    assert!(
        drawn(&mut cx, "left-probe", true) && drawn(&mut cx, "right-probe", true),
        "both show"
    );
    cx
}

/// Frames until `gone` is drawn no more, the content kept.
fn keeps_least(cx: &mut VisualTestContext, gone: &'static str) {
    for _ in 0..6000 {
        frame(cx);
        let body = cx.debug_bounds("shell-body").expect("the content");
        assert!(
            body.size.width >= gpui::px(360.0),
            "the content shrank to {:?}",
            body.size.width
        );
        if cx.debug_bounds(gone).is_none() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("{gone} never went");
}

/// Two folds 30 ms apart; the second keeps its width.
fn fold_both(
    cx: &mut VisualTestContext,
    first: (&str, &'static str),
    second: (&str, &'static str),
) {
    cx.simulate_keystrokes(first.0);
    frame(cx);
    // The first fold is mid-motion.
    std::thread::sleep(std::time::Duration::from_millis(30));
    frame(cx);
    let before = cx.debug_bounds(second.1).expect("still open").size.width;
    cx.simulate_keystrokes(second.0);
    frame(cx);
    let after = cx.debug_bounds(second.1).expect("folding").size.width;
    assert!(
        after <= before,
        "{} jumped from {before:?} to {after:?}",
        second.1
    );
    assert!(
        cx.debug_bounds(first.1).is_some(),
        "{} was cut short",
        first.1
    );
    keeps_least(cx, first.1);
    keeps_least(cx, second.1);
}

#[gpui::test]
fn overlapping_folds_keep_the_content_either_way(cx: &mut TestAppContext) {
    let cx = &mut both_at(cx, 800.0);
    fold_both(
        cx,
        ("secondary-alt-b", "right-probe"),
        ("secondary-alt-s", "left-probe"),
    );
    cx.simulate_keystrokes("secondary-alt-b");
    cx.simulate_keystrokes("secondary-alt-s");
    assert!(
        drawn(cx, "left-probe", true) && drawn(cx, "right-probe", true),
        "both are back"
    );
    fold_both(
        cx,
        ("secondary-alt-s", "left-probe"),
        ("secondary-alt-b", "right-probe"),
    );
}

#[gpui::test]
fn narrowing_during_a_fold_keeps_the_content(cx: &mut TestAppContext) {
    let cx = &mut both_at(cx, 1100.0);
    cx.simulate_keystrokes("secondary-alt-b");
    frame(cx);
    cx.simulate_resize(gpui::size(gpui::px(640.0), gpui::px(680.0)));
    keeps_least(cx, "right-probe");
    assert!(cx.debug_bounds("left-probe").is_some(), "the left stays");
}

/// A left view that comes with a document.
struct Arriving(FocusHandle, Option<AnyView>);

impl Render for Arriving {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .key_context(crate::commands::CONTEXT)
            .child(
                Shell::new("arriving", &self.0)
                    .secondary()
                    .left(self.1.clone()),
            )
    }
}

#[gpui::test]
fn a_panel_that_comes_with_content_takes_its_width_at_once(cx: &mut TestAppContext) {
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        crate::settings::install_defaults(cx);
        crate::i18n::install_as("en-US", cx);
        crate::commands::bind_keys(cx);
    });
    let window = cx.add_window(|_, cx| Arriving(cx.focus_handle(), None));
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.simulate_resize(gpui::size(gpui::px(1100.0), gpui::px(680.0)));
    frame(&mut cx);
    cx.update(|window, cx| {
        let root = window.root::<Arriving>().flatten().expect("the root");
        let probe = cx.new(|_| Probe("left-probe"));
        root.update(cx, |root, cx| {
            root.1 = Some(probe.into());
            cx.notify();
        });
        window.focus(&root.read(cx).0.clone(), cx);
    });
    frame(&mut cx);
    let body = cx.debug_bounds("shell-body").expect("the content");
    assert_eq!(
        body.origin.x,
        gpui::px(220.0),
        "the panel slid in with the document"
    );
    cx.simulate_keystrokes("secondary-alt-s");
    frame(&mut cx);
    assert!(
        cx.debug_bounds("left-probe").is_some(),
        "the user's fold slides, not jumps"
    );
}

#[gpui::test]
fn the_left_panel_ends_where_its_grip_begins(cx: &mut TestAppContext) {
    let mut cx = both_at(cx, 1200.0);
    let view = cx.debug_bounds("left-probe").expect("the left panel");
    let grip = cx.debug_bounds("left-panel-edge").expect("its grip");
    assert!(
        grip.size.width > gpui::px(0.0),
        "the grip has width: {grip:?}"
    );
    assert!(
        view.right() <= grip.left(),
        "a bar at the panel's edge stays clear of the grip: {view:?} {grip:?}"
    );
}

/// Hides the right panel; its strip shows.
fn hide_right(cx: &mut VisualTestContext) -> gpui::Bounds<gpui::Pixels> {
    let hide = cx.debug_bounds("right-panel-hide").expect("hide button");
    cx.simulate_click(hide.center(), gpui::Modifiers::none());
    assert!(drawn(cx, "right-probe", false), "hides when clicked");
    cx.debug_bounds("right-panel-show").expect("the strip")
}

#[gpui::test]
fn a_hidden_right_panel_shows_from_its_strip_and_pins_back(cx: &mut TestAppContext) {
    let mut cx = both_at(cx, 1200.0);
    let strip = hide_right(&mut cx);
    let body = cx.debug_bounds("shell-body").expect("the content");
    assert!(
        body.right() <= strip.left(),
        "the strip leaves the content's scrollbar: {body:?} {strip:?}"
    );
    cx.simulate_mouse_move(strip.center(), None, gpui::Modifiers::none());
    frame(&mut cx);
    let peek = cx.debug_bounds("right-probe").expect("hovering shows it");
    assert!(
        peek.left() < body.right(),
        "it lies over the content: {peek:?} {body:?}"
    );
    cx.simulate_mouse_move(
        gpui::point(body.left() + gpui::px(20.0), peek.center().y),
        None,
        gpui::Modifiers::none(),
    );
    frame(&mut cx);
    assert!(cx.debug_bounds("right-probe").is_none(), "leaving hides it");
    cx.simulate_mouse_move(strip.center(), None, gpui::Modifiers::none());
    frame(&mut cx);
    let pin = cx.debug_bounds("right-panel-pin").expect("its pin");
    cx.simulate_mouse_move(pin.center(), None, gpui::Modifiers::none());
    cx.simulate_click(pin.center(), gpui::Modifiers::none());
    assert!(drawn(&mut cx, "right-probe", true), "the pin keeps it");
    assert!(
        cx.debug_bounds("right-panel-show").is_none(),
        "the strip goes with it"
    );
}

#[gpui::test]
fn the_strip_takes_the_keys_and_enter_shows_the_panel(cx: &mut TestAppContext) {
    let mut cx = both_at(cx, 1200.0);
    hide_right(&mut cx);
    let os = cx.update(|_, cx| cx.platform_info().os);
    let enter = gpui::Keystroke::parse_with_os("enter", os).expect("a key");
    for _ in 0..20 {
        cx.simulate_keystrokes("tab");
        frame(&mut cx);
        // A key's release on the focused element presses it.
        cx.simulate_event(gpui::KeyDownEvent {
            keystroke: enter.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: enter.clone(),
        });
        frame(&mut cx);
        if cx.debug_bounds("right-probe").is_some() {
            return;
        }
    }
    panic!("no Tab stop brought the panel back");
}

#[gpui::test]
fn no_strip_offers_a_panel_that_would_not_fit(cx: &mut TestAppContext) {
    let mut cx = both_at(cx, 1200.0);
    hide_right(&mut cx);
    cx.simulate_resize(gpui::size(gpui::px(640.0), gpui::px(680.0)));
    frame(&mut cx);
    assert!(
        cx.debug_bounds("right-panel-show").is_none(),
        "pinned, it would be pushed out at once"
    );
}

/// A main window: menus, as the apps build it.
#[cfg(not(target_os = "macos"))]
struct Menus(FocusHandle);

#[cfg(not(target_os = "macos"))]
impl Render for Menus {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Shell::new("menus", &self.0)
    }
}

/// A window with ElyShow's German menus.
#[cfg(not(target_os = "macos"))]
fn german_menus(cx: &mut TestAppContext) -> VisualTestContext {
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        crate::settings::install_defaults(cx);
        crate::i18n::install_as("en-US", cx);
        let names = [
            "Datei",
            "Bearbeiten",
            "Ansicht",
            "Einfügen",
            "Bildschirmpräsentation",
            "Werkzeuge",
            "Fenster",
            "Hilfe",
        ];
        cx.set_menus(names.map(|name| {
            gpui::Menu::new(name).items([gpui::MenuItem::action("Neu", gpui::NoAction)])
        }));
    });
    let window = cx.add_window(|_, cx| Menus(cx.focus_handle()));
    VisualTestContext::from_window(window.into(), cx)
}

/// Whether the settled menus share the title row.
#[cfg(not(target_os = "macos"))]
fn shares_row(cx: &mut VisualTestContext) -> bool {
    let mut seen = Vec::new();
    for _ in 0..8 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        seen.push(cx.debug_bounds("title-menus").expect("the menus"));
    }
    assert!(
        seen[4..].iter().all(|menus| *menus == seen[7]),
        "the layout settles: {seen:?}"
    );
    let (title, menus) = (
        cx.debug_bounds("shell-title").expect("a title bar"),
        seen[7],
    );
    let width = cx.update(|window, _| window.viewport_size().width);
    let controls = cx
        .debug_bounds("titlebar-controls")
        .expect("window controls");
    assert!(
        controls.right() <= width,
        "the controls stay in the window: {controls:?} at {width:?}"
    );
    let shared = menus.bottom() <= title.bottom();
    assert!(
        !shared || menus.top() >= title.top(),
        "drawn inside the title row: {menus:?} {title:?}"
    );
    shared
}

// macOS keeps menus in the system bar.
#[cfg(not(target_os = "macos"))]
#[gpui::test]
fn menus_too_wide_for_the_title_row_keep_their_own(cx: &mut TestAppContext) {
    let mut cx = german_menus(cx);
    let resize = |cx: &mut VisualTestContext, width: f32| {
        cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(600.0)))
    };
    resize(&mut cx, 1400.0);
    assert!(
        shares_row(&mut cx),
        "a wide window holds them in the title row"
    );
    resize(&mut cx, 640.0);
    assert!(!shares_row(&mut cx), "a narrow window gives them a row");
    resize(&mut cx, 1400.0);
    assert!(shares_row(&mut cx), "widening brings them back");
}

/// Narrows the window until the menus and controls just fit.
#[cfg(not(target_os = "macos"))]
fn just_fitting(cx: &mut VisualTestContext) {
    cx.simulate_resize(gpui::size(gpui::px(1400.0), gpui::px(600.0)));
    assert!(shares_row(cx), "a wide window shares the row");
    let menus = cx.debug_bounds("title-menus").expect("the menus");
    let controls = cx
        .debug_bounds("titlebar-controls")
        .expect("window controls");
    // Three gaps, plus some title.
    let width =
        menus.right() + gpui::px(24.0) + (gpui::px(1400.0) - controls.left()) + gpui::px(24.0);
    cx.simulate_resize(gpui::size(width, gpui::px(600.0)));
    assert!(shares_row(cx), "{width:?} still holds both");
}

#[cfg(not(target_os = "macos"))]
#[gpui::test]
fn an_update_offer_moves_the_menus_down_and_back(cx: &mut TestAppContext) {
    let mut cx = german_menus(cx);
    just_fitting(&mut cx);
    cx.update(|_, cx| crate::updates::offer_for_tests(cx));
    assert!(!shares_row(&mut cx), "the offer takes the room");
    assert!(
        cx.debug_bounds("update-button").is_some(),
        "the offer shows"
    );
    cx.update(|_, cx| crate::updates::withdraw_for_tests(cx));
    assert!(shares_row(&mut cx), "the room comes back");
}

#[cfg(not(target_os = "macos"))]
#[gpui::test]
fn an_open_menu_stays_open_as_the_menus_move(cx: &mut TestAppContext) {
    let mut cx = german_menus(cx);
    just_fitting(&mut cx);
    let menus = cx.debug_bounds("title-menus").expect("the menus");
    cx.simulate_click(
        menus.origin + gpui::point(gpui::px(12.0), menus.size.height / 2.0),
        gpui::Modifiers::none(),
    );
    assert!(
        shares_row(&mut cx) && cx.debug_bounds("menu-panel-0").is_some(),
        "the first menu opens"
    );
    cx.update(|_, cx| crate::updates::offer_for_tests(cx));
    assert!(!shares_row(&mut cx), "the offer takes the room");
    assert!(
        cx.debug_bounds("menu-panel-0").is_some(),
        "the menu stays open"
    );
}

#[cfg(not(target_os = "macos"))]
#[gpui::test]
fn larger_text_moves_the_menus_down_and_back(cx: &mut TestAppContext) {
    let mut cx = german_menus(cx);
    just_fitting(&mut cx);
    let scale = |cx: &mut VisualTestContext, scale: f32| {
        cx.update(|_, cx| {
            ely_gpui_component::theme::Theme::update(cx, |theme| theme.font_scale = scale)
        })
    };
    scale(&mut cx, 16.0 / 13.0);
    assert!(!shares_row(&mut cx), "wider menus take their own row");
    scale(&mut cx, 1.0);
    assert!(shares_row(&mut cx), "the usual size brings them back");
}
