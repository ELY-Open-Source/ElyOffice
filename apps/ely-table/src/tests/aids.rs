use super::data::{cells, dropped, open, run};
use super::*;
use ely_gpui_component::theme::{ActiveTheme as _, ControlSize};
use ely_lok::sheet::Validation;
use gpui::{Modifiers, MouseButton, ParentElement as _, Styled as _, VisualTestContext, point, px};

struct Grid(Entity<Book>);

impl gpui::Render for Grid {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let grid = self.0.update(cx, |book, cx| book.grid(window, cx));
        gpui::div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .child(grid)
    }
}

/// What places the choices, for a failure's message.
fn placed(view: &Entity<ely_lok::LokView>, book: &Entity<Book>, app: &gpui::App) -> String {
    let read = view.read(app);
    format!(
        "scroll {:?}, zoom {}, frozen {:?}, viewport {:?}, origin {:?}, cell {:?} {:?}, tiles {}, choices {}",
        read.scroll(),
        read.zoom(),
        read.frozen(),
        read.viewport(),
        read.origin(),
        read.cell().address,
        read.cell().cursor,
        read.tile_count(),
        book.read(app).choices.is_some()
    )
}

fn frames(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

#[test]
fn ctrl_and_the_wheel_over_the_fill_handle_zoom() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    open(&mut cx, &book);
    let window = cx.add_window(|_, _| Grid(book.clone()));
    let mut shown = VisualTestContext::from_window(window.into(), &cx);
    frames(&mut shown);
    let (view, handle) = shown.update(|_, app| {
        let view = book.read(app).active_tab().expect("a tab").view.clone();
        let read = view.read(app);
        let (x, y, w, h) = read.cell().cursor.expect("the cell cursor");
        (
            view.clone(),
            read.origin() + read.place((x + w, y + h)) - point(px(1.0), px(1.0)),
        )
    });
    let secondary = match cfg!(target_os = "macos") {
        true => Modifiers {
            platform: true,
            ..Default::default()
        },
        false => Modifiers {
            control: true,
            ..Default::default()
        },
    };
    shown.simulate_event(gpui::ScrollEvent {
        position: handle,
        delta: gpui::ScrollDelta::Lines(point(0.0, 1.0)),
        modifiers: secondary,
        ..Default::default()
    });
    frames(&mut shown);
    assert_eq!(
        shown.update(|_, app| view.read(app).zoom()),
        1.25,
        "the handle let the wheel through"
    );
}

#[test]
fn the_click_that_ends_a_scroll_takes_no_fill_handle() {
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    cx.update(ely_gpui_component::init_for_tests);
    open(&mut cx, &book);
    let window = cx.add_window(|_, _| Grid(book.clone()));
    let mut shown = VisualTestContext::from_window(window.into(), &cx);
    frames(&mut shown);
    let (view, handle) = shown.update(|_, app| {
        let view = book.read(app).active_tab().expect("a tab").view.clone();
        let read = view.read(app);
        let (x, y, w, h) = read.cell().cursor.expect("the cell cursor");
        let corner = read.origin() + read.place((x + w, y + h));
        (view.clone(), corner - point(px(1.0), px(1.0)))
    });
    let none = Modifiers::none();
    let left = gpui::MouseButton::Left;
    let held = |shown: &mut VisualTestContext| shown.update(|_, app| book.read(app).drag.is_some());
    let apart = handle + point(px(0.0), px(5.0));
    shown.simulate_mouse_down(apart, gpui::MouseButton::Middle, none);
    shown.simulate_mouse_up(apart, gpui::MouseButton::Middle, none);
    frames(&mut shown);
    assert!(shown.update(|_, app| view.read(app).autoscrolling()));
    shown.simulate_mouse_down(handle, left, none);
    assert!(!held(&mut shown), "no fill starts");
    shown.simulate_mouse_up(handle, left, none);
    frames(&mut shown);
    assert!(!shown.update(|_, app| view.read(app).autoscrolling()));
    shown.simulate_mouse_down(handle, left, none);
    assert!(held(&mut shown), "the handle is back");
    shown.simulate_mouse_up(handle, left, none);
}

