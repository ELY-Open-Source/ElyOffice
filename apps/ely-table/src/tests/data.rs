use ely_gpui_component::{
    forms::TextInput,
    tables::{FilterRule, SortKey, Test},
};
use ely_lok::{Request, sheet};

use super::*;

/// Name, Qty, City; one repeated row.
const DATA: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S">
 <table:table-row><table:table-cell><text:p>Name</text:p></table:table-cell><table:table-cell><text:p>Qty</text:p></table:table-cell><table:table-cell><text:p>City</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell><text:p>a</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="3"><text:p>3</text:p></table:table-cell><table:table-cell><text:p>x</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell><text:p>b</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="1"><text:p>1</text:p></table:table-cell><table:table-cell><text:p>y</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell><text:p>a</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="3"><text:p>3</text:p></table:table-cell><table:table-cell><text:p>x</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell><text:p>c</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="2"><text:p>2</text:p></table:table-cell><table:table-cell><text:p>y</text:p></table:table-cell></table:table-row>
 </table:table></office:spreadsheet></office:body>
</office:document>"#;

pub(super) fn open(cx: &mut TestAppContext, book: &Entity<Book>) {
    update(cx, book, |book, cx| {
        book.new_from_text("data.fods", DATA, cx)
    });
    settle(cx, |app| sheet_names(app, book) == ["S"]);
}

/// Waits for the active tab's queued input.
pub(super) fn quiet(cx: &TestAppContext, book: &Entity<Book>) {
    settle(cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).settled())
    });
}

/// The cells of `range`, read through the worker.
pub(super) fn cells(cx: &mut TestAppContext, book: &Entity<Book>, range: &str) -> String {
    quiet(cx, book);
    cx.update(|app| {
        let book = book.read(app);
        let tab = book.active_tab().expect("a tab");
        let mut worker = book.core.worker.lock().expect("the worker lock");
        worker
            .run(&tab.doc, "cell.goto", &[range])
            .expect("the range");
        let text = tab.doc.selection_text(&mut worker).expect("the text");
        // The Windows kernel ends rows with CRLF.
        text.trim().lines().collect::<Vec<_>>().join("\n")
    })
}

pub(super) fn run(cx: &mut TestAppContext, book: &Entity<Book>, id: &str, values: &[&str]) {
    update(cx, book, |book, cx| book.run_active(id, values, cx));
    quiet(cx, book);
}

/// Leaves only `text` ticked.
pub(super) fn keep(entries: &mut [sheet::Entry], text: &str) {
    for entry in entries {
        entry.selected = entry.text == text;
    }
}

/// The column's entries the filter drops.
pub(super) fn dropped(cx: &mut TestAppContext, book: &Entity<Book>, column: u32) -> Vec<String> {
    quiet(cx, book);
    cx.update(|app| {
        let book = book.read(app);
        let tab = book.active_tab().expect("a tab");
        let mut worker = book.core.worker.lock().expect("the worker lock");
        let json = worker
            .values(&tab.doc, &sheet::cell_query(sheet::FILTER, column, 0))
            .expect("the entries");
        sheet::filter_values(&json)
            .expect("parses")
            .entries
            .into_iter()
            .filter(|entry| !entry.selected)
            .map(|entry| entry.text)
            .collect()
    })
}

pub(super) fn asked(cx: &TestAppContext, book: &Entity<Book>, is: fn(&Dialog) -> bool) {
    settle(cx, |app| book.read(app).dialog.as_ref().is_some_and(is));
}

