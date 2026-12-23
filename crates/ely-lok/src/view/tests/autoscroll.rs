//! A middle click scrolls a text or a sheet (#267).

use std::time::Duration;

use gpui::{
    Modifiers, MouseButton, ParentElement as _, Styled as _, TestAppContext, VisualTestContext,
    Window,
};

use super::reveal::long_view;
use super::*;

struct Host(Entity<LokView>);

impl gpui::Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
        // A bar above, where the pointer may stray.
        gpui::div().size_full().pt(px(100.0)).child(self.0.clone())
    }
}

fn click(cx: &mut VisualTestContext, at: Point<Pixels>, button: MouseButton) {
    cx.simulate_mouse_down(at, button, Modifiers::none());
    cx.simulate_mouse_up(at, button, Modifiers::none());
}

/// Moves the pointer, lets `ms` pass and draws there.
fn hover(cx: &mut VisualTestContext, at: Point<Pixels>, ms: u64) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
    pass(cx, ms);
}

/// Draws at every 10 ms.
fn pass(cx: &mut VisualTestContext, ms: u64) {
    for _ in 0..ms / 10 {
        cx.executor().advance_clock(Duration::from_millis(10));
        cx.update(|window, app| {
            window.refresh();
            window.draw(app).clear(app);
        });
    }
}

/// Frames each of three redraws at rest asks for.
fn asked(cx: &mut VisualTestContext) -> [usize; 3] {
    let mut draw = || {
        cx.executor().advance_clock(Duration::from_millis(40));
        cx.update(|window, app| {
            let asked = window.simulate_next_frame(app);
            window.draw(app).clear(app);
            asked
        })
    };
    // Takes what earlier draws asked.
    draw();
    [draw(), draw(), draw()]
}

fn scroll(cx: &mut VisualTestContext, view: &Entity<LokView>) -> i32 {
    cx.update(|_, app| view.read(app).scroll.1)
}

fn on(cx: &mut VisualTestContext, view: &Entity<LokView>) -> bool {
    cx.update(|_, app| view.read(app).autoscroll.is_some())
}

#[test]
fn a_middle_click_scrolls_by_distance_until_the_next_click() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    let (view, _) = long_view(&cx, &install);
    let (_, cx) = cx.add_window_view(|_, _| Host(view.clone()));
    cx.simulate_resize(size(px(800.0), px(600.0)));
    cx.run_until_parked();
    cx.update(|_, app| view.update(app, |view, _| view.scroll = (0, 0)));
    let from = point(px(400.0), px(300.0));
    let below = |by: f32| from + point(px(0.0), px(by));
    let sent = |cx: &mut VisualTestContext| cx.update(|_, app| view.read(app).moves);
    click(cx, from, MouseButton::Middle);
    if !ely_ui::autoscroll::ON {
        return assert!(!on(cx, &view), "only Windows scrolls this way");
    }
    assert!(on(cx, &view), "its own release does not end it");
    hover(cx, below(5.0), 200);
    assert_eq!(scroll(cx, &view), 0, "still at the mark");
    let before = sent(cx);
    hover(cx, below(60.0), 200);
    let slow = scroll(cx, &view);
    assert!(slow > 0, "down below the mark");
    hover(cx, below(200.0), 200);
    let fast = scroll(cx, &view) - slow;
    assert!(fast > 2 * slow, "farther is faster: {slow}, {fast}");
    hover(cx, from, 200);
    let held = scroll(cx, &view);
    pass(cx, 200);
    assert_eq!(scroll(cx, &view), held, "back at the mark it rests");
    hover(cx, below(-200.0), 100);
    assert!(scroll(cx, &view) < held, "up above the mark");
    hover(cx, below(-280.0), 3000);
    assert_eq!(scroll(cx, &view), 0, "the top stops it");
    assert_eq!(asked(cx), [0; 3], "at the top no redraw asks another");
    let end = cx.update(|_, app| {
        view.update(app, |view, _| {
            let end = view.scroll_limits().0.1;
            view.scroll.1 = end - 300;
            end
        })
    });
    // Down, back up and down again.
    for _ in 0..2 {
        hover(cx, below(200.0), 1000);
        assert_eq!(scroll(cx, &view), end, "the bottom stops it");
        assert_eq!(asked(cx), [0; 3], "nor at the bottom");
        hover(cx, below(-200.0), 100);
        assert!(scroll(cx, &view) < end, "a turn back moves");
    }
    hover(cx, below(-280.0), 6000);
    assert_eq!(scroll(cx, &view), 0);
    assert_eq!(sent(cx), before, "the kernel hears none of the moves");
    click(cx, below(100.0), MouseButton::Middle);
    assert!(!on(cx, &view), "a second click ends it");
    hover(cx, below(200.0), 200);
    assert_eq!(scroll(cx, &view), 0, "it stays where it ended");
}

