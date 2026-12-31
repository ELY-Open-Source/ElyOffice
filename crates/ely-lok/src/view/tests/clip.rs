use super::*;
use ely_platform::clipboard::{self, Clip};
use gpui::TestAppContext;

/// Both tests own the system clipboard.
pub(super) static CLIPBOARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

const BOOK: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
 xmlns:of="urn:oasis:names:tc:opendocument:xmlns:of:1.2" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S"><table:table-row>
 <table:table-cell office:value-type="float" office:value="2"><text:p>2</text:p></table:table-cell>
 <table:table-cell table:formula="of:=[.A1]*3" office:value-type="float" office:value="6"><text:p>6</text:p></table:table-cell>
 </table:table-row></table:table></office:spreadsheet></office:body>
</office:document>"#;

fn flush(cx: &TestAppContext) {
    for _ in 0..80 {
        cx.executor().tick();
    }
}

fn goto(view: &Entity<LokView>, cx: &mut TestAppContext, cell: &str) {
    cx.update(|app| {
        let view = view.read(app);
        let mut worker = view.worker.lock().expect("the worker lock");
        worker
            .run(&view.doc, "cell.goto", &[cell])
            .expect("the cell");
    });
}

/// The workbook as flat XML.
fn saved(view: &Entity<LokView>, cx: &mut TestAppContext) -> String {
    let dir = tempfile::tempdir().expect("a temp dir");
    let out = dir.path().join("out.fods");
    cx.update(|app| {
        let view = view.read(app);
        let mut worker = view.worker.lock().expect("the worker lock");
        view.doc
            .save_as(&mut worker, &crate::file_url(&out), "fods")
            .expect("the save works");
    });
    std::fs::read_to_string(&out).expect("the save reads")
}

#[test]
fn values_and_formulas_paste_alone_from_the_views_copy() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    if std::env::var_os("ELY_CLIPBOARD_TEST").is_none() {
        eprintln!("SKIP: set ELY_CLIPBOARD_TEST=1; this replaces the clipboard");
        return;
    }
    let _clipboard = CLIPBOARD.lock().expect("the clipboard lock");
    let mut cx = TestAppContext::single();
    let (view, _) = cx.update(|app| live_view_of(app, &install, "book.fods", BOOK));
    goto(&view, &mut cx, "B1");
    cx.update(|app| {
        view.update(app, |view, _| {
            view.send(crate::view::input::Input::Copy { cut: false })
        })
    });
    flush(&cx);
    for (cell, id) in [("C1", "paste.values"), ("D1", "paste.formulas")] {
        goto(&view, &mut cx, cell);
        cx.update(|app| view.update(app, |view, _| view.paste_only(id)));
        flush(&cx);
    }
    let xml = saved(&view, &mut cx);
    assert_eq!(xml.matches("table:formula=").count(), 2, "C1 holds 6 alone");
    assert!(xml.contains("of:=[.C1]*3"), "D1 keeps the formula");
    let held = |cx: &mut TestAppContext| {
        cx.update(|app| {
            let view = view.read(app);
            let mut worker = view.worker.lock().expect("the worker lock");
            super::super::clip::paste_copied(&mut worker, &view.doc, "paste.values")
        })
    };
    held(&mut cx).expect("the kernel holds this view's copy");
    // A copy made elsewhere is not the kernel's.
    clipboard::write(&Clip::Html {
        html: "<td>6</td><!--ely-copy:1-999-->".into(),
        text: "6".into(),
    })
    .expect("the clipboard writes");
    let foreign = held(&mut cx).expect_err("another copy's mark");
    assert!(
        foreign.to_string().starts_with(crate::NOT_COPIED),
        "{foreign}"
    );
    cx.update(|app| {
        view.update(app, |view, _| {
            view.send(crate::view::input::Input::Copy { cut: false })
        })
    });
    flush(&cx);
    held(&mut cx).expect("a fresh copy is held");
    // A copy outside the view leaves the kernel's copy unmarked.
    cx.update(|app| {
        let view = view.read(app);
        view.worker
            .lock()
            .expect("the worker lock")
            .copy(&view.doc)
            .expect("the kernel copies");
    });
    let unmarked = held(&mut cx).expect_err("the old mark is stale");
    assert!(
        unmarked.to_string().starts_with(crate::NOT_COPIED),
        "{unmarked}"
    );
    // A plain paste replaces the copy in the kernel.
    cx.update(|app| {
        view.update(app, |view, _| {
            view.send(crate::view::input::Input::Copy { cut: false })
        })
    });
    flush(&cx);
    held(&mut cx).expect("a fresh copy is held");
    cx.update(|app| view.update(app, |view, _| view.paste()));
    flush(&cx);
    let pasted = held(&mut cx).expect_err("the paste replaced it");
    assert!(
        pasted.to_string().starts_with(crate::NOT_COPIED),
        "{pasted}"
    );
}

