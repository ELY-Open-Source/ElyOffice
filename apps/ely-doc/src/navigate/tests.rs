use gpui::{Entity, TestAppContext};

use super::*;
use crate::tests::{docs, settle, settled, with_window, written};
use ely_office::Dialog;

/// Three pages, two headings, a font the system lacks.
const LONG: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:font-face-decls><style:font-face style:name="Nowhere Sans" svg:font-family="&apos;Nowhere Sans&apos;"/></office:font-face-decls>
 <office:automatic-styles>
  <style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:break-before="page"/></style:style>
  <style:style style:name="T1" style:family="text"><style:text-properties style:font-name="Nowhere Sans"/></style:style>
 </office:automatic-styles>
 <office:body><office:text>
  <text:h text:outline-level="1">First part</text:h><text:p>alpha <text:span text:style-name="T1">odd</text:span></text:p>
  <text:h text:style-name="P1" text:outline-level="1">Second part</text:h><text:p>bravo</text:p>
  <text:p text:style-name="P1">charlie</text:p>
 </office:text></office:body>
</office:document>"#;

/// Two headings side by side in two columns.
const COLUMNS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles>
  <style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:break-before="column"/></style:style>
  <style:page-layout style:name="pm1"><style:page-layout-properties><style:columns fo:column-count="2" fo:column-gap="0.5cm"/></style:page-layout-properties></style:page-layout>
 </office:automatic-styles>
 <office:master-styles><style:master-page style:name="Standard" style:page-layout-name="pm1"/></office:master-styles>
 <office:body><office:text>
  <text:h text:outline-level="1">First part</text:h><text:p>alpha</text:p>
  <text:h text:style-name="P1" text:outline-level="1">Second part</text:h><text:p>bravo</text:p>
 </office:text></office:body>
</office:document>"#;

fn open_long(cx: &mut TestAppContext, docs: &Entity<Docs>, dir: &std::path::Path) -> u64 {
    open_text(cx, docs, &dir.join("long.fodt"), LONG)
}

fn open_text(
    cx: &mut TestAppContext,
    docs: &Entity<Docs>,
    path: &std::path::Path,
    text: &str,
) -> u64 {
    let path = path.to_path_buf();
    std::fs::write(&path, text).expect("the file writes");
    with_window(cx, docs, |docs, _, cx| docs.open_file(path.clone(), cx));
    settle(cx, |app| docs.read(app).core.tabs.len() == 1);
    settled(cx, docs);
    cx.update(|app| docs.read(app).core.tabs[0].id)
}

fn cursor_y(app: &gpui::App, docs: &Entity<Docs>) -> Option<i32> {
    let tab = docs.read(app).active_tab()?;
    tab.view.read(app).cursor().map(|cursor| cursor.1)
}

