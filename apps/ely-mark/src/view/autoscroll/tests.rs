use std::time::Duration;

use ely_ui::autoscroll::ON;
use gpui::{
    Entity, Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext, point, px,
    size,
};

use super::super::{MarkView, Mode, tests::open};

fn long(mode: Mode, cx: &mut TestAppContext) -> (Entity<MarkView>, &mut VisualTestContext) {
    let text: String = (0..300).map(|n| format!("Paragraph {n}.\n\n")).collect();
    let (view, cx) = open(&text, cx);
    cx.simulate_resize(size(px(800.0), px(600.0)));
    view.update_in(cx, |view, window, cx| view.switch(mode, window, cx));
    pass(cx, 100);
    (view, cx)
}

fn click(cx: &mut VisualTestContext, at: Point<Pixels>, button: MouseButton) {
    cx.simulate_mouse_down(at, button, Modifiers::none());
    cx.simulate_mouse_up(at, button, Modifiers::none());
}

/// Draws at every 10 ms.
fn pass(cx: &mut VisualTestContext, ms: u64) {
    for _ in 0..ms / 10 {
        cx.executor().advance_clock(Duration::from_millis(10));
        cx.update(|window, app| {
            window.simulate_next_frame(app);
            window.refresh();
            window.draw(app).clear(app);
        });
    }
}

fn hover(cx: &mut VisualTestContext, at: Point<Pixels>, ms: u64) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
    pass(cx, ms);
}

/// The scroll and its end.
fn place(cx: &mut VisualTestContext, view: &Entity<MarkView>) -> (f32, f32) {
    view.read_with(cx, |view, cx| {
        let (at, end) = view.document().read(cx).scrolled(cx);
        (at.into(), end.into())
    })
}

fn on(cx: &mut VisualTestContext, view: &Entity<MarkView>) -> bool {
    view.read_with(cx, |view, _| view.autoscroll.is_some())
}

/// Whether the scroll's own step still asks for a frame.
fn steps(cx: &mut VisualTestContext, view: &Entity<MarkView>) -> bool {
    cx.executor().advance_clock(Duration::from_millis(40));
    view.update_in(cx, |view, _, cx| {
        let now = cx.background_executor().now();
        let (at, end) = view.document().read(cx).scrolled(cx);
        let auto = view.autoscroll.as_mut().expect("under way");
        auto.step(now, (f32::from(at).into(), f32::from(end).into()))
            .is_some()
    })
}

#[gpui::test]
fn a_middle_click_scrolls_every_mode_between_its_ends(cx: &mut TestAppContext) {
    for mode in Mode::ALL {
        let mut cx = cx.clone();
        let (view, cx) = long(mode, &mut cx);
        let from = point(px(400.0), px(300.0));
        let below = |by: f32| from + point(px(0.0), px(by));
        click(cx, from, MouseButton::Middle);
        if !ON {
            return assert!(!on(cx, &view), "only Windows scrolls this way");
        }
        assert!(on(cx, &view), "{mode:?}");
        hover(cx, below(5.0), 200);
        assert_eq!(place(cx, &view).0, 0.0, "{mode:?}: still at the mark");
        hover(cx, below(60.0), 200);
        let slow = place(cx, &view).0;
        assert!(slow > 0.0, "{mode:?}: down below the mark");
        hover(cx, below(250.0), 200);
        let fast = place(cx, &view).0 - slow;
        assert!(fast > 2.0 * slow, "{mode:?}: {slow}, {fast}");
        hover(cx, from, 100);
        let held = place(cx, &view).0;
        pass(cx, 100);
        assert_eq!(place(cx, &view).0, held, "{mode:?}: it rests at the mark");
        hover(cx, below(2500.0), 1500);
        let (at, end) = place(cx, &view);
        assert!(end - at < 0.5 && at > 3000.0, "{mode:?}: {at} of {end}");
        assert!(!steps(cx, &view), "{mode:?}: the end asks no frame");
        hover(cx, below(-250.0), 100);
        assert!(place(cx, &view).0 < end, "{mode:?}: a turn back moves");
        hover(cx, below(-2500.0), 1500);
        assert_eq!(place(cx, &view).0, 0.0, "{mode:?}: the top stops it");
        assert!(!steps(cx, &view), "{mode:?}: nor does the top");
        click(cx, below(100.0), MouseButton::Middle);
        assert!(!on(cx, &view), "{mode:?}: a second click ends it");
    }
}

#[gpui::test]
fn from_the_middle_it_scrolls_up_to_the_first_line(cx: &mut TestAppContext) {
    if !ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let (view, cx) = long(Mode::Visual, cx);
    // Blocks above are measured only as they near.
    view.update_in(cx, |view, window, cx| view.reveal((400, 0), window, cx));
    pass(cx, 50);
    let from = point(px(400.0), px(500.0));
    click(cx, from, MouseButton::Middle);
    hover(cx, from - point(px(0.0), px(1500.0)), 1500);
    let top = view.read_with(cx, |view, cx| view.place(cx).top);
    assert_eq!((top, place(cx, &view).0), (0, 0.0));
}