#[test]
fn a_find_that_scrolls_back_is_no_end() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let mut cx = TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    let (view, _) = long_view(&cx, &install);
    let (_, cx) = cx.add_window_view(|_, _| Host(view.clone()));
    cx.simulate_resize(size(px(800.0), px(600.0)));
    cx.run_until_parked();
    cx.update(|_, app| view.update(app, |view, _| view.scroll = (0, 0)));
    let from = point(px(400.0), px(300.0));
    click(cx, from, MouseButton::Middle);
    cx.simulate_mouse_move(from + point(px(0.0), px(200.0)), None, Modifiers::none());
    cx.executor().advance_clock(Duration::from_millis(40));
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            assert!(view.autoscroll_on());
            assert!(view.scroll.1 > 0, "a first step down");
            // A match near the top lands before the next frame.
            view.show_found((1000, 1000, 500, 240), cx);
            assert_eq!(view.scroll.1, 0, "back to the top");
        })
    });
    pass(cx, 200);
    assert!(scroll(cx, &view) > 0, "and down again");
}

#[test]
fn other_buttons_keys_and_a_click_outside_end_it_unheard() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let mut cx = TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    let (view, _) = long_view(&cx, &install);
    let (_, cx) = cx.add_window_view(|_, _| Host(view.clone()));
    cx.simulate_resize(size(px(800.0), px(600.0)));
    cx.run_until_parked();
    let at = point(px(400.0), px(300.0));
    for button in [MouseButton::Left, MouseButton::Right] {
        click(cx, at, MouseButton::Middle);
        assert!(on(cx, &view));
        let sent = cx.update(|_, app| view.read(app).sent);
        click(cx, at, button);
        assert!(!on(cx, &view), "{button:?} ends it");
        let after = cx.update(|_, app| view.read(app).sent);
        assert_eq!(after, sent, "{button:?} never reaches the document");
    }
    click(cx, at, MouseButton::Middle);
    cx.simulate_keystrokes("escape");
    assert!(!on(cx, &view), "a key ends it");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    click(cx, at, MouseButton::Middle);
    cx.deactivate_window();
    assert!(!on(cx, &view), "another window ends it");
}

#[test]
fn wheels_strays_and_hiding_leave_no_scroll_behind() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let mut cx = TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    let (view, _) = long_view(&cx, &install);
    let (_, cx) = cx.add_window_view(|_, _| Host(view.clone()));
    cx.simulate_resize(size(px(800.0), px(600.0)));
    cx.run_until_parked();
    cx.update(|_, app| view.update(app, |view, _| view.scroll = (0, 0)));
    // Five pixels into the view.
    let at = point(px(400.0), px(105.0));
    click(cx, at, MouseButton::Middle);
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta: gpui::ScrollDelta::Lines(point(0.0, -3.0)),
        ..Default::default()
    });
    pass(cx, 300);
    assert_eq!(scroll(cx, &view), 0, "no wheel meanwhile");
    hover(cx, at + point(px(0.0), px(200.0)), 300);
    let low = scroll(cx, &view);
    assert!(low > 0);
    hover(cx, point(px(400.0), px(20.0)), 100);
    assert!(scroll(cx, &view) < low, "up from over the bar above");
    cx.update(|_, app| view.update(app, |view, _| view.hide()));
    assert!(!on(cx, &view), "a hidden tab scrolls no more");
}

#[test]
fn a_drag_under_way_still_ends_with_its_release() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let mut cx = TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    let (view, _) = long_view(&cx, &install);
    let (_, cx) = cx.add_window_view(|_, _| Host(view.clone()));
    cx.simulate_resize(size(px(800.0), px(600.0)));
    cx.run_until_parked();
    let at = point(px(400.0), px(300.0));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    assert!(cx.update(|_, app| view.read(app).is_dragging()));
    click(cx, at, MouseButton::Middle);
    assert!(cx.update(|_, app| view.read(app).is_dragging()));
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    assert!(!cx.update(|_, app| view.read(app).is_dragging()));
}

/// A shown sheet as long as Calc's, at its top.
fn sheet<'a>(
    cx: &'a mut TestAppContext,
    install: &std::path::Path,
) -> (Entity<LokView>, &'a mut VisualTestContext) {
    cx.update(ely_gpui_component::init_for_tests);
    let body = crate::client::tests::input::FODS;
    let (view, _) = cx.update(|app| live_view_of(app, install, "book.fods", body));
    let (_, cx) = cx.add_window_view(|_, _| Host(view.clone()));
    cx.simulate_resize(size(px(800.0), px(600.0)));
    cx.run_until_parked();
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            let sizes = r#"{"columns":{"sizes":"1280:999","hidden":"0:999"},"rows":{"sizes":"256:1048575","hidden":"0:1048575"}}"#;
            view.set_geometry(crate::sheet::geometry(sizes).unwrap(), cx);
            view.scroll = (0, 0);
        })
    });
    (view, cx)
}

