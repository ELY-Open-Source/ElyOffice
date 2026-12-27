use ely_lok::sheet::{self, Layout};
use gpui::{Modifiers, MouseButton, MouseDownEvent, MouseUpEvent};

use super::data::{cells, open, quiet, run};
use super::edges::shown;
use super::menu::frames;
use super::tables::{rooted, warned};
use super::*;
use crate::analysis::Asked;

/// Reads through the active tab's worker.
fn read<T>(cx: &mut TestAppContext, book: &Entity<Book>, what: &str, parse: fn(&str) -> T) -> T {
    quiet(cx, book);
    cx.update(|app| {
        let book = book.read(app);
        let tab = book.active_tab().expect("a tab");
        let mut worker = book.core.worker.lock().expect("the worker lock");
        parse(&worker.values(&tab.doc, what).expect("the read"))
    })
}

fn ask(cx: &mut TestAppContext, book: &Entity<Book>, asked: Asked, is: fn(&Dialog) -> bool) {
    update(cx, book, |book, cx| {
        book.dialog = None;
        book.ask(asked, cx)
    });
    settle(cx, |app| book.read(app).dialog.as_ref().is_some_and(is));
}

#[test]
fn a_pivot_table_is_made_then_changed_in_place() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open(&mut cx, &book);
    run(&mut cx, &book, "cell.goto", &["B3"]);
    ask(&mut cx, &book, Asked::Pivot, |dialog| {
        matches!(dialog, Dialog::Pivot { editing: false, .. })
    });
    update(&mut cx, &book, |book, cx| {
        let Some(Dialog::Pivot {
            source,
            fields,
            layout,
            ..
        }) = &mut book.dialog
        else {
            unreachable!("a pivot dialog")
        };
        assert!(source.ends_with("$A$1:$C$5"), "the data area: {source}");
        assert_eq!(fields, &["Name", "Qty", "City"], "the header row");
        layout.rows.push("City".into());
        layout.data.push(("Qty".into(), "sum".into()));
        book.pivot_asked(cx)
    });
    settle(&cx, |app| sheet_names(app, &book).len() == 2);
    let made = read(&mut cx, &book, sheet::PIVOT, |json| {
        sheet::pivot(json).expect("parses")
    })
    .expect("the cursor is on the new table");
    assert_eq!(made.layout.rows, ["City"]);
    let shown = cells(&mut cx, &book, "A1:B4");
    assert!(
        shown.contains("x\t6") && shown.contains("y\t3"),
        "{shown:?}"
    );

    run(&mut cx, &book, "cell.goto", &["A2"]);
    ask(&mut cx, &book, Asked::Pivot, |dialog| {
        matches!(dialog, Dialog::Pivot { editing: true, .. })
    });
    let changed = Layout {
        rows: vec!["Name".into()],
        data: vec![("Qty".into(), "max".into())],
        ..Layout::default()
    };
    update(&mut cx, &book, |book, cx| {
        if let Some(Dialog::Pivot { layout, .. }) = &mut book.dialog {
            *layout = changed.clone();
        }
        book.pivot_asked(cx)
    });
    run(&mut cx, &book, "cell.goto", &["A2"]);
    let now = read(&mut cx, &book, sheet::PIVOT, |json| {
        sheet::pivot(json).expect("parses")
    });
    let placed = Layout {
        columns: vec![String::new()],
        ..changed
    };
    assert_eq!(now.expect("still there").layout, placed);
    let sheets = cx.update(|app| sheet_names(app, &book));
    assert_eq!(sheets.len(), 2, "the change made no sheet");
}