#[test]
fn headings_and_pages_jump_and_back_returns() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open_long(&mut cx, &docs, dir.path());
    settle(&cx, |app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        ely_lok::document_fonts(tab.view.read(app).missing_fonts())
            .iter()
            .map(|(name, _)| name.as_str())
            .eq(["Nowhere Sans"])
            && tab.view.read(app).cursor().is_some()
    });
    let navigator = cx.update(|app| docs.read(app).navigator.clone());
    cx.update(|app| {
        let (view, doc) = {
            let tab = docs.read(app).active_tab().expect("a tab");
            (tab.view.clone(), tab.doc.clone())
        };
        navigator.update(app, |navigator, cx| navigator.show(Some((&view, &doc)), cx));
    });
    settle(&cx, |app| navigator.read(app).outline.len() == 2);
    let current = |app: &gpui::App| {
        let navigator = navigator.read(app);
        navigator.outline.iter().position(|heading| heading.current)
    };
    settle(&cx, |app| current(app) == Some(0));
    let start = cx.update(|app| cursor_y(app, &docs)).expect("a cursor");
    let (first, second) = cx.update(|app| {
        let outline = &navigator.read(app).outline;
        (outline[0].rect, outline[1].rect)
    });
    let third = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        tab.view.read(app).pages()[2]
    });
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.jump(second, cx);
            docs.jump((third.0, third.1, 0, 0), cx);
        })
    });
    settle(&cx, |app| {
        cursor_y(app, &docs).is_some_and(|y| y >= third.1)
    });
    assert_eq!(
        cx.update(|app| docs.read(app).back.last().map(|place| place.1)),
        Some(crate::navigate::Place::Cursor(second)),
        "a jump in flight is the place"
    );
    settle(&cx, |app| current(app) == Some(1));
    let between =
        |app: &gpui::App| cursor_y(app, &docs).is_some_and(|y| y >= second.1 && y < third.1);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_back(&GoBack, window, cx)
    });
    settle(&cx, between);
    cx.update(|app| docs.update(app, |docs, cx| docs.jump(first, cx)));
    settle(&cx, |app| current(app) == Some(0));
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_back(&GoBack, window, cx)
    });
    settle(&cx, between);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_back(&GoBack, window, cx)
    });
    settle(&cx, |app| {
        cursor_y(app, &docs).is_some_and(|y| y <= start + 300)
    });
    let home = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        tab.view.read(app).cursor().expect("a cursor")
    });
    cx.update(|app| docs.update(app, |docs, cx| docs.jump(second, cx)));
    settle(&cx, between);
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    cx.update(|app| view.update(app, |view, cx| view.reveal(home, cx)));
    settle(&cx, |app| {
        cursor_y(app, &docs).is_some_and(|y| y <= start + 300)
    });
    cx.update(|app| docs.update(app, |docs, cx| docs.jump((third.0, third.1, 0, 0), cx)));
    settle(&cx, |app| {
        cursor_y(app, &docs).is_some_and(|y| y >= third.1)
    });
    assert_eq!(
        cx.update(|app| docs.read(app).back.last().map(|place| place.1)),
        Some(crate::navigate::Place::Cursor(home)),
        "a landed jump is no longer the place"
    );
}

/// A jump is a click, which an armed brush paints.
#[test]
fn a_jump_never_paints_with_the_brush() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open_long(&mut cx, &docs, dir.path());
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    let state = |app: &gpui::App, uno: &str| view.read(app).state(uno).map(str::to_string);
    let style = |app: &gpui::App| state(app, ".uno:StyleApply");
    let armed = |app: &gpui::App| state(app, ".uno:FormatPaintbrush").as_deref() == Some("true");
    settle(&cx, |app| {
        style(app).as_deref() == Some("Heading 1") && cursor_y(app, &docs).is_some()
    });
    let third = cx.update(|app| view.read(app).pages()[2]);
    let to = (third.0, third.1, 0, 0);
    let heading = cx.update(|app| view.read(app).cursor().expect("the caret"));
    // Two jumps at once must not arm it again.
    for jumps in [&[to][..], &[heading, to]] {
        cx.update(|app| docs.update(app, |docs, cx| docs.jump(heading, cx)));
        settle(&cx, |app| style(app).as_deref() == Some("Heading 1"));
        cx.update(|app| docs.update(app, |docs, cx| docs.run_active("format.paint", &[], cx)));
        settle(&cx, armed);

        cx.update(|app| {
            docs.update(app, |docs, cx| {
                for jump in jumps {
                    docs.jump(*jump, cx);
                }
            })
        });
        settle(&cx, |app| {
            cursor_y(app, &docs).is_some_and(|y| y >= third.1) && !armed(app)
        });
        // Painted, charlie would be a heading for good.
        settle(&cx, |app| {
            style(app).is_some_and(|name| name != "Heading 1")
        });
    }
}