#[test]
fn copied_cells_keep_a_still_outline_until_an_edit_or_escape() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    if std::env::var_os("ELY_CLIPBOARD_TEST").is_none() {
        eprintln!("SKIP: set ELY_CLIPBOARD_TEST=1; this replaces the clipboard");
        return;
    }
    let _clipboard = CLIPBOARD.lock().expect("the clipboard lock");
    let mut cx = TestAppContext::single();
    let (view, _) = cx.update(|app| live_view_of(app, &install, "book.fods", BOOK));
    let lit = |cx: &mut TestAppContext| cx.update(|app| view.read(app).ants.is_some());
    let copy = |cx: &mut TestAppContext, cut: bool| {
        goto(&view, cx, "A1");
        goto(&view, cx, "B1");
        // The view hears of B1 before the copy.
        for _ in 0..50 {
            if cx.update(|app| view.read(app).cell.cursor.is_some_and(|(x, ..)| x > 0)) {
                break;
            }
            flush(cx);
        }
        cx.update(|app| view.update(app, |view, _| view.copy(cut)));
        flush(cx);
    };
    copy(&mut cx, false);
    assert!(lit(&mut cx), "a copy outlines its cells");
    goto(&view, &mut cx, "C1");
    cx.update(|app| view.update(app, |view, _| view.paste_only("paste.values")));
    flush(&cx);
    assert!(lit(&mut cx), "a copy's outline outlives its paste");
    let escape = gpui::Keystroke::parse("escape").expect("a keystroke");
    cx.update(|app| view.update(app, |view, _| view.key_down(&escape)));
    assert!(!lit(&mut cx), "Escape puts it out");
    copy(&mut cx, false);
    goto(&view, &mut cx, "E1");
    let typed = crate::view::input::Input::Text {
        text: "7".into(),
        ends: true,
    };
    cx.update(|app| view.update(app, |view, _| view.send(typed)));
    flush(&cx);
    let painted = cx.update(|app| view.update(app, |view, _| view.ants()));
    assert!(painted.is_none(), "an edit puts it out");
    copy(&mut cx, true);
    assert!(lit(&mut cx), "a cut outlines its cells");
    goto(&view, &mut cx, "F1");
    cx.update(|app| view.update(app, |view, _| view.paste()));
    assert!(!lit(&mut cx), "a cut's paste puts it out");
}

pub(super) struct Host(pub(super) Entity<LokView>);

impl gpui::Render for Host {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        self.0.clone()
    }
}

/// Ticks until `done` holds, at most a minute.
fn until(
    cx: &mut gpui::VisualTestContext,
    mut done: impl FnMut(&mut gpui::VisualTestContext) -> bool,
) -> bool {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while std::time::Instant::now() < deadline {
        if !cx.executor().tick() {
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(20));
        }
        if done(cx) {
            return true;
        }
    }
    false
}

/// The clipboard's plain text, if it holds a copy.
fn copied_text() -> Option<String> {
    match clipboard::read().expect("the clipboard reads") {
        Some(Clip::Html { text, .. } | Clip::Text(text)) => Some(text),
        _ => None,
    }
}

/// The text document's paragraphs, saved flat.
fn paragraphs(view: &Entity<LokView>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    let dir = tempfile::tempdir().expect("a temp dir");
    let out = dir.path().join("out.fodt");
    cx.update(|_, app| {
        let view = view.read(app);
        let mut worker = view.worker.lock().expect("the worker lock");
        view.doc
            .save_as(&mut worker, &crate::file_url(&out), "fodt")
            .expect("the save works");
    });
    crate::client::tests::input::paragraphs(&std::fs::read_to_string(&out).expect("the save reads"))
}

