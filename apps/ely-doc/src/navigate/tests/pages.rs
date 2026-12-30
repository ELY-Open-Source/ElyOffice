//! Go to Page, Back and fits, painted (#163).

use gpui::{App, VisualTestContext, point, px, size};

use super::*;
use crate::status::{FitPage, GoToPage};

mod listed;

/// A landscape page, then a portrait one.
const MIXED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles>
  <style:style style:name="Wide" style:family="paragraph" style:master-page-name="Landscape"/>
  <style:style style:name="Tall" style:family="paragraph" style:master-page-name="Standard"/>
  <style:page-layout style:name="pmTall"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm" style:print-orientation="portrait"/></style:page-layout>
  <style:page-layout style:name="pmWide"><style:page-layout-properties fo:page-width="29.7cm" fo:page-height="21cm" style:print-orientation="landscape"/></style:page-layout>
 </office:automatic-styles>
 <office:master-styles>
  <style:master-page style:name="Standard" style:page-layout-name="pmTall"/>
  <style:master-page style:name="Landscape" style:page-layout-name="pmWide"/>
 </office:master-styles>
 <office:body><office:text>
  <text:p text:style-name="Wide">wide</text:p>
  <text:p text:style-name="Tall">tall</text:p>
 </office:text></office:body>
</office:document>"#;

/// Paints `view` in a window, so it has a viewport.
struct Shown(Entity<ely_lok::LokView>);

impl gpui::Render for Shown {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement as _, Styled as _};
        gpui::div().size_full().child(self.0.clone())
    }
}

/// Opens `text` and paints it `high` pixels tall.
fn painted<'a>(
    cx: &'a mut TestAppContext,
    docs: &Entity<Docs>,
    path: &std::path::Path,
    (text, pages, high): (&str, usize, f32),
) -> (u64, Entity<LokView>, &'a mut VisualTestContext) {
    let tab = open_text(cx, docs, path, text);
    let view = cx.update(|app| {
        ely_gpui_component::init_for_tests(app);
        ely_ui::install_theme(app);
        docs.read(app).active_tab().expect("a tab").view.clone()
    });
    let (_, shown) = cx.add_window_view(|_, _| Shown(view.clone()));
    shown.simulate_resize(size(px(800.0), px(high)));
    frame(shown);
    settle(shown, |app| {
        view.read(app).pages().len() >= pages && view.read(app).cursor().is_some()
    });
    (tab, view, shown)
}

fn frame(shown: &mut VisualTestContext) {
    shown.update(|window, _| window.refresh());
    shown.run_until_parked();
}

fn page(shown: &mut VisualTestContext, docs: &Entity<Docs>) -> Option<usize> {
    shown
        .update(|_, app| docs.read(app).page_position(app))
        .map(|(at, _)| at)
}

fn go(shown: &mut VisualTestContext, docs: &Entity<Docs>, tab: u64, to: usize) {
    shown.update(|_, app| docs.update(app, |docs, cx| docs.go_to_page(tab, to, cx)));
    frame(shown);
}

fn wheel(shown: &mut VisualTestContext, lines: f32) {
    shown.simulate_event(gpui::ScrollEvent {
        position: point(px(400.0), px(250.0)),
        delta: gpui::ScrollDelta::Lines(point(0.0, lines)),
        ..Default::default()
    });
    frame(shown);
    // A notch glides; let it land.
    for _ in 0..5 {
        shown
            .executor()
            .advance_clock(std::time::Duration::from_millis(60));
        frame(shown);
    }
}

fn back(shown: &mut VisualTestContext, docs: &Entity<Docs>) {
    with_window(shown, docs, |docs, window, cx| {
        docs.on_back(&GoBack, window, cx)
    });
    frame(shown);
}

/// Whether 1-based page `at` starts at the view's top.
fn leads(app: &App, view: &Entity<LokView>, at: usize) -> bool {
    let view = view.read(app);
    let page = view.pages()[at - 1];
    (view.window_point((page.0, page.1)).y - view.origin().y).abs() <= px(1.0)
}