#[test]
fn the_current_heading_follows_the_cursor_across_columns() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open_text(&mut cx, &docs, &dir.path().join("columns.fodt"), COLUMNS);
    let navigator = cx.update(|app| docs.read(app).navigator.clone());
    cx.update(|app| {
        let (view, doc) = {
            let tab = docs.read(app).active_tab().expect("a tab");
            (tab.view.clone(), tab.doc.clone())
        };
        navigator.update(app, |navigator, cx| navigator.show(Some((&view, &doc)), cx));
    });
    let current = |app: &gpui::App| {
        let navigator = navigator.read(app);
        navigator.outline.iter().position(|heading| heading.current)
    };
    settle(&cx, |app| current(app) == Some(0));
    let (first, second) = cx.update(|app| {
        let outline = &navigator.read(app).outline;
        (outline[0].rect, outline[1].rect)
    });
    assert_eq!(first.1, second.1, "the headings sit side by side");
    cx.update(|app| docs.update(app, |docs, cx| docs.jump(second, cx)));
    settle(&cx, |app| current(app) == Some(1));
    cx.update(|app| docs.update(app, |docs, cx| docs.jump(first, cx)));
    settle(&cx, |app| current(app) == Some(0));
}

#[test]
fn pdfs_export_a_range_and_locked_files_ask() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = open_long(&mut cx, &docs, dir.path());
    let pdf = dir.path().join("two.pdf");
    let only_two = ely_lok::Pdf {
        pages: Some((2, 2)),
        comments: false,
        changes: true,
        handouts: 0,
        range: None,
    };
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.export_to(id, pdf.clone(), only_two, cx)
        })
    });
    written(&cx, &pdf, None);
    let source = dir.path().join("long.fodt");
    let link = dir.path().join("link.pdf");
    std::fs::hard_link(&source, &link).expect("the hard link");
    #[cfg(unix)]
    let aliases = {
        let alias = dir.path().join("alias.pdf");
        std::os::unix::fs::symlink(&source, &alias).expect("the alias");
        vec![alias]
    };
    #[cfg(not(unix))]
    let aliases: Vec<std::path::PathBuf> = Vec::new();
    for target in [source.clone(), link].iter().chain(&aliases) {
        cx.update(|app| {
            docs.update(app, |docs, cx| {
                docs.export_to(id, target.clone(), ely_lok::Pdf::default(), cx)
            })
        });
    }
    assert_eq!(
        std::fs::read_to_string(&source).expect("the source reads"),
        LONG,
        "an open source is never replaced"
    );
    let locked = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/ely-lok/src/client/tests/locked.odt");
    let copy = dir.path().join("locked.odt");
    std::fs::copy(&locked, &copy).expect("the fixture copies");
    let asked = |app: &gpui::App, wrong: bool| matches!(&docs.read(app).core.dialog, Some(Dialog::Password { wrong: was, .. }) if *was == wrong);
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.open_file(copy.clone(), cx)
    });
    settle(&cx, |app| asked(app, false));
    // As submitting does: the prompt closes, then the load.
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.core.dialog = None;
        cx.notify();
        docs.open_with(copy.clone(), "wrong".into(), cx)
    });
    settle(&cx, |app| asked(app, true));
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.core.dialog = None;
        cx.notify();
        docs.open_with(copy.clone(), "secret".into(), cx)
    });
    settle(&cx, |app| docs.read(app).core.tabs.len() == 2);
    let out = dir.path().join("opened.odt");
    let opened = cx.update(|app| docs.read(app).core.tabs[1].id);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(opened, out.clone(), None, window, cx)
    });
    written(&cx, &out, None);
    let worker = cx.update(|app| docs.read(app).core.worker.clone());
    let mut worker = worker.lock().expect("the worker lock");
    let url = ely_lok::file_url(&out);
    let refused = worker
        .load(&url)
        .expect_err("the saved copy keeps its password");
    assert_eq!(
        refused.kind(),
        std::io::ErrorKind::PermissionDenied,
        "{refused}"
    );
    let again = worker
        .unlock(&url, "secret")
        .expect("the password opens the copy");
    let flat = dir.path().join("opened.fodt");
    again
        .save_as(&mut worker, &ely_lok::file_url(&flat), "fodt")
        .expect("flattens");
    worker.close_doc(again).expect("closes");
    assert!(
        std::fs::read_to_string(&flat)
            .expect("reads")
            .contains("Teh cat"),
        "the locked text opens"
    );
}