#[test]
fn insert_and_delete_chords_use_the_system_clipboard() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    if std::env::var_os("ELY_CLIPBOARD_TEST").is_none() {
        eprintln!("SKIP: set ELY_CLIPBOARD_TEST=1; this replaces the clipboard");
        return;
    }
    let _clipboard = CLIPBOARD.lock().expect("the clipboard lock");
    let mut cx = TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    let (view, _) = cx.update(|app| live_view(app, &install));
    let (_, window) = cx.add_window_view(|_, _| Host(view.clone()));
    window.run_until_parked();
    window.update(|window, app| view.read(app).focus_handle().clone().focus(window, app));
    let select_all = |window: &mut gpui::VisualTestContext| {
        window.update(|_, app| {
            let view = view.read(app);
            let mut worker = view.worker.lock().expect("the worker lock");
            worker
                .run(&view.doc, "edit.select_all", &[])
                .expect("select all");
        });
    };
    let before = || clipboard::write(&Clip::Text("before".into())).expect("the clipboard writes");
    before();
    select_all(window);
    window.simulate_keystrokes("ctrl-insert");
    let copied = until(window, |_| copied_text().as_deref() == Some("Hello 世界"));
    assert!(
        copied,
        "Ctrl+Insert copied to the system clipboard: {:?}",
        copied_text()
    );
    window.simulate_keystrokes("end shift-insert");
    let twice = |text: &str| text.matches("Hello 世界").count() == 2;
    // Its own copy adds no paragraph (#199).
    let pasted = until(window, |cx| {
        paragraphs(&view, cx) == ["Hello 世界Hello 世界"]
    });
    assert!(
        pasted,
        "Shift+Insert pasted the copy: {:?}",
        paragraphs(&view, window)
    );
    before();
    select_all(window);
    window.simulate_keystrokes("shift-delete");
    let cut = until(window, |_| copied_text().is_some_and(|text| twice(&text)));
    assert!(
        cut,
        "Shift+Delete cut to the system clipboard: {:?}",
        copied_text()
    );
    let gone = until(window, |cx| paragraphs(&view, cx).concat().is_empty());
    assert!(
        gone,
        "the cut text is gone: {:?}",
        paragraphs(&view, window)
    );
}

#[test]
fn text_alone_pastes_in_the_carets_format() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    if std::env::var_os("ELY_CLIPBOARD_TEST").is_none() {
        eprintln!("SKIP: set ELY_CLIPBOARD_TEST=1; this replaces the clipboard");
        return;
    }
    let _clipboard = CLIPBOARD.lock().expect("the clipboard lock");
    let cx = TestAppContext::single();
    let (view, _) = cx.update(|app| live_view(app, &install));
    cx.update(|app| {
        let view = view.read(app);
        let mut worker = view.worker.lock().expect("the worker lock");
        worker
            .run(&view.doc, "edit.select_all", &[])
            .expect("all selects");
        worker
            .run(&view.doc, "format.bold", &[])
            .expect("bold sets");
        worker.post_key(&view.doc, 0, 1029).expect("End posts");
    });
    let html = r##"<p><font color="#ff0000" size="7">Loud</font></p>"##;
    clipboard::write(&Clip::Html {
        html: html.into(),
        text: "Loud".into(),
    })
    .expect("the clipboard writes");
    cx.update(|app| view.update(app, |view, _| view.paste_text()));
    flush(&cx);
    let dir = tempfile::tempdir().expect("a temp dir");
    let out = dir.path().join("out.fodt");
    cx.update(|app| {
        let view = view.read(app);
        let mut worker = view.worker.lock().expect("the worker lock");
        view.doc
            .save_as(&mut worker, &crate::file_url(&out), "fodt")
            .expect("the save works");
    });
    let xml = std::fs::read_to_string(&out).expect("the save reads");
    let lines = crate::client::tests::input::paragraphs(&xml);
    assert_eq!(lines, ["Hello 世界Loud"], "one paragraph, the text alone");
    assert!(
        xml.contains("Hello 世界Loud"),
        "one run: the caret's format, no span of its own"
    );
    assert!(
        xml.contains("fo:font-weight=\"bold\""),
        "the caret's bold holds"
    );
    assert!(
        !xml.contains("fo:font-size=\"36pt\""),
        "no size came with it"
    );
    assert!(
        !xml.contains("fo:color=\"#ff0000\""),
        "no color came with it"
    );
    // A picture without text pastes nothing and says so.
    let mut png = Vec::new();
    image::RgbaImage::from_pixel(4, 4, image::Rgba([255, 0, 0, 255]))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .expect("the png encodes");
    clipboard::write(&Clip::Png(png)).expect("the image writes");
    let refused = cx.update(|app| {
        let view = view.read(app);
        let mut worker = view.worker.lock().expect("the worker lock");
        super::super::clip::paste_text(&mut worker, &view.doc)
    });
    let refused = refused.expect_err("no text is an error");
    assert!(refused.to_string().contains("no text"), "{refused}");
}