/// Whether 1-based page `at` shows whole in the view.
fn whole(app: &App, view: &Entity<LokView>, at: usize) -> bool {
    let view = view.read(app);
    let page = view.pages()[at - 1];
    let (top, bottom) = (
        view.window_point((page.0, page.1)),
        view.window_point((page.0 + page.2, page.1 + page.3)),
    );
    let (origin, (across, down)) = (view.origin(), view.viewport());
    top.x >= origin.x
        && top.y >= origin.y
        && f32::from(bottom.x - origin.x) <= across + 1.0
        && f32::from(bottom.y - origin.y) <= down + 1.0
}

#[test]
fn go_to_page_and_both_fits_show_the_page_asked() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (tab, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 600.0),
    );
    assert_eq!(page(shown, &docs), Some(1), "the first page shows");
    go(shown, &docs, tab, 3);
    assert_eq!(page(shown, &docs), Some(3), "page 3 is the one shown");
    assert!(
        shown.update(|_, app| leads(app, &view, 3)),
        "its top leads the view"
    );
    // A dialog asked of another tab does nothing here.
    go(shown, &docs, tab + 99, 1);
    assert_eq!(page(shown, &docs), Some(3), "not done to another tab");
    with_window(shown, &docs, |docs, window, cx| {
        docs.on_fit_page(&FitPage, window, cx)
    });
    frame(shown);
    assert!(
        shown.update(|_, app| whole(app, &view, 3)),
        "Fit Page shows page 3 whole"
    );
    assert_eq!(page(shown, &docs), Some(3), "still page 3");
    with_window(shown, &docs, |docs, window, cx| {
        docs.on_fit_width(&crate::status::FitWidth, window, cx)
    });
    frame(shown);
    shown.update(|_, app| {
        let read = view.read(app);
        let third = read.pages()[2];
        let (left, right) = (
            read.window_point((third.0, third.1)).x,
            read.window_point((third.0 + third.2, third.1)).x,
        );
        let across = f32::from(right - left);
        assert!(
            across > read.viewport().0 * 0.85 && across <= read.viewport().0 + 1.0,
            "the width fits: {across}"
        );
    });
    assert_eq!(page(shown, &docs), Some(3), "still page 3");
}

#[test]
fn back_after_two_page_jumps_returns_through_each() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (tab, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 600.0),
    );
    // The cursor stays on page 1 through both jumps.
    go(shown, &docs, tab, 2);
    go(shown, &docs, tab, 3);
    assert_eq!(page(shown, &docs), Some(3));
    back(shown, &docs);
    assert_eq!(
        page(shown, &docs),
        Some(2),
        "the first Back returns to page 2"
    );
    assert!(
        shown.update(|_, app| leads(app, &view, 2)),
        "page 2 leads the view again"
    );
    back(shown, &docs);
    settle(shown, |app| {
        docs.read(app).page_position(app).map(|(at, _)| at) == Some(1)
    });
    assert!(
        shown.update(|_, app| docs.read(app).back.is_empty()),
        "each place was taken once"
    );
    // Back after jumping off a picked page returns there.
    go(shown, &docs, tab, 3);
    let first = shown.update(|_, app| view.read(app).pages()[0]);
    shown.update(|_, app| docs.update(app, |docs, cx| docs.jump((first.0, first.1, 0, 0), cx)));
    settle(shown, |app| {
        cursor_y(app, &docs).is_some_and(|y| y < view.read(app).pages()[1].1)
    });
    frame(shown);
    assert_eq!(page(shown, &docs), Some(1), "the jump shows page 1");
    back(shown, &docs);
    assert_eq!(
        page(shown, &docs),
        Some(3),
        "Back returns to page 3, not the cursor's page"
    );
}

