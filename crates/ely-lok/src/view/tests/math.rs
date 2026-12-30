//! A formula opens in the app, never in place (#270).

use std::{cell::Cell, rc::Rc};

use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext};

use super::commands::settle;
use super::*;

struct Shown(Entity<LokView>);

impl gpui::Render for Shown {
    fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
        use gpui::{ParentElement as _, Styled as _};
        gpui::div().size_full().child(self.0.clone())
    }
}

/// Waits for every report, the formula `selected` or not.
#[track_caller]
fn still(cx: &mut VisualTestContext, view: &Entity<LokView>, selected: bool) {
    let done = settle(cx, |app| {
        let view = view.read(app);
        // Its place may come after the word on it.
        let placed = view.graphic.is_some() || !selected;
        view.reported(view.sent) && view.math_selected() == selected && placed
    });
    let (sent, reported, now, place) = cx.update(|_, app| {
        let view = view.read(app);
        let now = view.math_selected();
        (view.sent, view.reported(view.sent), now, view.graphic)
    });
    assert!(
        done,
        "sent {sent}, reported {reported}, formula selected {now} at {place:?}, not {selected}"
    );
}

/// A shown view, its `formula` selected, and its openings.
fn shown<'a>(
    cx: &'a mut TestAppContext,
    install: &std::path::Path,
    formula: &str,
) -> (Entity<LokView>, Rc<Cell<usize>>, &'a mut VisualTestContext) {
    cx.update(ely_gpui_component::init_for_tests);
    let (view, _) = cx.update(|app| live_view(app, install));
    let opened = Rc::new(Cell::new(0));
    let count = Rc::clone(&opened);
    cx.update(|app| {
        app.subscribe(&view, move |_, _: &crate::FormulaOpened, _| {
            count.set(count.get() + 1)
        })
        .detach();
        app.subscribe(&view, |_, error: &crate::LokError, _| {
            panic!("no error shows: {}", error.0)
        })
        .detach();
    });
    let (_, cx) = cx.add_window_view(|_, _| Shown(view.clone()));
    cx.run_until_parked();
    cx.update(|window, app| {
        view.read(app).focus_handle().clone().focus(window, app);
        view.update(app, |view, _| view.run("formula.insert", &[formula]))
    })
    .expect("the formula queues");
    still(cx, &view, true);
    let scroll = cx.update(|_, app| view.read(app).scroll);
    assert_eq!(scroll, (0, 0), "a formula in sight scrolls nothing");
    (view, opened, cx)
}

/// The drag pressed at `away` moved the page from `start`.
#[track_caller]
fn scrolled(
    cx: &mut VisualTestContext,
    view: &Entity<LokView>,
    start: (i32, i32),
    away: Point<Pixels>,
) {
    cx.update(|_, app| {
        let view = view.read(app);
        assert!(
            view.scroll.1 > start.1,
            "the text's own drag scrolls: {start:?} to {:?}, pressed {away:?} in {:?} at {:?}, \
             dragging {}, ticking {}, grip {}, graphic {:?}, document {:?}",
            view.scroll,
            view.viewport,
            view.origin,
            view.is_dragging(),
            view.edge_runs(),
            view.grip.is_some(),
            view.graphic,
            view.doc_size,
        );
    });
}

/// One step of the user's, all sent before any answer.
#[derive(Clone, Copy)]
enum Step {
    Key(&'static str),
    Down(MouseButton, usize),
    Up(MouseButton, usize),
    /// The pointer moves a pixel.
    Hover,
    /// The held left button goes below the view.
    Below,
    /// The edge's timer fires.
    Tick,
}

use Step::{Below, Down, Hover, Key, Tick, Up};

const LEFT: MouseButton = MouseButton::Left;

/// A window point `right` twips off the formula's middle.
fn off(cx: &mut VisualTestContext, view: &Entity<LokView>, right: i32) -> Point<Pixels> {
    cx.update(|_, app| {
        let view = view.read(app);
        let (x, y, w, h) = view.graphic.expect("selected");
        view.window_point((x + w / 2 + right, y + h / 2))
    })
}

/// Runs `steps` at once, `right` twips off the middle.
fn act(cx: &mut VisualTestContext, view: &Entity<LokView>, right: i32, ctrl: bool, steps: &[Step]) {
    let at = off(cx, view, right);
    act_at(cx, view, at, ctrl, steps);
}

fn act_at(
    cx: &mut VisualTestContext,
    view: &Entity<LokView>,
    at: Point<Pixels>,
    ctrl: bool,
    steps: &[Step],
) {
    cx.update(|window, app| {
        let modifiers = match ctrl {
            true => Modifiers::control(),
            false => Modifiers::none(),
        };
        for step in steps {
            let event = match *step {
                Key(key) => {
                    let key = gpui::Keystroke::parse(key).expect("a key");
                    window.dispatch_keystroke(key, app);
                    continue;
                }
                Down(button, click_count) => gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                    position: at,
                    button,
                    modifiers,
                    click_count,
                    first_mouse: false,
                }),
                Up(button, click_count) => gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                    position: at,
                    button,
                    modifiers,
                    click_count,
                }),
                Tick => {
                    view.update(app, |view, cx| view.edge_tick(cx));
                    continue;
                }
                Below => gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                    position: point(at.x, px(260.0)),
                    pressed_button: Some(LEFT),
                    modifiers,
                }),
                Hover => gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                    position: at + point(px(1.0), px(0.0)),
                    pressed_button: None,
                    modifiers,
                }),
            };
            window.dispatch_event(event, app);
        }
    });
}