#[test]
fn a_middle_click_scrolls_a_sheet_between_its_ends() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let (view, cx) = sheet(&mut cx, &install);
    let from = point(px(400.0), px(300.0));
    let below = |by: f32| from + point(px(0.0), px(by));
    click(cx, from, MouseButton::Middle);
    if !ely_ui::autoscroll::ON {
        return assert!(!on(cx, &view), "only Windows scrolls this way");
    }
    assert!(on(cx, &view));
    hover(cx, below(250.0), 300);
    let low = scroll(cx, &view);
    assert!(low > 0, "down below the mark");
    // The sheet grows ahead of the scroll.
    let before = cx.update(|_, app| view.read(app).extent().1);
    hover(cx, below(250.0), 500);
    let grown = cx.update(|_, app| view.read(app).extent().1);
    assert!(grown > before, "{before} to {grown}");
    cx.update(|_, app| {
        view.update(app, |view, _| {
            view.scroll.1 = i32::MAX;
            view.clamp_scroll();
            view.scroll.1 -= 300;
        })
    });
    hover(cx, below(250.0), 200);
    let end = scroll(cx, &view);
    pass(cx, 200);
    assert_eq!(scroll(cx, &view), end, "the last row stops it");
    let most = cx.update(|_, app| view.read(app).scroll_limits().0.1);
    assert_eq!(end, most, "at the sheet's end");
    assert_eq!(asked(cx), [0; 3], "at the end no redraw asks another");
    hover(cx, below(-250.0), 100);
    assert!(scroll(cx, &view) < end, "a turn back moves");
    cx.update(|_, app| view.update(app, |view, _| view.scroll.1 = 300));
    pass(cx, 200);
    assert_eq!(scroll(cx, &view), 0, "the first row stops it");
    assert_eq!(asked(cx), [0; 3], "nor at the top");
    let sent = |cx: &mut VisualTestContext| cx.update(|_, app| view.read(app).sent);
    let before = sent(cx);
    click(cx, below(100.0), MouseButton::Left);
    assert!(!on(cx, &view), "a click ends it");
    assert_eq!(sent(cx), before, "and picks no cell");
}

#[test]
fn a_split_sheet_scrolls_the_clicked_pane_and_another_sheet_ends_it() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let mut cx = TestAppContext::single();
    let (view, cx) = sheet(&mut cx, &install);
    let line = cx.update(|_, app| {
        view.update(app, |view, cx| {
            view.cell.cursor = Some((0, 2560, 1280, 256));
            view.toggle_split(cx);
            view.split().expect("split before row 11").1
        })
    });
    let places = |cx: &mut VisualTestContext| {
        cx.update(|_, app| {
            let view = view.read(app);
            (view.split.expect("still split"), view.scroll.1)
        })
    };
    // The view starts 100 pixels down.
    let (upper, lower) = (px(100.0 + line / 2.0), px(100.0 + line + 100.0));
    for (at, first) in [(upper, true), (lower, false)] {
        let at = point(px(400.0), at);
        let before = places(cx);
        click(cx, at, MouseButton::Middle);
        hover(cx, at + point(px(0.0), px(150.0)), 300);
        let after = places(cx);
        let moved = (after.0.first.1 > before.0.first.1, after.1 > before.1);
        assert_eq!(moved, (first, !first), "only the clicked pane moves");
        assert_eq!(after.0.active, before.0.active, "no pane is picked");
        hover(cx, at - point(px(0.0), px(900.0)), 1000);
        let top = places(cx);
        assert_eq!(if first { top.0.first.1 } else { top.1 }, 0);
        assert_eq!(asked(cx), [0; 3], "its top stops it");
        cx.simulate_keystrokes("escape");
        assert!(!on(cx, &view));
    }
    click(cx, point(px(400.0), lower), MouseButton::Middle);
    assert!(on(cx, &view));
    cx.update(|_, app| view.update(app, |view, _| view.show_part(1)));
    assert!(!on(cx, &view), "another sheet starts at rest");
}

#[test]
fn over_frozen_rows_the_rest_scrolls_and_a_freeze_midway_too() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let mut cx = TestAppContext::single();
    let (view, cx) = sheet(&mut cx, &install);
    let freeze = |cx: &mut VisualTestContext| {
        cx.update(|_, app| view.update(app, |view, cx| view.set_frozen((0, 1024), cx)))
    };
    let frozen =
        |cx: &mut VisualTestContext| cx.update(|_, app| view.read(app).panes_along(false)[0]);
    freeze(cx);
    let (held, at) = (frozen(cx), point(px(400.0), px(110.0)));
    click(cx, at, MouseButton::Middle);
    hover(cx, at + point(px(0.0), px(200.0)), 200);
    assert!(scroll(cx, &view) > 0, "the rows below move");
    assert_eq!(frozen(cx), held, "the frozen ones stay");
    cx.simulate_keystrokes("escape");
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            view.set_frozen((0, 0), cx);
            view.scroll = (0, 0);
            view.cell.cursor = Some((0, 2560, 1280, 256));
            view.toggle_split(cx);
        })
    });
    let low = scroll(cx, &view);
    click(cx, at, MouseButton::Middle);
    hover(cx, at + point(px(0.0), px(200.0)), 100);
    assert_eq!(scroll(cx, &view), low, "the upper pane moves alone");
    // A freeze ends the split under the scroll.
    freeze(cx);
    pass(cx, 100);
    assert!(scroll(cx, &view) > 0, "the rest scrolls on");
}