#[test]
fn a_hidden_navigator_reads_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    crate::tests::blank(&mut cx, &docs);
    let follows = |cx: &mut TestAppContext| {
        cx.update(|app| docs.read(app).navigator.read(app).shown.is_some())
    };
    // Tools › Navigator and View › Left Panel send this.
    let fold = |cx: &mut TestAppContext| {
        with_window(cx, &docs, |_, window, cx| {
            window.dispatch_action(Box::new(ely_ui::commands::ToggleLeftPanel), cx)
        });
        cx.update(|app| docs.update(app, |docs, cx| docs.left_view(cx)));
    };
    cx.update(|app| docs.update(app, |docs, cx| docs.left_view(cx)));
    assert!(follows(&mut cx), "shown: it follows the tab");
    fold(&mut cx);
    assert!(!follows(&mut cx), "hidden: no tab to reread");
    fold(&mut cx);
    assert!(follows(&mut cx), "shown again: it reads once more");
}

/// The navigator alone as a window's view.
struct Host(Entity<Navigator>);

impl gpui::Render for Host {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        gpui::div().size_full().child(self.0.clone())
    }
}

#[test]
fn an_outline_click_goes_where_its_row_was_drawn() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    crate::tests::blank(&mut cx, &docs);
    let navigator = cx.update(|app| docs.read(app).navigator.clone());
    let heading = |n: i32| ely_lok::review::Heading {
        text: format!("Part {n}"),
        level: 0,
        rect: (0, n * 100, 10, 10),
        current: false,
    };
    cx.update(|app| {
        navigator.update(app, |navigator, cx| {
            navigator.outline = vec![heading(1), heading(2), heading(3)];
            cx.notify();
        })
    });
    let (_, vcx) = cx.add_window_view(|_, _| Host(navigator.clone()));
    let target = |vcx: &mut gpui::VisualTestContext| {
        vcx.update(|_, app| docs.read(app).going.map(|going| going.3))
    };
    // Find where the drawn third row sits.
    let third = (0..120)
        .map(|step| gpui::point(gpui::px(40.), gpui::px(step as f32 * 4.)))
        .find(|at| {
            vcx.simulate_click(*at, gpui::Modifiers::none());
            target(vcx) == Some((0, 300, 10, 10))
        })
        .expect("the third row is drawn");
    vcx.update(|_, app| docs.update(app, |docs, _| docs.going = None));
    // The list shrinks; the click lands on the old frame.
    vcx.update(|window, app| {
        navigator.update(app, |navigator, cx| {
            navigator.outline.truncate(1);
            cx.notify();
        });
        let (position, modifiers, button) =
            (third, gpui::Modifiers::none(), gpui::MouseButton::Left);
        let down = gpui::MouseDownEvent {
            position,
            modifiers,
            button,
            click_count: 1,
            first_mouse: false,
        };
        window.dispatch_event(gpui::PlatformInput::MouseDown(down), app);
        let up = gpui::MouseUpEvent {
            position,
            modifiers,
            button,
            click_count: 1,
        };
        window.dispatch_event(gpui::PlatformInput::MouseUp(up), app);
    });
    assert_eq!(
        target(vcx),
        Some((0, 300, 10, 10)),
        "the click goes where its row was"
    );
}

/// A bundled font spelled otherwise, and one nowhere.
const SPELLED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:font-face-decls>
  <style:font-face style:name="DEJAVU SANS" svg:font-family="&apos;DEJAVU SANS&apos;"/>
  <style:font-face style:name="Nowhere Sans" svg:font-family="&apos;Nowhere Sans&apos;"/>
 </office:font-face-decls>
 <office:automatic-styles>
  <style:style style:name="T1" style:family="text"><style:text-properties style:font-name="DEJAVU SANS"/></style:style>
  <style:style style:name="T2" style:family="text"><style:text-properties style:font-name="Nowhere Sans"/></style:style>
 </office:automatic-styles>
 <office:body><office:text>
  <text:p><text:span text:style-name="T1">found</text:span> <text:span text:style-name="T2">lost</text:span></text:p>
 </office:text></office:body>