#[test]
fn validation_choices_close_when_the_view_moves_and_can_reopen() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    open(&mut cx, &book);
    run(&mut cx, &book, "cell.goto", &["E20"]);
    let rule = Validation {
        kind: "list".into(),
        operator: "equal".into(),
        list: vec!["Red".into()],
        dropdown: true,
        error_style: "stop".into(),
        ..Validation::default()
    };
    run(&mut cx, &book, "rules.validation", &[&rule.to_json()]);
    let window = cx.add_window(|_, _| Grid(book.clone()));
    let mut shown = VisualTestContext::from_window(window.into(), &cx);
    frames(&mut shown);
    let (id, view, geometry) = shown.update(|_, app| {
        let tab = book.read(app).active_tab().unwrap();
        (tab.id, tab.view.clone(), tab.extra.geometry.clone())
    });
    for change in 0..4 {
        shown.update(|_, app| {
            view.update(app, |view, cx| {
                view.set_frozen((0, 0), cx);
                view.set_zoom(1.0, cx);
                view.show((0, 0, 1, 1), cx);
            })
        });
        frames(&mut shown);
        shown.update(|_, app| {
            book.update(app, |book, cx| {
                book.offer_choices(id, None, (4, 19), cx);
            })
        });
        settle(&shown, |app| book.read(app).choices.is_some());
        let opened = shown.update(|_, app| placed(&view, &book, app));
        frames(&mut shown);
        let drawn = shown.update(|_, app| placed(&view, &book, app));
        assert!(
            shown.debug_bounds("menu-row-Red").is_some(),
            "change {change}: the menu shows; opened at {opened}; drawn at {drawn}"
        );
        shown.update(|_, app| {
            view.update(app, |view, cx| {
                let (width, height) = view.viewport();
                let edge = view.twips_at(point(px(width), px(height)));
                match change {
                    0 => view.show(
                        (0, geometry.rows.start(geometry.rows.at(edge.1) + 2), 1, 1),
                        cx,
                    ),
                    1 => view.show(
                        (
                            geometry.columns.start(geometry.columns.at(edge.0) + 2),
                            0,
                            1,
                            1,
                        ),
                        cx,
                    ),
                    2 => view.set_zoom(1.25, cx),
                    _ => {}
                }
            })
        });
        if change == 3 {
            // The kernel's freeze: its later reports keep it.
            shown.update(|_, app| {
                book.update(app, |book, cx| book.run_active("view.freeze_row", &[], cx))
            });
            let row = geometry.rows.start(1);
            settle(&shown, |app| view.read(app).frozen() == (0, row));
        }
        frames(&mut shown);
        shown.update(|_, app| {
            let read = view.read(app);
            let at = placed(&view, &book, app);
            assert!(
                read.is_visible(read.cell().cursor.unwrap()),
                "change {change} keeps the cell in view: {at}"
            );
            assert!(
                book.read(app).choices.is_none(),
                "change {change} closes choices: {at}"
            );
        });
        assert!(
            shown.debug_bounds("menu-row-Red").is_none(),
            "change {change} hides the menu"
        );
    }
    shown.update(|_, app| {
        book.update(app, |book, cx| {
            book.offer_choices(id, None, (4, 19), cx);
        })
    });
    settle(&shown, |app| book.read(app).choices.is_some());
    frames(&mut shown);
    let red = shown.debug_bounds("menu-row-Red");
    let at = shown.update(|_, app| placed(&view, &book, app));
    let red = red.unwrap_or_else(|| panic!("reopened menu: {at}"));
    shown.simulate_click(red.center(), Modifiers::none());
    assert_eq!(cells(&mut cx, &book, "E20:F20"), "Red");
}