/// #310: another file's cell lands in the open one.
#[test]
fn a_copied_cell_pastes_into_an_open_cell_without_a_break() {
    use super::super::clip::{copy_out, paste_clip};
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let mut load = |name: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, BOOK).expect("the book writes");
        worker
            .load(&crate::file_url(&path))
            .expect("the book loads")
    };
    let (from, to) = (load("from.fods"), load("to.fods"));
    worker.run(&from, "cell.goto", &["A2"]).expect("the cell");
    worker.run(&from, "cell.enter", &["7"]).expect("7 enters");
    let mut copy = |cells: &str| {
        let mut copied = None;
        worker.run(&from, "cell.goto", &[cells]).expect("the cells");
        copy_out(&mut worker, &from, false, |clip| {
            copied = Some(clip.clone());
            Ok(())
        })
        .expect("the cells copy");
        copied.expect("a clip")
    };
    let (clip, block) = (copy("B1"), copy("A1:B2"));
    assert!(matches!(clip, Clip::Html { .. } | Clip::Pictured { .. }));
    let outside = Clip::Html {
        html: "<table><tr><td>out</td></tr></table>".into(),
        text: "out\r\n".into(),
    };
    let empty = |text: &str| Clip::Html {
        html: "<table><tr><td></td></tr></table>".into(),
        text: text.into(),
    };
    for (cell, clip, want) in [
        ("C1", clip.clone(), "x6"),
        ("C2", Clip::Text("plain".into()), "xplain"),
        ("C3", outside, "xout"),
        ("C4", block, "x2 6\n7 "),
        ("C5", Clip::Text("p\tq\n8".into()), "xp q\n8"),
        ("C6", empty("\r\n"), "x"),
        ("C7", empty("\n"), "x"),
    ] {
        let blank = want == "x";
        if blank {
            // A paste that sends nothing keeps the held copy.
            worker
                .copied_as(&to, Some("held".into()))
                .expect("it marks");
        }
        worker.run(&to, "cell.goto", &[cell]).expect("the cell");
        worker.post_key(&to, 'x' as u32, 535).expect("x types");
        paste_clip(&mut worker, &to, clip).expect("it pastes in the edit");
        if blank {
            let held = worker.copy_mark(&to).expect("the mark reads");
            assert_eq!(held, Some("held"), "{cell}");
        }
        worker.post_key(&to, 0, 1280).expect("Enter enters");
        // The kernel may capitalize a first letter.
        let text = text_at(&mut worker, &to, cell);
        assert_eq!(text.replacen('X', "x", 1), want, "{cell}");
    }
    // Outside an edit the cell comes with its format.
    worker.run(&to, "cell.goto", &["D1"]).expect("the cell");
    let plain = weights(&mut worker, &to, dir.path());
    let bold = Clip::Html {
        html: "<table><tr><td><b>6</b></td></tr></table>".into(),
        text: "6".into(),
    };
    paste_clip(&mut worker, &to, bold).expect("it pastes");
    assert_eq!(text_at(&mut worker, &to, "D1"), "6");
    let bold = weights(&mut worker, &to, dir.path());
    assert!(bold > plain, "the format comes: {plain} then {bold}");
}

/// How often the saved book says bold.
fn weights(worker: &mut Worker, doc: &Doc, dir: &std::path::Path) -> usize {
    let out = dir.join("out.fods");
    doc.save_as(worker, &crate::file_url(&out), "fods")
        .expect("saves");
    let xml = std::fs::read_to_string(&out).expect("the save reads");
    xml.matches("fo:font-weight=\"bold\"").count()
}

/// `cell`'s text on the book's sheet.
fn text_at(worker: &mut Worker, doc: &Doc, cell: &str) -> String {
    let read = worker
        .values(doc, &crate::sheet::cell_at_query(&format!("S!{cell}")))
        .expect("the cell reads");
    crate::sheet::cell_at(&read).expect("a cell").text
}