/// The selected formula's text.
fn text(cx: &mut VisualTestContext, view: &Entity<LokView>) -> Option<String> {
    cx.update(|_, app| {
        let view = view.read(app);
        let mut worker = view.worker.lock().expect("the worker lock");
        let json = worker.values(&view.doc, ".uno:Formula").expect("it reads");
        crate::review::formula(&json).expect("it parses")
    })
}

const WIDE: &str = "{a + b + c + d + e + f} over {g + h + i + j + k + l}";

#[test]
fn a_double_click_and_return_open_the_formula_once_each() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    // A small one's middle is under a handle.
    for formula in ["a over b", WIDE] {
        let mut cx = TestAppContext::single();
        let (view, opened, cx) = shown(&mut cx, &install, formula);
        let double = [
            Down(LEFT, 1),
            Up(LEFT, 1),
            Hover,
            Down(LEFT, 2),
            Up(LEFT, 2),
        ];
        act(cx, &view, 0, false, &double);
        still(cx, &view, true);
        assert_eq!(opened.get(), 1, "{formula}: the double click opens it");
        act(cx, &view, 0, false, &[Key("enter")]);
        still(cx, &view, true);
        assert_eq!(opened.get(), 2, "{formula}: Return opens it");
        assert_eq!(text(cx, &view).as_deref(), Some(formula));
        assert!(!cx.update(|_, app| view.read(app).math_in_place()));
    }
}

#[test]
fn input_that_left_the_formula_first_opens_nothing() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let away = [Down(LEFT, 1), Up(LEFT, 1), Key("enter")];
    let gone = [
        Key("delete"),
        Down(LEFT, 1),
        Up(LEFT, 1),
        Down(LEFT, 2),
        Up(LEFT, 2),
    ];
    for (right, steps) in [(3000, &away[..]), (0, &gone[..])] {
        let mut cx = TestAppContext::single();
        let (view, opened, cx) = shown(&mut cx, &install, WIDE);
        act(cx, &view, right, false, steps);
        still(cx, &view, false);
        assert_eq!(opened.get(), 0, "{right}");
    }
}

#[test]
fn a_right_press_meanwhile_leaves_the_next_click_whole() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let (view, opened, cx) = shown(&mut cx, &install, WIDE);
    let right = MouseButton::Right;
    let steps = [
        Down(LEFT, 1),
        Up(LEFT, 1),
        Down(LEFT, 2),
        Down(right, 1),
        Up(LEFT, 2),
        Up(right, 1),
    ];
    act(cx, &view, 0, false, &steps);
    still(cx, &view, true);
    assert_eq!(opened.get(), 1);
    act(cx, &view, 3000, false, &[Down(LEFT, 1), Up(LEFT, 1)]);
    still(cx, &view, false);
    assert!(!cx.update(|_, app| view.read(app).is_dragging()));
}

#[test]
fn an_in_place_edit_the_kernel_began_ends_and_opens_it() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let (view, opened, cx) = shown(&mut cx, &install, WIDE);
    // With Ctrl the kernel gets the double click.
    let double = [Down(LEFT, 1), Up(LEFT, 1), Down(LEFT, 2), Up(LEFT, 2)];
    act(cx, &view, 0, true, &double);
    assert!(settle(cx, |_| opened.get() == 1), "it opens in the app");
    still(cx, &view, true);
    assert!(!cx.update(|_, app| view.read(app).math_in_place()));
    assert_eq!(text(cx, &view).as_deref(), Some(WIDE));
    act(cx, &view, 0, false, &[Key("enter")]);
    still(cx, &view, true);
    assert_eq!(opened.get(), 2, "Return opens it again");
}