#[test]
fn go_to_page_shows_a_narrow_page_after_a_wide_one_scrolled_across() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (tab, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("mixed.fodt"),
        (MIXED, 2, 600.0),
    );
    let (wide, narrow) =
        shown.update(|_, app| (view.read(app).pages()[0], view.read(app).pages()[1]));
    assert!(
        wide.2 > narrow.2,
        "a wide page, then a narrow one: {wide:?} {narrow:?}"
    );
    shown.update(|_, app| view.update(app, |view, cx| view.set_zoom(0.8, cx)));
    frame(shown);
    // Scrolled to the wide page's right edge.
    shown.update(|_, app| {
        view.update(app, |view, cx| {
            view.show((wide.0 + wide.2 - 300, wide.1, 300, 300), cx)
        })
    });
    frame(shown);
    assert!(
        shown.update(|_, app| view.read(app).scroll().0 > 0),
        "the view scrolled across"
    );
    go(shown, &docs, tab, 2);
    assert_eq!(page(shown, &docs), Some(2));
    assert!(
        shown.update(|_, app| leads(app, &view, 2)),
        "its top leads the view"
    );
    shown.update(|_, app| {
        let read = view.read(app);
        let (left, right) = (
            read.window_point((narrow.0, narrow.1)).x,
            read.window_point((narrow.0 + narrow.2, narrow.1)).x,
        );
        let origin = read.origin().x;
        assert!(
            left >= origin - px(1.0) && right <= origin + px(read.viewport().0 + 1.0),
            "the narrow page shows across: {left:?}..{right:?}"
        );
    });
}

#[test]
fn with_every_page_in_view_the_page_asked_stays_until_a_scroll() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (tab, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 1000.0),
    );
    shown.update(|_, app| view.update(app, |view, cx| view.set_zoom(0.25, cx)));
    frame(shown);
    assert_eq!(
        shown.update(|_, app| view.read(app).scroll()),
        (0, 0),
        "the whole document shows"
    );
    go(shown, &docs, tab, 3);
    assert_eq!(
        page(shown, &docs),
        Some(3),
        "the page asked, not the one mid-view"
    );
    with_window(shown, &docs, |docs, window, cx| {
        docs.on_fit_page(&FitPage, window, cx)
    });
    frame(shown);
    assert!(
        shown.update(|_, app| whole(app, &view, 3)),
        "Fit Page fits page 3"
    );
    assert_eq!(page(shown, &docs), Some(3));
    let before = shown.update(|_, app| view.read(app).scroll());
    wheel(shown, 3.0);
    assert_ne!(
        shown.update(|_, app| view.read(app).scroll()),
        before,
        "the wheel scrolled"
    );
    assert_eq!(
        shown.update(|_, app| view.read(app).view_place().page),
        None,
        "a scroll lets go of the page"
    );
    wheel(shown, -3.0);
    assert_eq!(
        shown.update(|_, app| view.read(app).scroll()),
        before,
        "scrolled back to the same spot"
    );
    assert_eq!(
        shown.update(|_, app| view.read(app).view_place().page),
        None,
        "the pick stays let go"
    );
}

#[test]
fn a_window_too_short_for_the_page_asked_lets_go_of_it() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (tab, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 1000.0),
    );
    shown.update(|_, app| view.update(app, |view, cx| view.set_zoom(0.25, cx)));
    frame(shown);
    go(shown, &docs, tab, 3);
    assert_eq!(page(shown, &docs), Some(3));
    shown.simulate_resize(size(px(800.0), px(300.0)));
    frame(shown);
    assert_eq!(
        shown.update(|_, app| view.read(app).scroll().1),
        0,
        "the offset stays"
    );
    assert_eq!(
        shown.update(|_, app| view.read(app).view_place().page),
        None,
        "page 3 left the view"
    );
    assert_ne!(page(shown, &docs), Some(3), "the page shown is one in view");
    shown.simulate_resize(size(px(800.0), px(1000.0)));
    frame(shown);
    assert_eq!(
        shown.update(|_, app| view.read(app).view_place().page),
        None,
        "back in view, it is not picked again"
    );
}