#[test]
fn validation_aids_hide_outside_the_view_and_remain_in_frozen_rows() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    open(&mut cx, &book);
    run(&mut cx, &book, "cell.goto", &["E2"]);
    let rule = Validation {
        kind: "list".into(),
        operator: "equal".into(),
        list: vec!["Red".into()],
        dropdown: true,
        show_input: true,
        input_message: "Pick a color".into(),
        error_style: "stop".into(),
        ..Validation::default()
    };
    run(&mut cx, &book, "rules.validation", &[&rule.to_json()]);
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .unwrap()
            .extra
            .rule
            .as_ref()
            .is_some_and(|(at, _)| at.1 == "E2")
    });
    let window = cx.add_window(|_, _| Grid(book.clone()));
    let mut shown = VisualTestContext::from_window(window.into(), &cx);
    frames(&mut shown);
    let (view, far, frozen) = shown.update(|_, app| {
        let tab = book.read(app).active_tab().unwrap();
        (
            tab.view.clone(),
            (0, tab.extra.geometry.rows.start(100), 1280, 256),
            (0, tab.extra.geometry.rows.start(2)),
        )
    });
    let count = |shown: &mut VisualTestContext| {
        shown.update(|_, app| book.update(app, |book, cx| book.cell_aids(&view, cx).len()))
    };
    // The kernel's cursor reports arrive on their own thread.
    let until = |shown: &mut VisualTestContext, want: usize, why: &str| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while count(shown) != want {
            assert!(
                std::time::Instant::now() < deadline,
                "{why}: {} aids",
                count(shown)
            );
            frames(shown);
        }
    };
    until(&mut shown, 2, "visible arrow and input help");
    shown.update(|_, app| view.update(app, |view, cx| view.show(far, cx)));
    until(&mut shown, 0, "scrolling away hides both aids");
    shown.update(|_, app| view.update(app, |view, cx| view.set_frozen(frozen, cx)));
    until(&mut shown, 2, "a visible frozen row retains its aids");
}

#[test]
fn validation_help_and_arrow_do_not_select_the_cells_behind_them() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    open(&mut cx, &book);
    run(&mut cx, &book, "cell.goto", &["E2"]);
    let rule = Validation {
        kind: "list".into(),
        operator: "equal".into(),
        list: vec!["Red".into(), "Green".into()],
        dropdown: true,
        show_input: true,
        input_message: "Pick a color".into(),
        error_style: "stop".into(),
        ..Validation::default()
    };
    run(&mut cx, &book, "rules.validation", &[&rule.to_json()]);
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .and_then(|tab| tab.extra.rule.as_ref())
            .is_some_and(|(at, rule)| at.1 == "E2" && rule.input_message == "Pick a color")
    });
    let window = cx.add_window(|_, _| Grid(book.clone()));
    let mut shown = VisualTestContext::from_window(window.into(), &cx);
    frames(&mut shown);
    let (view, help, arrow, handle) = shown.update(|window, app| {
        let view = book.read(app).active_tab().expect("a tab").view.clone();
        let read = view.read(app);
        let (x, y, w, h) = read.cell().cursor.expect("the cell cursor");
        let help = read.origin() + read.place((x, y + h)) + point(px(8.0), px(8.0));
        // The arrow's lower corner hangs below a default row.
        let tall = app
            .theme()
            .control_height(ControlSize::Sm)
            .to_pixels(window.rem_size());
        let corner = point(tall - px(1.0), tall - px(1.0));
        let arrow = read.origin() + read.place((x + w, y)) + corner;
        let handle = read.origin() + read.place((x + w, y + h)) - point(px(1.0), px(1.0));
        (view.clone(), help, arrow, handle)
    });
    let sent = shown.update(|_, app| view.read(app).sent());
    shown.simulate_mouse_down(handle, MouseButton::Left, Modifiers::none());
    assert!(
        shown.update(|_, app| matches!(book.read(app).drag, Some(crate::grid::Drag::Fill { .. })))
    );
    shown.simulate_mouse_move(help, MouseButton::Left, Modifiers::none());
    shown.simulate_mouse_up(help, MouseButton::Left, Modifiers::none());
    assert!(
        shown.update(|_, app| book.read(app).drag.is_none()),
        "releasing over help must end the drag"
    );
    shown.simulate_click(help, Modifiers::none());
    assert_eq!(
        shown.update(|_, app| view.read(app).sent()),
        sent,
        "help never sends a grid click"
    );
    shown.simulate_mouse_down(arrow, MouseButton::Left, Modifiers::none());
    assert_eq!(
        shown.update(|_, app| view.read(app).sent()),
        sent,
        "the arrow press stays outside the grid"
    );
    shown.simulate_mouse_up(arrow, MouseButton::Left, Modifiers::none());
    settle(&shown, |app| book.read(app).choices.is_some());
    frames(&mut shown);
    shown.update(|_, app| {
        assert_eq!(view.read(app).cell().address, "E2");
        assert_eq!(
            view.read(app).sent(),
            sent,
            "the arrow release also stays outside the grid"
        );
        assert_eq!(
            book.read(app).choices.as_ref().expect("the menu").values,
            ["Red", "Green"]
        );
    });
    let red = shown
        .debug_bounds("menu-row-Red")
        .expect("the Red menu item");
    shown.simulate_click(red.center(), Modifiers::none());
    // An empty F2 adds nothing after E2's tab.
    assert_eq!(
        cells(&mut cx, &book, "E2:F2"),
        "Red",
        "the value lands in E2 and F2 stays empty"
    );
}