#[test]
fn sort_filter_duplicates_and_columns_run_from_their_dialogs() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open(&mut cx, &book);
    run(&mut cx, &book, "cell.goto", &["B3"]);
    update(&mut cx, &book, |book, cx| {
        book.ask_data(crate::data::Asked::Sort, cx)
    });
    asked(&cx, &book, |dialog| matches!(dialog, Dialog::Sort { .. }));
    update(&mut cx, &book, |book, cx| {
        let Some(Dialog::Sort {
            picked,
            keys,
            header,
            ..
        }) = &mut book.dialog
        else {
            unreachable!("checked above");
        };
        assert_eq!(picked.top, ["Name", "Qty", "City"]);
        assert!(*header, "the kernel sees headers");
        assert_eq!(crate::data::title(picked, 1, *header), "Qty");
        *keys = vec![SortKey {
            column: "1".into(),
            rising: true,
        }];
        book.data_asked(cx);
    });
    assert_eq!(cells(&mut cx, &book, "A2:A5"), "b\nc\na\na");

    run(&mut cx, &book, "cell.goto", &["A1"]);
    update(&mut cx, &book, |book, cx| {
        book.ask_data(crate::data::Asked::Filter, cx)
    });
    asked(&cx, &book, |dialog| matches!(dialog, Dialog::Filter { .. }));
    update(&mut cx, &book, |book, cx| {
        if let Some(Dialog::Filter { rules, .. }) = &mut book.dialog {
            *rules = vec![FilterRule {
                column: "2".into(),
                test: Test::Equals,
                value: "x".into(),
            }];
        }
        book.data_asked(cx);
    });
    assert_eq!(dropped(&mut cx, &book, 2), ["y"]);
    run(&mut cx, &book, "data.unfilter", &[]);

    run(&mut cx, &book, "cell.goto", &["A2"]);
    update(&mut cx, &book, |book, cx| {
        book.ask_data(crate::data::Asked::Dedupe, cx)
    });
    asked(&cx, &book, |dialog| matches!(dialog, Dialog::Dedupe { .. }));
    update(&mut cx, &book, |book, cx| book.data_asked(cx));
    assert_eq!(cells(&mut cx, &book, "A1:A5"), "Name\nb\nc\na");

    run(&mut cx, &book, "cell.goto", &["A7"]);
    run(&mut cx, &book, "cell.enter", &["p;q;r"]);
    run(&mut cx, &book, "cell.goto", &["A7"]);
    update(&mut cx, &book, |book, cx| book.ask_columns(cx));
    asked(&cx, &book, |dialog| {
        matches!(dialog, Dialog::Columns { .. })
    });
    update(&mut cx, &book, |book, cx| {
        if let Some(Dialog::Columns { separators, .. }) = &mut book.dialog {
            *separators = vec!["59".into()];
        }
        book.columns_asked(cx);
    });
    assert_eq!(cells(&mut cx, &book, "A7:C7"), "p\tq\tr");
}

#[test]
fn a_column_button_lists_validation_offers_and_formats_list() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open(&mut cx, &book);
    run(&mut cx, &book, "cell.goto", &["A1"]);
    run(&mut cx, &book, "data.autofilter", &[]);
    let id = cx.update(|app| book.read(app).core.active().expect("a tab"));
    update(&mut cx, &book, |book, cx| {
        book.ask_column(
            id,
            &Request::Filter {
                column: 0,
                row: 0,
                tab: 0,
            },
            cx,
        )
    });
    asked(&cx, &book, |dialog| matches!(dialog, Dialog::Column { .. }));
    update(&mut cx, &book, |book, cx| {
        let Some(Dialog::Column { entries, .. }) = &mut book.dialog else {
            unreachable!("checked above");
        };
        assert!(entries.iter().all(|e| e.selected), "nothing filtered yet");
        keep(entries, "c");
        book.column_asked(None, cx);
    });
    assert_eq!(dropped(&mut cx, &book, 0), ["a", "b"]);
    run(&mut cx, &book, "data.unfilter", &[]);

    run(&mut cx, &book, "cell.goto", &["E2"]);
    update(&mut cx, &book, |book, cx| book.ask_rule(cx));
    asked(&cx, &book, |dialog| {
        matches!(dialog, Dialog::Validation { .. })
    });
    update(&mut cx, &book, |book, cx| {
        let Some(Dialog::Validation { rule, fields, .. }) = &mut book.dialog else {
            unreachable!("checked above");
        };
        rule.kind = "list".into();
        rule.show_input = true;
        fields
            .list
            .update(cx, |list, cx| list.set_text("Red\nGreen", cx));
        fields
            .input_message
            .update(cx, |note, cx| note.set_text("Pick a color", cx));
        book.rule_asked(cx);
    });
    run(&mut cx, &book, "cell.goto", &["E3"]);
    run(&mut cx, &book, "cell.goto", &["E2"]);
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .and_then(|tab| tab.extra.rule.as_ref())
            .is_some_and(|(at, rule)| at.1 == "E2" && rule.input_message == "Pick a color")
    });
    update(&mut cx, &book, |book, cx| {
        book.offer_choices(id, None, (4, 1), cx)
    });
    settle(&cx, |app| book.read(app).choices.is_some());
    let values = cx.update(|app| {
        let choices = book.read(app).choices.as_ref().expect("the menu");
        choices.values.clone()
    });
    assert_eq!(values, ["Red", "Green"]);

    run(&mut cx, &book, "cell.goto", &["B2:B5"]);
    update(&mut cx, &book, |book, cx| book.ask_conditional(cx));
    asked(&cx, &book, |dialog| {
        matches!(dialog, Dialog::Conditional { .. })
    });
    update(&mut cx, &book, |book, cx| {
        if let Some(Dialog::Conditional { value1, .. }) = &book.dialog {
            value1.update(cx, |value, cx| value.set_text("2", cx));
        }
        book.conditional_asked(cx);
    });
    quiet(&cx, &book);
    update(&mut cx, &book, |book, cx| book.ask_formats(cx));
    asked(&cx, &book, |dialog| {
        matches!(dialog, Dialog::Formats { .. })
    });
    let style = cx.update(|app| match &book.read(app).dialog {
        Some(Dialog::Formats { formats, .. }) => formats[0].style.clone(),
        _ => unreachable!("checked above"),
    });
    assert_eq!(style, "Good");
    update(&mut cx, &book, |book, cx| book.format_removed(cx));
    quiet(&cx, &book);
    update(&mut cx, &book, |book, cx| book.ask_formats(cx));
    assert!(
        cx.update(|app| book.read(app).dialog.is_none()),
        "none left"
    );
}

