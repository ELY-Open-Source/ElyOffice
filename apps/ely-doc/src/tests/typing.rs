//! Case rows, symbols, drawn objects and paragraph shading.

use ely_office::prelude::*;
use gpui::TestAppContext;

use crate::actions::Dialog;
use crate::docs::Docs;
use crate::objects::{InsertEllipse, InsertRectangle, InsertTextBox, InsertTriangle};
use crate::refs::{InsertWatermark, RemoveWatermark};
use crate::symbols::InsertSymbol;
use crate::tests::words::rooted;
use crate::tests::{blank, docs, settled, text_of, type_into, with_window, written};

#[test]
fn case_rows_and_a_symbol_change_the_saved_text() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "hello world");
    for (command, shown) in [
        ("format.case_upper", "HELLO WORLD"),
        ("format.case_title", "Hello World"),
        ("format.case_lower", "hello world"),
        ("format.case_sentence", "Hello world"),
    ] {
        cx.update(|app| {
            docs.update(app, |docs, cx| {
                docs.run_active("edit.select_all", &[], cx);
                docs.run_active(command, &[], cx);
            })
        });
        settled(&cx, &docs);
        let path = dir.path().join(format!("{command}.docx"));
        with_window(&mut cx, &docs, |docs, window, cx| {
            docs.write_as(id, path.clone(), None, window, cx)
        });
        written(&cx, &path, None);
        assert!(text_of(&mut cx, &docs, &path).contains(shown), "{command}");
    }
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_symbol(&InsertSymbol, window, cx);
        assert!(
            matches!(docs.dialog, Some(Dialog::Symbols { .. })),
            "the menu opens the grid"
        );
        let over = crate::status::asked::front_of(docs, cx);
        docs.type_symbol('€', &over, cx);
        assert!(docs.dialog.is_none(), "a pick closes the grid");
    });
    settled(&cx, &docs);
    let path = dir.path().join("symbol.docx");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    assert!(
        text_of(&mut cx, &docs, &path).contains('€'),
        "the symbol is in the file"
    );
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_rectangle(&InsertRectangle, window, cx);
        docs.on_ellipse(&InsertEllipse, window, cx);
        docs.on_triangle(&InsertTriangle, window, cx);
        docs.on_text_box(&InsertTextBox, window, cx);
    });
    settled(&cx, &docs);
    let path = dir.path().join("objects.odt");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    let flat = text_of(&mut cx, &docs, &path);
    for kind in ["rectangle", "ellipse", "isosceles-triangle"] {
        let drawn = flat.matches(&format!("draw:type=\"{kind}\"")).count();
        assert_eq!(drawn, 1, "one {kind} is drawn");
    }
    assert!(flat.contains("draw:text-box"), "the text box is drawn");
}

#[test]
fn a_symbol_without_a_document_says_so() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = rooted(&mut cx, &docs);
    let said = cx.update(|app| Docs::text(app, "command.blocked.no_document", &[]));
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_symbol(&InsertSymbol, window, cx)
    });
    assert!(
        cx.update(|app| docs.read(app).dialog.is_none()),
        "no grid opens"
    );
    let toasts = cx.update(|app| root.read(app).toasts(app));
    assert_eq!(
        toasts.iter().filter(|(text, _)| *text == said).count(),
        1,
        "{toasts:?}"
    );
}

#[test]
fn a_paragraph_takes_shading() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "shaded");
    let flat = |cx: &mut TestAppContext, name: &str, value: &str| {
        cx.update(|app| {
            docs.update(app, |docs, cx| {
                docs.run_active("edit.select_all", &[], cx);
                docs.run_active("paragraph.shading", &[value], cx);
            })
        });
        settled(cx, &docs);
        let path = dir.path().join(format!("{name}.odt"));
        with_window(cx, &docs, |docs, window, cx| {
            docs.write_as(id, path.clone(), None, window, cx)
        });
        written(cx, &path, None);
        text_of(cx, &docs, &path)
    };
    let red = flat(&mut cx, "red", "16711680");
    let carry = |xml: &str, tag: &str, mark: &str| {
        xml.split(tag).skip(1).any(|it| {
            it.split('>')
                .next()
                .is_some_and(|props| props.contains(mark))
        })
    };
    assert!(
        carry(&red, "<style:paragraph-properties", "#ff0000"),
        "the paragraph is shaded"
    );
    assert!(
        !carry(&red, "<style:text-properties", "background-color"),
        "no letters are highlighted"
    );
    assert!(
        !flat(&mut cx, "none", "-1").contains("#ff0000"),
        "the shading is gone"
    );
}

#[test]
fn a_watermark_goes_into_the_page_and_comes_out() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "body");
    let saved = |cx: &mut TestAppContext, name: &str| {
        settled(cx, &docs);
        let path = dir.path().join(format!("{name}.odt"));
        with_window(cx, &docs, |docs, window, cx| {
            docs.write_as(id, path.clone(), None, window, cx)
        });
        written(cx, &path, None);
        text_of(cx, &docs, &path)
    };
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_watermark(&InsertWatermark, window, cx);
        let opened = match &mut docs.dialog {
            Some(crate::actions::Dialog::Watermark {
                field,
                angle,
                transparency,
                color,
                over,
                ..
            }) => {
                field.update(cx, |input, cx| input.set_text("DRAFT", cx));
                *angle = 0;
                *transparency = 35;
                *color = 0xDC_2626;
                over.opened
            }
            _ => panic!("the watermark dialog is open"),
        };
        docs.send_watermark(opened, cx);
    });
    let marked = saved(&mut cx, "marked");
    assert!(
        marked.contains("PowerPlusWaterMarkObject") && marked.contains("DRAFT"),
        "the mark"
    );
    assert!(
        marked.contains("draw:fill-color=\"#dc2626\""),
        "the chosen color lands"
    );
    assert!(
        marked.contains("draw:opacity=\"65%\""),
        "35% transparency gives 65% opacity"
    );
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_remove_watermark(&RemoveWatermark, window, cx)
    });
    assert!(
        !saved(&mut cx, "clean").contains("PowerPlusWaterMarkObject"),
        "the mark is gone"
    );
}

#[test]
fn a_shape_reports_and_takes_any_fill_and_outline_color() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    let state = |app: &gpui::App, uno: &str| {
        let tab = docs.read(app).active_tab()?;
        let state = tab.view.read(app).state(uno)?;
        Some(state.to_string())
    };
    let color = |app: &gpui::App, uno: &str| state(app, uno).and_then(|s| s.parse::<u32>().ok());
    // Text reports no line color, so no shape rows.
    settled(&cx, &docs);
    assert_eq!(cx.update(|app| color(app, ".uno:XLineColor")), None);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_rectangle(&InsertRectangle, window, cx)
    });
    settled(&cx, &docs);
    crate::tests::settle(&cx, |app| color(app, ".uno:XLineColor").is_some());
    for (command, uno, value) in [
        ("object.fill", ".uno:FillColor", 0x12_3456),
        ("object.line_color", ".uno:XLineColor", 0xAB_CDEF),
    ] {
        update_docs(&mut cx, &docs, command, value);
        crate::tests::settle(&cx, |app| color(app, uno) == Some(value));
    }
    let path = dir.path().join("colors.odt");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    let flat = text_of(&mut cx, &docs, &path);
    assert!(
        flat.contains("#123456") && flat.contains("#abcdef"),
        "both colors saved"
    );
}

fn update_docs(cx: &mut TestAppContext, docs: &gpui::Entity<Docs>, command: &str, value: u32) {
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.run_active(command, &[&value.to_string()], cx)
        })
    });
}