#[gpui::test]
fn clicks_keys_and_hiding_end_it_and_edit_nothing(cx: &mut TestAppContext) {
    if !ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let (view, cx) = long(Mode::Visual, cx);
    let at = point(px(400.0), px(300.0));
    let before = view.read_with(cx, |view, cx| view.place(cx));
    for button in [MouseButton::Left, MouseButton::Right] {
        click(cx, at, MouseButton::Middle);
        assert!(on(cx, &view));
        click(cx, at, button);
        assert!(!on(cx, &view), "{button:?} ends it");
    }
    let after = view.read_with(cx, |view, cx| view.place(cx));
    assert_eq!(after, before, "the caret and the view stay");
    assert!(
        view.read_with(cx, |view, _| view.offer.is_none()),
        "no menu"
    );
    click(cx, at, MouseButton::Middle);
    cx.simulate_keystrokes("x");
    assert!(!on(cx, &view), "a key ends it");
    assert!(!view.read_with(cx, |view, _| view.modified()));
    click(cx, at, MouseButton::Middle);
    view.update(cx, |view, _| view.hide());
    assert!(!on(cx, &view), "a hidden tab scrolls no more");
}

#[gpui::test]
fn from_a_block_being_edited_it_scrolls_away_and_stays(cx: &mut TestAppContext) {
    if !ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let (view, cx) = long(Mode::Visual, cx);
    let count = |cx: &mut VisualTestContext, typed: char| {
        let text = view.read_with(cx, |view, cx| view.document().read(cx).text(cx));
        text.matches(typed).count()
    };
    let at = (0..12)
        .map(|n| point(px(60.0), px(20.0 + 10.0 * n as f32)))
        .find(|at| {
            click(cx, *at, MouseButton::Left);
            cx.run_until_parked();
            pass(cx, 20);
            cx.simulate_input("y");
            count(cx, 'y') == 1
        })
        .expect("a press opens a block");
    let before = view.read_with(cx, |view, cx| view.place(cx));
    // Pressed on the open block itself.
    click(cx, at, MouseButton::Middle);
    assert!(on(cx, &view));
    hover(cx, at + point(px(0.0), px(400.0)), 1000);
    click(cx, at, MouseButton::Middle);
    let scrolled = place(cx, &view).0;
    pass(cx, 200);
    assert!(scrolled > 600.0, "far past the block: {scrolled}");
    assert_eq!(place(cx, &view).0, scrolled, "nothing pulls it back");
    let after = view.read_with(cx, |view, cx| view.place(cx));
    assert_eq!((after.line, after.column), (before.line, before.column));
}

#[gpui::test]
fn far_down_a_slow_scroll_gathers_what_f32_drops(cx: &mut TestAppContext) {
    if !ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let (view, cx) = open(&"x\n".repeat(15_000), cx);
    // Huge lines: the same height from a short text.
    cx.update(|window, _| window.set_rem_size(px(1600.0)));
    view.update_in(cx, |view, window, cx| view.switch(Mode::Source, window, cx));
    cx.simulate_resize(size(px(800.0), px(600.0)));
    let passes = |cx: &mut VisualTestContext, frames: usize| {
        for _ in 0..frames {
            cx.executor().advance_clock(Duration::from_millis(30));
            pass(cx, 10);
        }
    };
    passes(cx, 2);
    view.update(cx, |view, cx| {
        let document = view.document().clone();
        document.update(cx, |document, cx| document.scroll_by(px(20_000_000.0), cx))
    });
    passes(cx, 1);
    let (start, end) = place(cx, &view);
    assert!(
        start + 1.0 == start && end > start + 1000.0,
        "{start} of {end}"
    );
    let from = point(px(400.0), px(300.0));
    click(cx, from, MouseButton::Middle);
    cx.simulate_mouse_move(from + point(px(0.0), px(14.0)), None, Modifiers::none());
    passes(cx, 25);
    let slow = place(cx, &view).0;
    assert!(slow > start, "a slow scroll moves");
    cx.simulate_mouse_move(from + point(px(0.0), px(200.0)), None, Modifiers::none());
    passes(cx, 3);
    assert!(place(cx, &view).0 > slow, "and a faster one goes on");
}

#[gpui::test]
fn a_text_that_fits_starts_none(cx: &mut TestAppContext) {
    let (view, cx) = open("Short.\n", cx);
    pass(cx, 50);
    click(cx, point(px(300.0), px(20.0)), MouseButton::Middle);
    assert!(!on(cx, &view));
}

/// R30.58: the wheel takes the open block away and back.
#[gpui::test]
fn a_block_scrolled_away_and_back_still_takes_the_keys(cx: &mut TestAppContext) {
    let (view, cx) = long(Mode::Visual, cx);
    click(cx, point(px(300.0), px(40.0)), MouseButton::Left);
    pass(cx, 50);
    let first = |cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| {
            let doc = view.doc.lock().expect("the text");
            doc.current.lines().next().map_or(0, str::len)
        })
    };
    let before = first(cx);
    cx.simulate_input("a");
    assert_eq!(first(cx), before + 1, "the first block is open");
    let at = point(px(300.0), px(300.0));
    for (lines, key, typed) in [(-200.0, "b", 2), (200.0, "c", 3)] {
        for _ in 0..6 {
            cx.simulate_event(gpui::ScrollEvent {
                position: at,
                delta: gpui::ScrollDelta::Lines(point(0.0, lines)),
                ..Default::default()
            });
            pass(cx, 300);
        }
        let scrolled = place(cx, &view).0;
        if lines < 0.0 {
            assert!(scrolled > 1000.0, "{scrolled}");
        } else {
            assert_eq!(scrolled, 0.0, "back at the top");
        }
        cx.simulate_input(key);
        pass(cx, 50);
        assert_eq!(first(cx), before + typed, "{key} goes in it");
    }
}