#[test]
fn the_panel_reads_number_formats_and_find_counts_cells() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    let Some((window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    // The window's toasts live on its root.
    let root = window
        .update(&mut cx, |_, window, cx| {
            let root = ely_ui::document_root(
                ely_platform::AppId::Table,
                book.clone().into(),
                &ely_ui::commands::FILE,
                Vec::new(),
                window,
                cx,
            );
            book.update(cx, |book, _| book.core.root = root.downgrade());
            root
        })
        .expect("the window");
    open(&mut cx, &book);
    run(&mut cx, &book, "cell.goto", &["B2"]);
    run(&mut cx, &book, "number.percent", &[]);
    update(&mut cx, &book, |book, cx| {
        let tab = book.active_tab().expect("a tab");
        let shown = (tab.view.clone(), tab.doc.clone());
        book.panel
            .update(cx, |panel, cx| panel.show(Some((&shown.0, &shown.1)), cx));
    });
    let kind = |app: &gpui::App| book.read(app).panel.read(app).number.clone();
    settle(&cx, |app| {
        kind(app).is_some_and(|(_, kind)| kind == "percent")
    });
    let panel = cx.update(|app| book.read(app).panel.clone());
    cx.update(|app| panel.update(app, |panel, cx| panel.apply_code("[ZZZ]0", cx)));
    quiet(&cx, &book);
    cx.update(|app| panel.update(app, |panel, cx| panel.apply_code("0.0", cx)));
    settle(&cx, |app| kind(app).is_some_and(|(code, _)| code == "0.0"));

    cx.update_window(window.into(), |_, window, app| {
        book.update(app, |book, cx| {
            book.on_find(&ely_office::FindReplace, window, cx)
        })
    })
    .expect("the window lives");
    let query = cx.update(|app| {
        let finder = book.read(app).core.finder.as_ref().expect("the finder");
        finder.query.clone()
    });
    cx.update(|app| query.update(app, |query, cx| query.set_text("a", cx)));
    settle(&cx, |app| {
        book.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.all.len() == 3)
    });
    cx.update(|app| book.update(app, |book, cx| book.step(true, cx)));
    settle(&cx, |app| {
        (book.read(app).core.finder.as_ref()).is_some_and(|finder| finder.current.is_some())
    });
    cx.update_window(window.into(), |_, window, app| {
        book.update(app, |book, cx| {
            let finder = book.core.finder.as_mut().expect("the finder");
            finder.replace = Some(cx.new(|cx| TextInput::new(window, cx)));
        })
    })
    .expect("the window lives");
    let with = cx.update(|app| {
        book.read(app)
            .core
            .finder
            .as_ref()
            .and_then(|finder| finder.replace.clone())
            .expect("a field")
    });
    cx.update(|app| with.update(app, |with, cx| with.set_text("z", cx)));
    // Calc counts the cells it changed.
    cx.update(|app| book.update(app, |book, cx| book.replace(true, cx)));
    let three = cx.update(|app| {
        ely_ui::i18n::counted(app, "office.find.replaced", 3, &[("n", "3")]).to_string()
    });
    settle(&cx, |app| {
        root.read(app)
            .toasts(app)
            .iter()
            .any(|(text, _)| *text == three)
    });
    settle(&cx, |app| {
        book.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.all.is_empty() && !finder.stale)
    });
    cx.update(|app| book.update(app, |book, cx| book.replace(true, cx)));
    let none =
        cx.update(|app| ely_ui::i18n::text(app, "office.find.replaced_none", &[]).to_string());
    settle(&cx, |app| {
        root.read(app)
            .toasts(app)
            .iter()
            .any(|(text, _)| *text == none)
    });
}