#[test]
fn a_press_kept_for_a_formula_never_scrolls_the_page() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let twice = [Down(LEFT, 1), Up(LEFT, 1), Down(LEFT, 2), Below, Tick, Tick];
    // Selected or not yet, with Ctrl, and a third press.
    for (selected, ctrl, third) in [
        (true, false, false),
        (false, false, false),
        (true, true, false),
        (true, false, true),
    ] {
        let what = format!("selected {selected}, Ctrl {ctrl}, third {third}");
        let mut cx = TestAppContext::single();
        let (view, opened, cx) = shown(&mut cx, &install, WIDE);
        // Far shorter than the page.
        cx.simulate_resize(size(px(800.0), px(200.0)));
        cx.run_until_parked();
        let at = off(cx, &view, 0);
        if !selected {
            act(cx, &view, 3000, false, &[Down(LEFT, 1), Up(LEFT, 1)]);
            still(cx, &view, false);
        }
        let start = cx.update(|_, app| view.read(app).scroll);
        act_at(cx, &view, at, ctrl, &twice);
        assert!(settle(cx, |_| opened.get() == 1), "{what}");
        if third {
            let steps = [Up(LEFT, 2), Down(LEFT, 3), Below, Tick];
            act_at(cx, &view, at, ctrl, &steps);
        }
        assert!(settle(cx, |app| view
            .read(app)
            .reported(view.read(app).sent)));
        for _ in 0..5 {
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(40));
            cx.executor().tick();
        }
        let now = cx.update(|_, app| view.read(app).scroll);
        assert_eq!(now, start, "{what}: the page stays");
        act_at(cx, &view, at, ctrl, &[Up(LEFT, 2)]);
        still(cx, &view, true);
        assert_eq!(opened.get(), 1, "{what}");
    }
}

#[test]
fn a_formula_opened_late_leaves_the_next_drag_alone() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let (view, opened, cx) = shown(&mut cx, &install, WIDE);
    cx.simulate_resize(size(px(800.0), px(200.0)));
    cx.run_until_parked();
    let (at, away) = (off(cx, &view, 0), off(cx, &view, 3000));
    let start = cx.update(|_, app| view.read(app).scroll);
    let double = [Down(LEFT, 1), Up(LEFT, 1), Down(LEFT, 2), Up(LEFT, 2)];
    act_at(cx, &view, at, false, &double);
    act_at(cx, &view, away, false, &[Down(LEFT, 1), Below]);
    still(cx, &view, false);
    assert_eq!(opened.get(), 1);
    assert!(cx.update(|_, app| view.read(app).is_dragging()));
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(40));
    cx.run_until_parked();
    scrolled(cx, &view, start, away);
    act_at(cx, &view, away, false, &[Up(LEFT, 1)]);
    assert!(!cx.update(|_, app| view.read(app).is_dragging()));
}

#[test]
fn a_press_after_a_lost_release_starts_where_it_is() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let (view, _, cx) = shown(&mut cx, &install, WIDE);
    cx.simulate_resize(size(px(800.0), px(200.0)));
    cx.run_until_parked();
    let (at, away) = (off(cx, &view, 0), off(cx, &view, 3000));
    let start = cx.update(|_, app| view.read(app).scroll);
    let held = [Down(LEFT, 1), Up(LEFT, 1), Down(LEFT, 2), Below, Tick];
    act_at(cx, &view, at, false, &held);
    // The second release never came; the pointer rests here.
    act_at(cx, &view, away, false, &[Down(LEFT, 1), Tick, Tick]);
    let now = cx.update(|_, app| view.read(app).scroll);
    assert_eq!(now, start, "the page stays under a resting pointer");
    act_at(cx, &view, away, false, &[Up(LEFT, 1)]);
    still(cx, &view, false);
}