#[test]
fn a_chart_is_inserted_then_edited() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open(&mut cx, &book);
    run(&mut cx, &book, "cell.goto", &["A1:B5"]);
    ask(&mut cx, &book, Asked::Chart, |dialog| {
        matches!(dialog, Dialog::Chart { chart: None, .. })
    });
    let range = cx.update(|app| {
        let Some(Dialog::Chart { fields, .. }) = &book.read(app).dialog else {
            unreachable!("a chart dialog")
        };
        fields.range.read(app).text().to_string()
    });
    assert!(range.ends_with("$A$1:$B$5"), "the picked range: {range}");
    update(&mut cx, &book, |book, cx| {
        let Some(Dialog::Chart { look, fields, .. }) = &mut book.dialog else {
            unreachable!("a chart dialog")
        };
        look.kind = "line".into();
        fields
            .look
            .title
            .update(cx, |input, cx| input.set_text("Qty by name", cx));
        book.chart_asked(cx)
    });
    let chart = |cx: &mut TestAppContext| {
        read(cx, &book, sheet::CHART, |json| {
            sheet::chart(json).expect("parses")
        })
    };
    let made = chart(&mut cx).expect("the new chart is selected");
    assert_eq!(
        (made.look.kind.as_str(), made.look.title.as_str()),
        ("line", "Qty by name")
    );

    ask(&mut cx, &book, Asked::Chart, |dialog| {
        matches!(dialog, Dialog::Chart { chart: Some(_), .. })
    });
    update(&mut cx, &book, |book, cx| {
        if let Some(Dialog::Chart { look, .. }) = &mut book.dialog {
            look.kind = "pie".into();
            look.legend = false;
        }
        book.chart_asked(cx)
    });
    let edited = chart(&mut cx).expect("still selected");
    assert_eq!(
        (edited.look.kind.as_str(), edited.look.legend),
        ("pie", false)
    );
    assert_eq!(edited.look.title, "Qty by name", "the title stays");
}

#[test]
fn a_double_click_opens_the_selected_chart() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((book, mut shown)) = shown(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    run(&mut cx, &book, "cell.goto", &["A1:B5"]);
    ask(&mut cx, &book, Asked::Chart, |dialog| {
        matches!(dialog, Dialog::Chart { chart: None, .. })
    });
    update(&mut cx, &book, |book, cx| book.chart_asked(cx));
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).graphic().is_some())
    });
    update(&mut cx, &book, |book, _| book.dialog = None);
    frames(&mut shown);
    let press = |at, count| MouseDownEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: Modifiers::none(),
        click_count: count,
        first_mouse: false,
    };
    let release = |at, count| MouseUpEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: Modifiers::none(),
        click_count: count,
    };
    // Near two corners: a frame in other units misses one.
    for tenths in [1, 9] {
        let at = shown.update(|_, app| {
            let view = view_of(app, &book);
            let (x, y, w, h) = view.graphic().expect("the chart is selected");
            view.origin() + view.place((x + w * tenths / 10, y + h * tenths / 10))
        });
        shown.simulate_mouse_move(at, None, Modifiers::none());
        for count in [1, 2] {
            shown.simulate_event(press(at, count));
            shown.simulate_event(release(at, count));
        }
        settle(&cx, |app| {
            matches!(
                book.read(app).dialog,
                Some(Dialog::Chart { chart: Some(_), .. })
            )
        });
        update(&mut cx, &book, |book, _| book.dialog = None);
        frames(&mut shown);
    }
    // With the chart gone it is the shape's own.
    run(&mut cx, &book, "edit.undo", &[]);
    settle(&cx, |app| view_of(app, &book).graphic().is_none());
    run(&mut cx, &book, "draw.shape", &["rectangle", "true"]);
    settle(&cx, |app| view_of(app, &book).graphic().is_some());
    frames(&mut shown);
    let at = shown.update(|_, app| {
        let view = view_of(app, &book);
        let (x, y, w, h) = view.graphic().expect("the shape is selected");
        view.origin() + view.place((x + w / 2, y + h / 2))
    });
    let opened = std::rc::Rc::new(std::cell::Cell::new(false));
    let saw = opened.clone();
    let view = cx.update(|app| book.read(app).active_tab().expect("a tab").view.clone());
    cx.update(|app| app.subscribe(&view, move |_, _: &ely_lok::ChartOpened, _| saw.set(true)))
        .detach();
    for count in [1, 2] {
        shown.simulate_event(press(at, count));
        shown.simulate_event(release(at, count));
    }
    // Its text is edited: the frame goes.
    settle(&cx, |app| view_of(app, &book).graphic().is_none());
    assert!(!opened.get(), "a shape opens no chart dialog");
}

/// The active tab's view.
fn view_of<'a>(app: &'a gpui::App, book: &Entity<Book>) -> &'a ely_lok::LokView {
    book.read(app).active_tab().expect("a tab").view.read(app)
}

