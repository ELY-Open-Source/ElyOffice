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
        tab.view.read(app).missing_fonts().iter().map(|(name, _)| name.as_str()).eq(["Nowhere Sans"])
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
        Some(second),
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
        Some(home),
        "a landed jump is no longer the place"
    );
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
        docs.open_with(copy.clone(), "wrong".into(), cx)
    });
    settle(&cx, |app| asked(app, true));
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.core.dialog = None;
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
    let refused = worker.load(&url).expect_err("the saved copy keeps its password");
    assert_eq!(refused.kind(), std::io::ErrorKind::PermissionDenied, "{refused}");
    let again = worker.unlock(&url, "secret").expect("the password opens the copy");
    let flat = dir.path().join("opened.fodt");
    again.save_as(&mut worker, &ely_lok::file_url(&flat), "fodt").expect("flattens");
    worker.close_doc(again).expect("closes");
    assert!(std::fs::read_to_string(&flat).expect("reads").contains("Teh cat"), "the locked text opens");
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
    let follows = |cx: &mut TestAppContext| cx.update(|app| docs.read(app).navigator.read(app).shown.is_some());
    // Tools › Navigator and View › Left Panel send this.
    let fold = |cx: &mut TestAppContext| {
        with_window(cx, &docs, |_, window, cx| window.dispatch_action(Box::new(ely_ui::commands::ToggleLeftPanel), cx));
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
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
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
    let heading = |n: i32| ely_lok::review::Heading { text: format!("Part {n}"), level: 0, rect: (0, n * 100, 10, 10), current: false };
    cx.update(|app| navigator.update(app, |navigator, cx| {
        navigator.outline = vec![heading(1), heading(2), heading(3)];
        cx.notify();
    }));
    let (_, vcx) = cx.add_window_view(|_, _| Host(navigator.clone()));
    let target = |vcx: &mut gpui::VisualTestContext| vcx.update(|_, app| docs.read(app).going.map(|going| going.3));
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
        let (position, modifiers, button) = (third, gpui::Modifiers::none(), gpui::MouseButton::Left);
        let down = gpui::MouseDownEvent { position, modifiers, button, click_count: 1, first_mouse: false };
        window.dispatch_event(gpui::PlatformInput::MouseDown(down), app);
        let up = gpui::MouseUpEvent { position, modifiers, button, click_count: 1 };
        window.dispatch_event(gpui::PlatformInput::MouseUp(up), app);
    });
    assert_eq!(target(vcx), Some((0, 300, 10, 10)), "the click goes where its row was");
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
        !tab.view.read(app).missing_fonts().is_empty()
    });
    let missing = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        tab.view.read(app).missing_fonts().iter().map(|(name, _)| name.clone()).collect::<Vec<_>>()
    });
    assert_eq!(missing, ["Nowhere Sans"], "the lookup found DejaVu Sans");
}

/// Paints `view` in a window, so it has a viewport.
struct Shown(Entity<ely_lok::LokView>);

impl gpui::Render for Shown {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        use gpui::{ParentElement as _, Styled as _};
        gpui::div().size_full().child(self.0.clone())
    }
}

#[test]
fn go_to_page_and_both_fits_show_the_page_asked() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let tab = open_long(&mut cx, &docs, dir.path());
    let view = cx.update(|app| {
        ely_gpui_component::init_for_tests(app);
        ely_ui::install_theme(app);
        docs.read(app).active_tab().expect("a tab").view.clone()
    });
    let (_, shown) = cx.add_window_view(|_, _| Shown(view.clone()));
    shown.simulate_resize(gpui::size(gpui::px(800.0), gpui::px(600.0)));
    let frame = |shown: &mut gpui::VisualTestContext| {
        shown.update(|window, _| window.refresh());
        shown.run_until_parked();
    };
    frame(shown);
    settle(shown, |app| view.read(app).pages().len() >= 3 && view.read(app).cursor().is_some());
    let page = |app: &gpui::App| docs.read(app).page_position(app);
    assert_eq!(shown.update(|_, app| page(app)).map(|(at, _)| at), Some(1), "the first page shows");
    // Page 3's top leads the view; Back can return.
    let before = shown.update(|_, app| docs.read(app).back.len());
    shown.update(|_, app| docs.update(app, |docs, cx| docs.go_to_page(tab, 3, cx)));
    frame(shown);
    shown.update(|_, app| {
        let third = view.read(app).pages()[2];
        assert_eq!(page(app).map(|(at, _)| at), Some(3), "page 3 is the one shown");
        assert!(view.read(app).window_point((third.0, third.1)).y <= view.read(app).origin().y + gpui::px(1.0), "its top leads the view");
        assert_eq!(docs.read(app).back.len(), before + 1, "Back can return");
    });
    // A dialog asked of another tab does nothing here.
    shown.update(|_, app| docs.update(app, |docs, cx| docs.go_to_page(tab + 99, 1, cx)));
    assert_eq!(shown.update(|_, app| page(app)).map(|(at, _)| at), Some(3), "not done to another tab");
    // Fit Page: page 3 whole inside the view.
    with_window(shown, &docs, |docs, window, cx| docs.on_fit_page(&crate::status::FitPage, window, cx));
    frame(shown);
    shown.update(|_, app| {
        let read = view.read(app);
        let third = read.pages()[2];
        let (top, bottom) = (read.window_point((third.0, third.1)), read.window_point((third.0 + third.2, third.1 + third.3)));
        let (origin, size) = (read.origin(), read.viewport());
        assert!(top.x >= origin.x && top.y >= origin.y, "its top left shows: {top:?}");
        assert!(f32::from(bottom.x - origin.x) <= size.0 + 1.0 && f32::from(bottom.y - origin.y) <= size.1 + 1.0, "its bottom right shows: {bottom:?}");
        assert_eq!(page(app).map(|(at, _)| at), Some(3), "still page 3");
    });
    // Fit Width: page 3 spans the view across.
    with_window(shown, &docs, |docs, window, cx| docs.on_fit_width(&crate::status::FitWidth, window, cx));
    frame(shown);
    shown.update(|_, app| {
        let read = view.read(app);
        let third = read.pages()[2];
        let (left, right) = (read.window_point((third.0, third.1)).x, read.window_point((third.0 + third.2, third.1)).x);
        let across = f32::from(right - left);
        assert!(across > read.viewport().0 * 0.85 && across <= read.viewport().0 + 1.0, "the width fits: {across}");
        assert_eq!(page(app).map(|(at, _)| at), Some(3), "still page 3");
    });
}