#[test]
fn a_handle_or_border_held_after_a_lost_release_keeps_the_page() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    for border in [false, true] {
        let mut cx = TestAppContext::single();
        let (view, cx) = if border {
            cx.update(ely_gpui_component::init_for_tests);
            let table = super::borders::TABLE;
            let (view, _) = cx.update(|app| live_view_of(app, &install, "table.fodt", table));
            let (_, cx) = cx.add_window_view(|_, _| Shown(view.clone()));
            (view, cx)
        } else {
            let (view, _, cx) = shown(&mut cx, &install, WIDE);
            (view, cx)
        };
        cx.simulate_resize(size(px(800.0), px(200.0)));
        cx.run_until_parked();
        let (away, on) = cx.update(|_, app| {
            view.update(app, |view, _| {
                let (x, y) = if border {
                    let table = super::borders::borders_read(view);
                    let (columns, rows) = (&table.columns, &table.rows);
                    let line = columns.offset + columns.inner[0].position;
                    // Off the line between the rows, itself a border.
                    (line, rows.offset + (rows.left + rows.inner[0].position) / 2)
                } else {
                    let (x, y, w, h) = view.graphic.expect("selected");
                    (x + w, y + h / 2)
                };
                (view.window_point((x + 1500, y)), view.window_point((x, y)))
            })
        });
        let start = cx.update(|_, app| view.read(app).scroll);
        // The text's own drag never hears its release.
        act_at(cx, &view, away, false, &[Down(LEFT, 1), Below]);
        let sent = cx.update(|_, app| view.read(app).sent);
        act_at(cx, &view, on, false, &[Down(LEFT, 1), Tick, Below, Tick]);
        cx.update(|_, app| {
            let view = view.read(app);
            assert!(view.grip.is_some() || view.holds_border(), "{border}: held");
            assert_eq!(view.scroll, start, "{border}: the page stays");
            assert_eq!(view.sent, sent + 1, "{border}: the lost release alone");
        });
        act_at(cx, &view, on, false, &[Up(LEFT, 1), Below, Tick]);
        cx.update(|_, app| {
            let view = view.read(app);
            assert!(!view.is_dragging(), "{border}: released");
            assert_eq!(view.scroll, start, "{border}: the page stays after");
        });
    }
}

#[test]
fn an_in_place_report_come_late_leaves_the_next_drag_alone() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let (view, opened, cx) = shown(&mut cx, &install, WIDE);
    cx.simulate_resize(size(px(800.0), px(200.0)));
    cx.run_until_parked();
    let (at, away) = (off(cx, &view, 0), off(cx, &view, 3000));
    let start = cx.update(|_, app| view.read(app).scroll);
    let double = [Down(LEFT, 1), Up(LEFT, 1), Down(LEFT, 2), Up(LEFT, 2)];
    act_at(cx, &view, at, true, &double);
    act_at(cx, &view, away, false, &[Down(LEFT, 1), Below]);
    // The double click's report, only now.
    let late = crate::Events {
        formula: true,
        in_place: true,
        ..crate::Events::default()
    };
    cx.update(|_, app| view.update(app, |view, cx| view.take_math(&late, cx)));
    assert_eq!(opened.get(), 1);
    act_at(cx, &view, away, false, &[Tick]);
    scrolled(cx, &view, start, away);
    act_at(cx, &view, away, false, &[Up(LEFT, 1)]);
}

#[test]
fn a_kept_press_stops_the_timer_its_release_lost_or_not() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    // Kept by the worker, or edited in place with Ctrl.
    for ctrl in [false, true] {
        let mut cx = TestAppContext::single();
        let (view, opened, cx) = shown(&mut cx, &install, WIDE);
        cx.simulate_resize(size(px(800.0), px(200.0)));
        cx.run_until_parked();
        let at = off(cx, &view, 0);
        let ticks = |cx: &mut VisualTestContext| view.update(cx, |view, cx| view.edge_tick(cx));
        let held = [Down(LEFT, 1), Up(LEFT, 1), Down(LEFT, 2), Below];
        act_at(cx, &view, at, ctrl, &held);
        assert!(ticks(cx), "it waits for the worker's word");
        assert!(settle(cx, |app| {
            let view = view.read(app);
            opened.get() == 1 && view.reported(view.sent)
        }));
        act_at(cx, &view, at, ctrl, &[Hover]);
        assert!(!ticks(cx), "Ctrl {ctrl}: no idle ticks");
        let logged = cx.update(|_, app| view.read(app).edge_runs());
        act_at(cx, &view, at, ctrl, &[Below, Below]);
        let now = cx.update(|_, app| view.read(app).edge_runs());
        assert_eq!((logged, now), (false, false), "Ctrl {ctrl}: none anew");
    }
}