/// Two blocks: keys in A, other numbers in C.
const BLOCKS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S">
 <table:table-row><table:table-cell><text:p>K</text:p></table:table-cell><table:table-cell/><table:table-cell><text:p>L</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell office:value-type="float" office:value="3"><text:p>3</text:p></table:table-cell><table:table-cell/><table:table-cell office:value-type="float" office:value="9"><text:p>9</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell office:value-type="float" office:value="1"><text:p>1</text:p></table:table-cell><table:table-cell/><table:table-cell office:value-type="float" office:value="7"><text:p>7</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell office:value-type="float" office:value="2"><text:p>2</text:p></table:table-cell><table:table-cell/><table:table-cell office:value-type="float" office:value="8"><text:p>8</text:p></table:table-cell></table:table-row>
 </table:table></office:spreadsheet></office:body>
</office:document>"#;

#[test]
fn a_column_button_sorts_its_own_block_not_the_cursors() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &book, |book, cx| {
        book.new_from_text("blocks.fods", BLOCKS, cx)
    });
    settle(&cx, |app| sheet_names(app, &book) == ["S"]);
    run(&mut cx, &book, "cell.goto", &["A1"]);
    run(&mut cx, &book, "data.autofilter", &[]);
    run(&mut cx, &book, "cell.goto", &["C3"]);
    let id = cx.update(|app| book.read(app).core.active().expect("a tab"));
    update(&mut cx, &book, |book, cx| {
        book.ask_column(
            id,
            &Request::Filter {
                column: 0,
                row: 0,
                tab: 0,
            },
            cx,
        )
    });
    asked(&cx, &book, |dialog| matches!(dialog, Dialog::Column { .. }));
    update(&mut cx, &book, |book, cx| book.column_asked(Some(true), cx));
    assert_eq!(cells(&mut cx, &book, "A2:A4"), "1\n2\n3");
    assert_eq!(cells(&mut cx, &book, "C2:C4"), "9\n7\n8");
}

/// Draws ElyTable's open dialog.
struct Shown(Entity<Book>);

impl gpui::Render for Shown {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement as _, Styled as _};
        let dialog = self.0.update(cx, |book, cx| book.dialog_element(cx));
        gpui::div().size_full().children(dialog)
    }
}

/// The column dialog's ticked values and search field.
fn column_state(
    cx: &mut gpui::VisualTestContext,
    book: &Entity<Book>,
) -> (Vec<String>, Entity<TextInput>) {
    cx.update(|_, app| match &book.read(app).dialog {
        Some(Dialog::Column {
            entries, search, ..
        }) => (
            (entries.iter().filter(|entry| entry.selected))
                .map(|entry| entry.text.clone())
                .collect(),
            search.clone(),
        ),
        _ => unreachable!("the column dialog is open"),
    })
}