#[test]
fn a_filter_button_held_until_its_menu_opens_still_filters() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    open(&mut cx, &book);
    run(&mut cx, &book, "cell.goto", &["A1"]);
    run(&mut cx, &book, "data.autofilter", &[]);
    let window = cx.add_window(|_, _| Grid(book.clone()));
    let mut shown = VisualTestContext::from_window(window.into(), &cx);
    frames(&mut shown);
    let (view, button, asked) = shown.update(|_, app| {
        let tab = book.read(app).active_tab().expect("a tab");
        let read = tab.view.read(app);
        let (x, y, w, h) = read.cell().cursor.expect("the cell cursor");
        let button = read.origin() + read.place((x + w - 60, y + h / 2));
        (tab.view.clone(), button, tab.extra.requests)
    });
    shown.simulate_mouse_down(button, MouseButton::Left, Modifiers::none());
    settle(&cx, |app| {
        let book = book.read(app);
        let tab = book.active_tab().expect("a tab");
        tab.extra.requests > asked
            && tab.view.read(app).settled()
            && (book.dialog.is_some() || book.core.waiting.iter().any(|(id, _)| *id == tab.id))
    });
    frames(&mut shown);
    shown.simulate_mouse_up(button, MouseButton::Left, Modifiers::none());
    settle(&cx, |app| {
        view.read(app).settled() && matches!(book.read(app).dialog, Some(Dialog::Column { .. }))
    });
    update(&mut cx, &book, |book, cx| {
        let Some(Dialog::Column { picked, .. }) = &mut book.dialog else {
            unreachable!("checked above");
        };
        *picked = vec!["c".into()];
        book.column_asked(None, cx);
    });
    assert_eq!(dropped(&mut cx, &book, 0), ["a", "b"], "the filter applies");
}

/// S and T both filtered at A1; S shown.
fn filtered_pair(cx: &mut TestAppContext, book: &Entity<Book>) {
    open(cx, book);
    run(cx, book, "sheet.insert", &["T", "2"]);
    settle(cx, |app| sheet_names(app, book) == ["S", "T"]);
    update(cx, book, |book, cx| book.show_sheet(0, cx));
    run(cx, book, "cell.goto", &["A1"]);
    run(cx, book, "data.autofilter", &[]);
    update(cx, book, |book, cx| book.show_sheet(1, cx));
    for (cell, text) in [("A1", "Name"), ("A2", "p"), ("A3", "q")] {
        run(cx, book, "cell.goto", &[cell]);
        run(cx, book, "cell.enter", &[text]);
    }
    run(cx, book, "cell.goto", &["A1"]);
    run(cx, book, "data.autofilter", &[]);
    update(cx, book, |book, cx| book.show_sheet(0, cx));
    run(cx, book, "cell.goto", &["A1"]);
}