</office:document>"#;

#[test]
fn a_font_found_by_its_search_name_is_not_missing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open_text(&mut cx, &docs, &dir.path().join("spelled.fodt"), SPELLED);
    settle(&cx, |app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        !ely_lok::document_fonts(tab.view.read(app).missing_fonts()).is_empty()
    });
    let missing = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        ely_lok::document_fonts(tab.view.read(app).missing_fonts())
            .iter()
            .map(|(name, _)| name.clone())
            .collect::<Vec<_>>()
    });
    assert_eq!(missing, ["Nowhere Sans"], "the lookup found DejaVu Sans");
}

#[test]
fn navigator_filters_outline_pages_and_bookmarks() {
    let heading = |text: &str, level: u64| Heading {
        text: text.into(),
        level,
        current: false,
        rect: (0, (level as i32) * 100, 10, 10),
    };
    let outline = vec![
        heading("Introduction", 0),
        heading("Market Analysis", 1),
        heading("Regional Breakdown", 2),
        heading("Conclusion", 0),
    ];
    assert_eq!(filter_outline(&outline, "", None), vec![0, 1, 2, 3]);
    assert_eq!(filter_outline(&outline, "", Some(1)), vec![0, 3]);
    assert_eq!(filter_outline(&outline, "", Some(2)), vec![0, 1, 3]);
    assert_eq!(filter_outline(&outline, "analysis", None), vec![1]);
    assert_eq!(
        filter_outline(&outline, "ANALYSIS", Some(1)),
        Vec::<usize>::new()
    );
    assert_eq!(filter_outline(&outline, "in", None), vec![0]);

    let pages = filter_pages(12, "1", |n| format!("Page {n}"));
    assert_eq!(pages, vec![0, 9, 10, 11]);
    assert_eq!(filter_pages(12, "page 5", |n| format!("Page {n}")), vec![4]);
    assert_eq!(
        filter_pages(12, "99", |n| format!("Page {n}")),
        Vec::<usize>::new()
    );

    let marks = vec![
        Bookmark {
            name: "Summary".into(),
            rect: Some((0, 0, 10, 10)),
        },
        Bookmark {
            name: "Appendix_A".into(),
            rect: Some((0, 200, 10, 10)),
        },
    ];
    assert_eq!(filter_marks(&marks, "app"), vec![1]);
    assert_eq!(filter_marks(&marks, "missing"), Vec::<usize>::new());
}

#[test]
fn navigator_filter_enter_jumps_to_first_matching_heading() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open_long(&mut cx, &docs, dir.path());
    let navigator = cx.update(|app| docs.read(app).navigator.clone());
    cx.update(|app| {
        let (view, doc) = {
            let tab = docs.read(app).active_tab().expect("a tab");
            (tab.view.clone(), tab.doc.clone())
        };
        navigator.update(app, |navigator, cx| navigator.show(Some((&view, &doc)), cx));
    });
    // A jump marks the cursor once the kernel told it.
    settle(&cx, |app| {
        navigator.read(app).outline.len() == 2 && cursor_y(app, &docs).is_some()
    });
    let second = cx.update(|app| navigator.read(app).outline[1].rect);
    with_window(&mut cx, &docs, |_, window, cx| {
        navigator.update(cx, |nav, cx| {
            let filter = nav.ensure_filter(window, cx);
            filter.update(cx, |input, cx| input.set_text("second", cx));
        });
    });
    cx.update(|app| {
        navigator.update(app, |nav, cx| nav.jump_first(cx));
    });
    settle(&cx, |app| {
        cursor_y(app, &docs).is_some_and(|y| y >= second.1)
    });
    let marked = cx.update(|app| docs.read(app).back.len());
    assert_eq!(marked, 1, "the jump marked its place");
    cx.update(|app| {
        navigator.update(app, |nav, cx| {
            let filter = nav.filter.clone().expect("the filter was made");
            filter.update(cx, |input, cx| input.set_text(" ", cx));
            nav.jump_first(cx);
        });
    });
    let marked = cx.update(|app| docs.read(app).back.len());
    assert_eq!(marked, 1, "a blank filter's Enter goes nowhere");
}