#[test]
fn back_after_a_scroll_then_a_jump_restores_that_scroll() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (tab, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 600.0),
    );
    let cursor = shown.update(|_, app| view.read(app).cursor());
    // The wheel reaches page 2; the cursor stays.
    for _ in 0..20 {
        if page(shown, &docs) == Some(2) {
            break;
        }
        wheel(shown, -8.0);
    }
    assert_eq!(page(shown, &docs), Some(2), "the wheel reached page 2");
    let scrolled = shown.update(|_, app| view.read(app).scroll());
    go(shown, &docs, tab, 3);
    assert_eq!(page(shown, &docs), Some(3));
    back(shown, &docs);
    let (at, now) = shown.update(|_, app| (view.read(app).scroll(), view.read(app).cursor()));
    assert!(
        (at.0 - scrolled.0).abs() <= 15 && (at.1 - scrolled.1).abs() <= 15,
        "Back restores the scroll: {at:?}, was {scrolled:?}"
    );
    assert_eq!(now, cursor, "the cursor did not move");
    assert_eq!(page(shown, &docs), Some(2));
}

#[test]
fn back_after_a_scroll_then_an_outline_jump_restores_that_scroll() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (_, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 600.0),
    );
    let cursor = shown.update(|_, app| view.read(app).cursor());
    // The wheel reaches page 3; the cursor stays.
    for _ in 0..40 {
        if page(shown, &docs) == Some(3) {
            break;
        }
        wheel(shown, -8.0);
    }
    assert_eq!(page(shown, &docs), Some(3), "the wheel reached page 3");
    let scrolled = shown.update(|_, app| view.read(app).scroll());
    let first = shown.update(|_, app| view.read(app).pages()[0]);
    shown.update(|_, app| docs.update(app, |docs, cx| docs.jump((first.0, first.1, 0, 0), cx)));
    frame(shown);
    back(shown, &docs);
    let at = shown.update(|_, app| view.read(app).scroll());
    assert!(
        (at.0 - scrolled.0).abs() <= 15 && (at.1 - scrolled.1).abs() <= 15,
        "Back returns to what was shown: {at:?}, was {scrolled:?}"
    );
    assert_eq!(page(shown, &docs), Some(3));
    assert!(cursor.is_some());
}

fn last(shown: &mut VisualTestContext, docs: &Entity<Docs>) -> Option<crate::navigate::Place> {
    shown.update(|_, app| docs.read(app).back.last().map(|place| place.1))
}

fn jump_to_page(
    shown: &mut VisualTestContext,
    docs: &Entity<Docs>,
    view: &Entity<LokView>,
    at: usize,
) {
    let page = shown.update(|_, app| view.read(app).pages()[at - 1]);
    shown.update(|_, app| docs.update(app, |docs, cx| docs.jump((page.0, page.1, 0, 0), cx)));
    frame(shown);
    settle(shown, |app| view.read(app).settled());
}

#[test]
fn a_caret_on_screen_is_what_back_returns_to() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (_, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 600.0),
    );
    let cursor = shown
        .update(|_, app| view.read(app).cursor())
        .expect("a caret");
    jump_to_page(shown, &docs, &view, 3);
    assert_eq!(
        last(shown, &docs),
        Some(crate::navigate::Place::Cursor(cursor)),
        "the caret was in view"
    );
}

#[test]
fn a_jump_that_landed_in_place_is_no_longer_the_place() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (_, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 600.0),
    );
    // The second jump leaves the caret where it was.
    jump_to_page(shown, &docs, &view, 1);
    jump_to_page(shown, &docs, &view, 1);
    for _ in 0..40 {
        if page(shown, &docs) == Some(3) {
            break;
        }
        wheel(shown, -8.0);
    }
    assert_eq!(page(shown, &docs), Some(3), "the wheel reached page 3");
    jump_to_page(shown, &docs, &view, 2);
    assert!(
        matches!(last(shown, &docs), Some(crate::navigate::Place::View(_))),
        "{:?}",
        last(shown, &docs)
    );
}