#[test]
fn a_sparkline_is_inserted_then_deleted() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = rooted(&mut cx, window, &book);
    open(&mut cx, &book);
    let mut shown = drawn(&mut cx, &book);
    frames(&mut shown);
    run(&mut cx, &book, "cell.goto", &["C2:C5"]);
    ask(&mut cx, &book, Asked::Spark, |dialog| {
        matches!(dialog, Dialog::Spark { editing: false, .. })
    });
    frames(&mut shown);
    update(&mut cx, &book, |book, cx| {
        let Some(Dialog::Spark { fields, kind, .. }) = &mut book.dialog else {
            unreachable!("a sparkline dialog")
        };
        fields
            .data
            .update(cx, |input, cx| input.set_text("C2:C5", cx));
        fields
            .place
            .update(cx, |input, cx| input.set_text("E2", cx));
        *kind = "line".into();
        book.spark_asked(cx)
    });
    run(&mut cx, &book, "cell.goto", &["E2"]);
    ask(&mut cx, &book, Asked::Spark, |dialog| {
        matches!(dialog, Dialog::Spark { editing: true, .. })
    });
    frames(&mut shown);
    update(&mut cx, &book, |book, cx| {
        let Some(Dialog::Spark { fields, .. }) = &mut book.dialog else {
            unreachable!("a sparkline dialog")
        };
        fields
            .data
            .update(cx, |input, cx| input.set_text("B2:C5", cx));
        book.spark_asked(cx)
    });
    settle(&cx, |app| warned(app, &root, "table.spark.refused") == 1);
    let spark = read(&mut cx, &book, sheet::SPARKLINE, |json| {
        sheet::sparkline(json).expect("parses")
    })
    .expect("the sparkline is there");
    assert_eq!(spark.kind, "line");
    update(&mut cx, &book, |book, cx| book.ask(Asked::DeleteSpark, cx));
    settle(&cx, |app| {
        let book = book.read(app);
        let tab = book.active_tab().expect("a tab");
        let mut worker = book.core.worker.lock().expect("the worker lock");
        let json = worker.values(&tab.doc, sheet::SPARKLINE).expect("the read");
        sheet::sparkline(&json).expect("parses").is_none()
    });
}

#[test]
fn a_pivot_chart_opens_from_the_insert_menu() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open(&mut cx, &book);
    let mut shown = drawn(&mut cx, &book);
    frames(&mut shown);
    run(&mut cx, &book, "cell.goto", &["B3"]);
    ask(&mut cx, &book, Asked::Pivot, |dialog| {
        matches!(dialog, Dialog::Pivot { editing: false, .. })
    });
    update(&mut cx, &book, |book, cx| {
        let Some(Dialog::Pivot { layout, .. }) = &mut book.dialog else {
            unreachable!("a pivot dialog")
        };
        layout.rows.push("City".into());
        layout.data.push(("Qty".into(), "sum".into()));
        book.pivot_asked(cx)
    });
    settle(&cx, |app| sheet_names(app, &book).len() == 2);
    run(&mut cx, &book, "cell.goto", &["A2"]);
    let pivot = read(&mut cx, &book, sheet::PIVOT, |json| {
        sheet::pivot(json).expect("parses")
    })
    .expect("the cursor is on the table");
    ask(&mut cx, &book, Asked::PivotChart, |dialog| {
        matches!(
            dialog,
            Dialog::Chart {
                chart: None,
                pivot: true,
                ..
            }
        )
    });
    frames(&mut shown);
    update(&mut cx, &book, |book, cx| book.chart_asked(cx));
    let chart = read(&mut cx, &book, sheet::CHART, |json| {
        sheet::chart(json).expect("parses")
    })
    .expect("the pivot chart is selected");
    assert_eq!((chart.pivot, chart.range), (true, pivot.name));
    ask(&mut cx, &book, Asked::OpenChart, |dialog| {
        matches!(
            dialog,
            Dialog::Chart {
                chart: Some(_),
                pivot: true,
                ..
            }
        )
    });
    frames(&mut shown);
}

#[test]
fn asking_on_an_empty_cell_leaves_enter_moving_down() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &book);
    update(&mut cx, &book, |book, cx| book.ask(Asked::Chart, cx));
    for _ in 0..200 {
        cx.executor().tick();
    }
    quiet(&cx, &book);
    let address = cx.update(|app| {
        let book = book.read(app);
        let tab = book.active_tab().expect("a tab");
        let mut worker = book.core.worker.lock().expect("the worker lock");
        worker.post_key(&tab.doc, '7' as u32, 0).expect("a key");
        worker.post_key(&tab.doc, 0, 1280).expect("Enter");
        let json = worker
            .values(&tab.doc, sheet::SELECTED)
            .expect("the selection");
        sheet::selected_range(&json)
            .expect("parses")
            .expect("one")
            .range
    });
    assert!(address.ends_with("$A$2"), "Enter moved down: {address}");
}