#[test]
fn the_column_search_narrows_the_list_and_keeps_hidden_ticks() {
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
    let id = cx.update(|app| book.read(app).core.active().expect("a tab"));
    update(&mut cx, &book, |book, cx| {
        book.ask_column(
            id,
            &Request::Filter {
                column: 0,
                row: 0,
                tab: 0,
            },
            cx,
        )
    });
    asked(&cx, &book, |dialog| matches!(dialog, Dialog::Column { .. }));
    let window = cx.add_window(|_, cx| {
        cx.observe(&book, |_, _, cx| cx.notify()).detach();
        Shown(book.clone())
    });
    let shown = gpui::VisualTestContext::from_window(window.into(), &cx).into_mut();
    shown.run_until_parked();
    let rows = |shown: &mut gpui::VisualTestContext| -> Vec<&str> {
        [("a", "check a"), ("b", "check b"), ("c", "check c")]
            .into_iter()
            .filter(|(_, selector)| shown.debug_bounds(selector).is_some())
            .map(|(value, _)| value)
            .collect()
    };
    let press = |shown: &mut gpui::VisualTestContext, selector: &'static str| {
        let at = shown
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} draws"));
        shown.simulate_click(at.center(), gpui::Modifiers::none());
        shown.run_until_parked();
    };
    let type_in = |shown: &mut gpui::VisualTestContext, text: &str| {
        let (_, search) = column_state(shown, &book);
        shown.update(|_, app| search.update(app, |field, cx| field.set_text(text, cx)));
        shown.run_until_parked();
    };
    assert_eq!(rows(shown), ["a", "b", "c"]);
    let (picked, search) = column_state(shown, &book);
    assert_eq!(picked, ["a", "b", "c"]);
    // Screen readers name the field.
    shown.update(|_, app| {
        let field = search.read(app);
        assert!(!field.label_text().is_empty() && !field.placeholder_text().is_empty());
    });
    type_in(shown, "C");
    assert_eq!(rows(shown), ["c"], "the search narrows the list");
    press(shown, "check c");
    assert_eq!(
        column_state(shown, &book).0,
        ["a", "b"],
        "hidden ticks stay"
    );
    type_in(shown, "zzz");
    assert!(rows(shown).is_empty(), "nothing matches");
    type_in(shown, "b");
    press(shown, "table-column-all");
    assert_eq!(
        column_state(shown, &book).0,
        ["a"],
        "All clears the shown only"
    );
    type_in(shown, "");
    press(shown, "table-column-all");
    assert_eq!(
        column_state(shown, &book).0,
        ["a", "b", "c"],
        "All ticks every value"
    );
    type_in(shown, "c");
    press(shown, "check c");
    // Only hidden ticks: Filter is off, the dialog stays.
    press(shown, "table-column-go");
    assert_eq!(
        column_state(shown, &book).0,
        ["a", "b"],
        "a dimmed Filter keeps the dialog"
    );
    press(shown, "check c");
    press(shown, "table-column-go");
    assert_eq!(
        dropped(&mut cx, &book, 0),
        ["a", "b"],
        "filtering while searched keeps only the shown ticked values"
    );
}

/// Opens column A's filter in a separate window.
fn column_dialog<'a>(
    cx: &'a mut TestAppContext,
    book: &Entity<Book>,
) -> &'a mut gpui::VisualTestContext {
    let id = cx.update(|app| book.read(app).core.active().expect("a tab"));
    update(cx, book, |book, cx| {
        book.ask_column(
            id,
            &Request::Filter {
                column: 0,
                row: 0,
                tab: 0,
            },
            cx,
        )
    });
    asked(cx, book, |dialog| matches!(dialog, Dialog::Column { .. }));
    let watched = book.clone();
    let window = cx.add_window(move |_, cx| {
        cx.observe(&watched, |_, _, cx| cx.notify()).detach();
        Shown(watched.clone())
    });
    let shown = gpui::VisualTestContext::from_window(window.into(), cx).into_mut();
    shown.run_until_parked();
    shown
}

/// The ticked entries of the open column dialog, by index.
fn ticks(shown: &mut gpui::VisualTestContext, book: &Entity<Book>) -> Vec<bool> {
    shown.update(|_, app| match &book.read(app).dialog {
        Some(Dialog::Column { entries, .. }) => entries.iter().map(|e| e.selected).collect(),
        _ => unreachable!("the column dialog is open"),
    })
}