#[test]
fn back_before_the_jump_reports_stays_where_it_went() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (_, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 600.0),
    );
    for _ in 0..40 {
        if page(shown, &docs) == Some(3) {
            break;
        }
        wheel(shown, -8.0);
    }
    let scrolled = shown.update(|_, app| view.read(app).scroll());
    // Page 2 moves the caret, so a report comes.
    let second = shown.update(|_, app| view.read(app).pages()[1]);
    with_window(shown, &docs, |docs, window, cx| {
        docs.jump((second.0, second.1, 0, 0), cx);
        docs.on_back(&GoBack, window, cx);
    });
    frame(shown);
    settle(shown, |app| view.read(app).settled());
    frame(shown);
    let at = shown.update(|_, app| view.read(app).scroll());
    assert!(
        (at.0 - scrolled.0).abs() <= 15 && (at.1 - scrolled.1).abs() <= 15,
        "the late report does not scroll: {at:?}, was {scrolled:?}"
    );
}

#[test]
fn back_abandons_the_jump_it_overtook() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (_, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 600.0),
    );
    for _ in 0..40 {
        if page(shown, &docs) == Some(3) {
            break;
        }
        wheel(shown, -8.0);
    }
    let (first, second) =
        shown.update(|_, app| (view.read(app).pages()[0], view.read(app).pages()[1]));
    // Back, then a new jump, all before page 2 reports.
    with_window(shown, &docs, |docs, window, cx| {
        docs.jump((second.0, second.1, 0, 0), cx);
        docs.on_back(&GoBack, window, cx);
        docs.jump((first.0, first.1, 0, 0), cx);
    });
    assert!(
        matches!(last(shown, &docs), Some(crate::navigate::Place::View(_))),
        "{:?}",
        last(shown, &docs)
    );
}

/// R31.84: the outline came before the kernel told its cursor.
#[test]
fn a_jump_before_any_cursor_returns_to_the_view() {
    use crate::navigate::Place;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (_, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 600.0),
    );
    let older = (u64::MAX, Place::Cursor((0, 0, 0, 0)));
    let start = shown.update(|_, app| view.read(app).scroll());
    let (second, third) =
        shown.update(|_, app| (view.read(app).pages()[1], view.read(app).pages()[2]));
    shown.update(|_, app| {
        docs.update(app, |docs, _| docs.back.push(older));
        view.update(app, |view, cx| view.told(ely_lok::Events::default(), cx));
        assert_eq!(view.read(app).cursor(), None);
        docs.update(app, |docs, cx| docs.jump((third.0, third.1, 0, 0), cx));
    });
    assert!(
        matches!(last(shown, &docs), Some(Place::View(_))),
        "{:?}",
        last(shown, &docs)
    );
    // A jump still on its way stays the place.
    let to = (second.0, second.1, 0, 0);
    shown.update(|_, app| docs.update(app, |docs, cx| docs.jump(to, cx)));
    assert_eq!(
        last(shown, &docs),
        Some(Place::Cursor((third.0, third.1, 0, 0)))
    );
    for _ in 0..2 {
        with_window(shown, &docs, |docs, window, cx| {
            docs.on_back(&GoBack, window, cx)
        });
        frame(shown);
        settle(shown, |app| view.read(app).settled());
        frame(shown);
    }
    let at = shown.update(|_, app| view.read(app).scroll());
    assert!(
        (at.0 - start.0).abs() <= 15 && (at.1 - start.1).abs() <= 15,
        "back where it began: {at:?}, was {start:?}"
    );
    assert_eq!(
        shown.update(|_, app| docs.read(app).back.clone()),
        [older],
        "the older history is not spent"
    );
}