/// Presses S's filter, then switches to T; asserts no menu.
fn press_then_switch(cx: &mut TestAppContext, book: &Entity<Book>, at_once: bool) {
    let window = cx.add_window(|_, _| Grid(book.clone()));
    let mut shown = VisualTestContext::from_window(window.into(), cx);
    frames(&mut shown);
    let (id, button, asked) = shown.update(|_, app| {
        let tab = book.read(app).active_tab().expect("a tab");
        let read = tab.view.read(app);
        let (x, y, w, h) = read.cell().cursor.expect("the cell cursor");
        let button = read.origin() + read.place((x + w - 60, y + h / 2));
        (tab.id, button, tab.extra.requests)
    });
    shown.simulate_mouse_down(button, MouseButton::Left, Modifiers::none());
    if at_once {
        update(cx, book, |book, cx| book.show_sheet(1, cx));
    }
    settle(cx, |app| {
        let book = book.read(app);
        let tab = book.tab(id).expect("the tab");
        tab.extra.requests > asked && book.core.waiting.iter().any(|(at, _)| *at == id)
    });
    if !at_once {
        update(cx, book, |book, cx| book.show_sheet(1, cx));
    }
    shown.simulate_mouse_up(button, MouseButton::Left, Modifiers::none());
    idle(cx, book, id);
    assert!(
        book.read_with(cx, |book, _| book.dialog.is_none()),
        "no menu opens on T"
    );
    assert_eq!(
        dropped(cx, book, 0),
        Vec::<String>::new(),
        "T keeps every row"
    );
}

/// Waits until tab `id` has no input, waiter or read.
fn idle(cx: &TestAppContext, book: &Entity<Book>, id: u64) {
    settle(cx, |app| {
        let book = book.read(app);
        let tab = book.tab(id).expect("the tab");
        tab.view.read(app).settled()
            && book.core.waiting.is_empty()
            && std::rc::Rc::strong_count(&tab.busy) == 1
    });
}

#[test]
fn a_filter_menu_held_across_a_sheet_switch_drops() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    filtered_pair(&mut cx, &book);
    press_then_switch(&mut cx, &book, false);
}

#[test]
fn a_filter_press_followed_by_a_sheet_switch_opens_no_menu() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    filtered_pair(&mut cx, &book);
    press_then_switch(&mut cx, &book, true);
}

#[test]
fn a_choice_list_asked_before_a_sheet_switch_opens_none() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    open(&mut cx, &book);
    run(&mut cx, &book, "sheet.insert", &["T", "2"]);
    settle(&cx, |app| sheet_names(app, &book) == ["S", "T"]);
    for (sheet, value) in [(1, "Blue"), (0, "Red")] {
        update(&mut cx, &book, |book, cx| book.show_sheet(sheet, cx));
        run(&mut cx, &book, "cell.goto", &["E2"]);
        let rule = Validation {
            kind: "list".into(),
            operator: "equal".into(),
            list: vec![value.into()],
            dropdown: true,
            error_style: "stop".into(),
            ..Validation::default()
        };
        run(&mut cx, &book, "rules.validation", &[&rule.to_json()]);
    }
    let (id, asked) = cx.update(|app| {
        let tab = book.read(app).active_tab().expect("a tab");
        (tab.id, tab.extra.requests)
    });
    cx.update(|app| {
        let book = book.read(app);
        let mut worker = book.core.worker.lock().expect("the worker lock");
        let doc = &book.tab(id).expect("the tab").doc;
        // Alt+Down asks the kernel for the list.
        worker.post_key(doc, 0, 1024 | 0x4000).expect("Alt+Down");
    });
    update(&mut cx, &book, |book, cx| book.show_sheet(1, cx));
    settle(&cx, |app| {
        book.read(app)
            .tab(id)
            .is_some_and(|tab| tab.extra.requests > asked)
    });
    idle(&cx, &book, id);
    assert!(
        book.read_with(&cx, |book, _| book.choices.is_none()),
        "no list opens on T"
    );
}