/// Column A's filter over `count` values of its own.
fn many_values<'a>(
    cx: &'a mut TestAppContext,
    book: &Entity<Book>,
    count: usize,
) -> &'a mut gpui::VisualTestContext {
    cx.update(ely_gpui_component::init_for_tests);
    open(cx, book);
    run(cx, book, "cell.goto", &["A1"]);
    run(cx, book, "data.autofilter", &[]);
    let shown = column_dialog(cx, book);
    shown.update(|_, app| {
        book.update(app, |book, cx| {
            if let Some(Dialog::Column { entries, .. }) = &mut book.dialog {
                *entries = (0..count)
                    .map(|n| sheet::Entry {
                        text: format!("v{n:05}"),
                        hidden: false,
                        selected: true,
                        count: 1,
                    })
                    .collect();
            }
            book.list_entries(cx);
        })
    });
    shown.run_until_parked();
    shown
}

fn press(shown: &mut gpui::VisualTestContext, selector: &'static str) {
    let at = (shown.debug_bounds(selector)).unwrap_or_else(|| panic!("{selector} draws"));
    shown.simulate_click(at.center(), gpui::Modifiers::none());
    shown.run_until_parked();
}

#[test]
fn a_column_of_many_values_builds_only_the_rows_in_view() {
    const MANY: usize = 20_000;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let shown = many_values(&mut cx, &book, MANY);
    assert!(shown.debug_bounds("check v00000").is_some());
    assert!(shown.debug_bounds("check v00200").is_none(), "out of view");
    let cleared = |shown: &mut gpui::VisualTestContext| -> Vec<usize> {
        let ticks = ticks(shown, &book);
        assert_eq!(ticks.len(), MANY);
        (0..MANY).filter(|ix| !ticks[*ix]).collect()
    };
    press(shown, "check v00001");
    assert_eq!(cleared(shown), [1]);
    // The arrows reach every row, drawn or not.
    shown.simulate_keystrokes("down space end space up up space");
    shown.run_until_parked();
    let last = [MANY - 3, MANY - 2, MANY - 1].map(|n| format!("check v{n:05}"));
    assert!(
        last.iter()
            .all(|row| shown.debug_bounds(row.clone().leak()).is_some())
    );
    shown.simulate_keystrokes("home space up space space");
    shown.run_until_parked();
    assert_eq!(cleared(shown), [0, 1, 2, MANY - 3, MANY - 1]);
    assert!(shown.debug_bounds("check v00000").is_some(), "back in view");
    for _ in 0..200 {
        shown.simulate_keystrokes("down");
    }
    shown.run_until_parked();
    assert!(shown.debug_bounds("check v00200").is_some(), "came along");
    press(shown, "table-column-all");
    assert!(cleared(shown).is_empty(), "All ticks each");
    // Scrolled away, the row Space ticks comes back.
    press(shown, "check v00200");
    let over = shown.debug_bounds("check v00200").expect("draws").center();
    shown.simulate_keystrokes("end");
    shown.run_until_parked();
    shown.simulate_event(gpui::ScrollEvent {
        position: over,
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(9e6))),
        ..Default::default()
    });
    shown.run_until_parked();
    assert!(
        shown.debug_bounds("check v19999").is_none(),
        "scrolled away"
    );
    shown.simulate_keystrokes("space");
    shown.run_until_parked();
    assert!(shown.debug_bounds("check v19999").is_some(), "back in view");
    assert_eq!(cleared(shown), [200, MANY - 1]);
}

/// Presses `at` on the frame now drawn, before any other.
fn press_drawn(window: &mut gpui::Window, app: &mut gpui::App, at: gpui::Point<gpui::Pixels>) {
    let down = gpui::MouseDownEvent {
        button: gpui::MouseButton::Left,
        position: at,
        click_count: 1,
        ..Default::default()
    };
    let up = gpui::MouseUpEvent {
        button: gpui::MouseButton::Left,
        position: at,
        click_count: 1,
        ..Default::default()
    };
    window.dispatch_event(gpui::PlatformInput::MouseDown(down), app);
    window.dispatch_event(gpui::PlatformInput::MouseUp(up), app);
}