#[test]
fn go_to_page_leaves_when_another_document_comes_to_the_front() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (tab, _, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 600.0),
    );
    with_window(shown, &docs, |docs, window, cx| {
        docs.on_go_to_page(&GoToPage, window, cx)
    });
    let asked = |app: &App| matches!(docs.read(app).dialog, Some(crate::actions::Dialog::GoToPage { tab: at, .. }) if at == tab);
    assert!(
        shown.update(|_, app| asked(app)),
        "Go to Page asks over the long document"
    );
    let other = dir.path().join("columns.fodt");
    std::fs::write(&other, COLUMNS).expect("the file writes");
    with_window(shown, &docs, |docs, _, cx| docs.open_file(other, cx));
    settle(shown, |app| {
        docs.read(app).core.tabs.len() == 2 && docs.read(app).core.active() != Some(tab)
    });
    // The check each render runs.
    shown.update(|_, app| docs.update(app, |docs, cx| docs.drop_stale_dialog(cx)));
    assert!(
        shown.update(|_, app| docs.read(app).dialog.is_none()),
        "Go to Page left with its document"
    );
    // Asked late of the tab behind, nothing moves in front.
    go(shown, &docs, tab, 3);
    assert_eq!(page(shown, &docs), Some(1), "the front document stays");
}

#[test]
fn a_zoom_there_and_back_lets_go_of_the_page_asked() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (tab, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 1000.0),
    );
    shown.update(|_, app| view.update(app, |view, cx| view.set_zoom(0.25, cx)));
    frame(shown);
    go(shown, &docs, tab, 3);
    assert_eq!(page(shown, &docs), Some(3));
    for larger in [true, false] {
        shown.update(|_, app| view.update(app, |view, cx| view.zoom_step(larger, cx)));
        frame(shown);
    }
    assert_eq!(
        shown.update(|_, app| (view.read(app).zoom(), view.read(app).scroll())),
        (0.25, (0, 0)),
        "back where it was"
    );
    assert_eq!(
        shown.update(|_, app| view.read(app).view_place().page),
        None,
        "the zoom let go of page 3"
    );
    assert_eq!(page(shown, &docs), Some(2), "the page mid-view");
    with_window(shown, &docs, |docs, window, cx| {
        docs.on_fit_page(&FitPage, window, cx)
    });
    frame(shown);
    assert!(
        shown.update(|_, app| whole(app, &view, 2)),
        "Fit Page fits page 2"
    );
    with_window(shown, &docs, |docs, window, cx| {
        docs.on_fit_width(&crate::status::FitWidth, window, cx)
    });
    frame(shown);
    assert_eq!(page(shown, &docs), Some(2), "Fit Width keeps page 2");
}

#[test]
fn a_stopped_engine_takes_go_to_page_and_the_fits_until_it_restarts() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let path = dir.path().join("long.fodt");
    let (tab, _, shown) = painted(&mut cx, &docs, &path, (LONG, 3, 600.0));
    // A restart signs as the app's author, set at start.
    shown.update(|_, app| {
        docs.read(app)
            .core
            .worker
            .lock()
            .expect("the worker")
            .set_author("Ada")
            .expect("signs")
    });
    with_window(shown, &docs, |docs, window, cx| {
        docs.on_go_to_page(&GoToPage, window, cx)
    });
    let stop = shown
        .update(|_, app| docs.read(app).core.shared.get().stop.clone())
        .expect("the engine can be stopped");
    stop().expect("the engine stops");
    crate::tests::slow::fail_a_load(shown, &docs, &path);
    shown.update(|_, app| docs.update(app, |docs, cx| docs.drop_stale_dialog(cx)));
    shown.update(|_, app| {
        let docs = docs.read(app);
        assert!(docs.dialog.is_none(), "Go to Page left with the engine");
        assert_eq!(docs.page_position(app), None, "no page indicator");
        assert!(!docs.menu_now(app).1, "the page items grey");
    });
    let marked = shown.update(|_, app| docs.read(app).back.len());
    go(shown, &docs, tab, 3);
    assert_eq!(
        shown.update(|_, app| docs.read(app).back.len()),
        marked,
        "nothing goes to Back"
    );
    with_window(shown, &docs, |docs, _, cx| docs.restart_engine(cx));
    settle(shown, |app| {
        docs.read(app).core.shared.get().stopped.is_none()
            && docs.read(app).page_position(app).is_some()
    });
    assert!(
        shown.update(|_, app| docs.read(app).menu_now(app).1),
        "the page items return"
    );
}