#[test]
fn a_list_not_read_yet_is_not_called_empty() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open_long(&mut cx, &docs, dir.path());
    let navigator = cx.update(|app| docs.read(app).navigator.clone());
    let early = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        let (view, doc) = (tab.view.clone(), tab.doc.clone());
        navigator.update(app, |navigator, cx| {
            navigator.show(Some((&view, &doc)), cx);
            navigator.pane = Pane::Marks;
            navigator.empty_note()
        })
    });
    assert_eq!(early, None, "nothing was read yet");
    settle(&cx, |app| navigator.read(app).outline.len() == 2);
    cx.update(|app| {
        navigator.update(app, |navigator, _| {
            assert_eq!(navigator.empty_note(), Some("doc.nav.empty_marks"));
            navigator.unplaced = Some(1);
            assert_eq!(navigator.empty_note(), None, "one is not laid out");
            navigator.pane = Pane::Outline;
            assert_eq!(navigator.empty_note(), None, "two headings");
        });
    });
}

#[test]
fn deleting_a_bookmark_refreshes_the_navigator_list() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    crate::tests::blank(&mut cx, &docs);
    let navigator = cx.update(|app| docs.read(app).navigator.clone());
    cx.update(|app| {
        let (view, doc) = {
            let tab = docs.read(app).active_tab().expect("a tab");
            (tab.view.clone(), tab.doc.clone())
        };
        navigator.update(app, |navigator, cx| navigator.show(Some((&view, &doc)), cx));
        docs.update(app, |docs, cx| {
            docs.run_active("bookmark.insert", &["Alpha"], cx);
            docs.run_active("bookmark.insert", &["Beta"], cx);
        });
    });
    settle(&cx, |app| navigator.read(app).marks.len() == 2);
    cx.update(|app| navigator.update(app, |navigator, _| navigator.pane = Pane::Marks));
    let window = cx.add_window(|_, _| Host(navigator.clone()));
    let mut shown = gpui::VisualTestContext::from_window(window.into(), &cx);
    crate::props::bar_tests::frames(&mut shown);
    let button = shown.debug_bounds("delete Alpha").expect("its button");
    shown.simulate_click(button.center(), gpui::Modifiers::none());
    cx.update(|app| assert!(docs.read(app).going.is_none(), "the row does not jump"));
    settle(&cx, |app| {
        let marks = &navigator.read(app).marks;
        marks.len() == 1 && marks[0].name == "Beta"
    });
}

#[test]
fn a_protected_bookmark_stays_and_leaves_nothing_to_save() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let shut = LONG
        .replace(
            "xmlns:style=",
            "xmlns:ooo=\"http://openoffice.org/2004/office\" xmlns:config=\"urn:oasis:names:tc:opendocument:xmlns:config:1.0\" xmlns:style=",
        )
        .replace(
            " <office:font-face-decls>",
            " <office:settings><config:config-item-set config:name=\"ooo:configuration-settings\">\
             <config:config-item config:name=\"ProtectBookmarks\" config:type=\"boolean\">true\
             </config:config-item></config:config-item-set></office:settings>\
             <office:font-face-decls>",
        )
        .replace(
            "<text:p>bravo",
            "<text:p><text:bookmark text:name=\"Kept\"/>bravo",
        );
    open_text(&mut cx, &docs, &dir.path().join("shut.fodt"), &shut);
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.run_active("bookmark.delete", &["Kept"], cx)
        })
    });
    settled(&cx, &docs);
    cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        assert!(!tab.dirty(app), "a refusal leaves nothing to save");
        assert_eq!(tab.state_key(app), "office.state.saved");
    });
}

mod pages;