#[test]
fn a_press_on_a_listing_gone_by_leaves_the_new_one_alone() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let shown = many_values(&mut cx, &book, 5);
    // One value repeats, then none: the list shortens, then empties.
    for (first, left) in [(2, 1), (1, 0)] {
        press(shown, "segment all");
        // Twice on one frame: the last row is ticked again.
        let last = shown.debug_bounds("check v00004").expect("draws").center();
        shown.update(|window, app| {
            press_drawn(window, app, last);
            press_drawn(window, app, last);
        });
        shown.run_until_parked();
        let old = [
            "check v00000",
            "check v00004",
            "table-column-all",
            "table-column-go",
        ]
        .map(|selector| shown.debug_bounds(selector).expect("draws").center());
        shown.update(|window, app| {
            book.update(app, |book, cx| {
                if let Some(Dialog::Column { entries, show, .. }) = &mut book.dialog {
                    (entries[0].count, *show) = (first, "repeated");
                }
                book.list_entries(cx);
            });
            for at in old {
                press_drawn(window, app, at);
            }
            // A key draws first: these two undo each other.
            for key in ["space", "up", "space"] {
                let key = gpui::Keystroke::parse(key).expect("a key");
                window.dispatch_keystroke(key, app);
            }
        });
        assert_eq!(ticks(shown, &book), [true; 5], "{left} left");
        shown.run_until_parked();
        assert!(shown.debug_bounds("check v00004").is_none());
        // The keyboard is on a row still there, if any.
        shown.simulate_keystrokes("space down space");
        shown.run_until_parked();
        assert_eq!(ticks(shown, &book), [true; 5], "{left} left");
    }
}

#[test]
fn a_press_meant_for_one_column_menu_leaves_the_next_alone() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let shown = many_values(&mut cx, &book, 5);
    let presses = ["check v00004", "table-column-all", "table-column-go"]
        .map(|selector| shown.debug_bounds(selector).expect("draws").center());
    shown.update(|window, app| {
        // Another menu takes its place, not drawn yet.
        let search = app.new(|cx| TextInput::new(window, cx));
        book.update(app, |book, cx| {
            let Some(Dialog::Column {
                entries,
                rows,
                search: old,
                ..
            }) = &mut book.dialog
            else {
                unreachable!("the column dialog is open");
            };
            entries.truncate(2);
            (*rows, *old) = (crate::data::Rows::new(cx), search);
            book.list_entries(cx);
        });
        for at in presses {
            press_drawn(window, app, at);
        }
    });
    assert_eq!(ticks(shown, &book), [true, true]);
}

#[test]
fn repeated_and_unique_filter_what_they_show() {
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
    // a twice, b and c once; every value ticked.
    let shown = column_dialog(&mut cx, &book);
    assert_eq!(column_state(shown, &book).0, ["a", "b", "c"]);
    press(shown, "segment unique");
    press(shown, "table-column-go");
    assert_eq!(dropped(&mut cx, &book, 0), ["a"], "Unique keeps b and c");
    let shown = column_dialog(&mut cx, &book);
    press(shown, "table-column-all");
    assert_eq!(column_state(shown, &book).0, ["a", "b", "c"]);
    press(shown, "segment repeated");
    press(shown, "table-column-go");
    assert_eq!(dropped(&mut cx, &book, 0), ["b", "c"], "Repeated keeps a");
}

#[test]
fn f3_and_replace_open_the_find_box_from_the_sheet() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open(&mut cx, &book);
    cx.update(crate::keys::bind);
    let mut shown = super::drawn(&mut cx, &book);
    shown.update(|window, app| {
        let focus = book.read(app).core.focus.clone();
        window.focus(&focus, app);
    });
    shown.run_until_parked();
    let fields = |app: &gpui::App| {
        let finder = book.read(app).core.finder.as_ref();
        finder.map(|finder| finder.replace.is_some())
    };
    shown.simulate_keystrokes("f3");
    shown.run_until_parked();
    assert_eq!(cx.update(|app| fields(app)), Some(false));
    shown.simulate_keystrokes(ely_office::REPLACE_KEYS);
    shown.run_until_parked();
    assert_eq!(cx.update(|app| fields(app)), Some(true));
}
