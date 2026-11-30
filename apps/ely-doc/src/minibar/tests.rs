use ely_gpui_component::menus::{ContextMenu, Menu, MenuItem};
use gpui::{TestAppContext, VisualTestContext};

use super::*;
use crate::tests::{blank, docs, settle, settled, type_into, with_window};

/// Half the words highlighted yellow.
const HALF_LIT: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:style style:name="Lit" style:family="text"><style:text-properties fo:background-color="#ffff00"/></style:style></office:automatic-styles>
 <office:body><office:text><text:p><text:span text:style-name="Lit">Lit</text:span> plain</text:p></office:text></office:body>
</office:document>"##;

/// The page, its bar, and a menu it can open.
struct Page(Entity<LokView>, Entity<MiniBar>, Option<(u64, Point<Pixels>)>);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let menu = ContextMenu::new("test-menu", Menu::new().item(MenuItem::new("One"))).manual(self.2);
        div().size_full().relative().child(menu.size_full().child(self.0.clone())).child(self.1.clone())
    }
}

/// Paints the front page and bar; the page has keys.
fn paint<'a>(
    cx: &'a mut TestAppContext,
    docs: &Entity<Docs>,
) -> (Entity<LokView>, Entity<MiniBar>, Entity<Page>, &'a mut VisualTestContext) {
    let (view, doc, bar, props) = cx.update(|app| {
        ely_gpui_component::init_for_tests(app);
        ely_ui::install_theme(app);
        let docs = docs.read(app);
        let tab = docs.active_tab().expect("a tab");
        (tab.view.clone(), tab.doc.clone(), docs.minibar.clone(), docs.props.clone())
    });
    // As each Docs render tells the panel the front tab.
    cx.update(|app| props.update(app, |props, cx| props.show(Some((&view, &doc)), cx)));
    cx.update(|app| bar.update(app, |bar, cx| bar.follow(Some(&view), cx)));
    let (page, shown) = cx.add_window_view(|_, _| Page(view.clone(), bar.clone(), None));
    shown.simulate_resize(size(px(800.0), px(600.0)));
    shown.update(|window, app| window.focus(&view.read(app).focus_handle().clone(), app));
    frame(shown);
    (view, bar, page, shown)
}

fn frame(shown: &mut VisualTestContext) {
    shown.update(|window, _| window.refresh());
    shown.run_until_parked();
}

fn shows(shown: &mut VisualTestContext) -> bool {
    shown.debug_bounds("doc-selection-bar").is_some()
}

fn select_all(shown: &mut VisualTestContext, view: &Entity<LokView>) {
    shown.update(|_, app| view.update(app, |view, _| view.run("edit.select_all", &[]).expect("select all")));
    settle(shown, |app| !view.read(app).selection().is_empty());
    frame(shown);
}

/// A blank document holding `words`, painted.
fn typed<'a>(cx: &'a mut TestAppContext, docs: &Entity<Docs>, words: &str) -> (Entity<LokView>, Entity<MiniBar>, Entity<Page>, &'a mut VisualTestContext) {
    blank(cx, docs);
    type_into(cx, docs, words);
    paint(cx, docs)
}

#[test]
fn the_bar_shows_with_the_keys_and_goes_for_a_drag_a_menu_or_a_dialog() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (view, _, page, shown) = typed(&mut cx, &docs, "Alpha beta");
    assert!(!shows(shown), "no selection, no bar");
    select_all(shown, &view);
    assert!(shows(shown), "a selection shows the bar");
    let (at, keys) = (point(px(400.0), px(300.0)), gpui::Modifiers::default());
    shown.simulate_mouse_down(at, MouseButton::Left, keys);
    frame(shown);
    assert!(!shows(shown), "a drag hides it");
    shown.simulate_mouse_up(at, MouseButton::Left, keys);
    select_all(shown, &view);
    assert!(shows(shown), "selected again, it shows");
    // A library menu takes the keys, then hands them back.
    shown.update(|_, app| page.update(app, |page, cx| {
        page.2 = Some((1, point(px(300.0), px(200.0))));
        cx.notify();
    }));
    frame(shown);
    assert!(!shows(shown), "an open menu hides it");
    shown.simulate_keystrokes("escape");
    frame(shown);
    assert!(shows(shown), "the menu shut, the bar is back over the selection");
    shown.update(|_, app| docs.update(app, |docs, cx| {
        docs.dialog = Some(crate::actions::Dialog::Templates);
        cx.notify();
    }));
    frame(shown);
    assert!(!shows(shown), "a dialog hides it");
}

#[test]
fn escape_on_a_tool_puts_the_bar_away_and_keeps_the_selection() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (view, bar, _, shown) = typed(&mut cx, &docs, "Alpha beta");
    select_all(shown, &view);
    shown.update(|window, app| window.focus(&bar.read(app).focus.clone(), app));
    frame(shown);
    assert!(shows(shown), "a tool with the keys keeps it");
    shown.simulate_keystrokes("escape");
    frame(shown);
    assert!(!shows(shown), "Escape puts it away");
    let (page_keys, selected) = shown.update(|window, app| {
        let view = view.read(app);
        (view.focus_handle().is_focused(window), !view.selection().is_empty())
    });
    assert!(page_keys && selected, "the page has the keys and the selection stays");
}

#[test]
fn find_left_open_in_another_tab_leaves_this_tabs_bar() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    with_window(&mut cx, &docs, |docs, window, cx| docs.on_find(&ely_office::FindReplace, window, cx));
    assert!(cx.update(|app| docs.read(app).core.finder.is_some()), "find is open on the first tab");
    let (view, _, _, shown) = typed(&mut cx, &docs, "Bravo");
    select_all(shown, &view);
    assert!(shows(shown), "the second tab's selection shows the bar");
}

#[test]
fn a_mixed_highlight_reads_mixed_and_a_second_press_waits_for_the_first() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let file = dir.path().join("half.fodt");
    std::fs::write(&file, HALF_LIT).expect("the file writes");
    with_window(&mut cx, &docs, |docs, _, cx| docs.open_file(file, cx));
    settle(&cx, |app| docs.read(app).core.tabs.len() == 1);
    settled(&cx, &docs);
    let (view, bar, _, shown) = paint(&mut cx, &docs);
    select_all(shown, &view);
    settle(shown, |app| view.read(app).state(".uno:CharBackColor") == Some(ely_lok::MIXED));
    frame(shown);
    let mixed = shown.debug_bounds("doc-mini format.highlight (Mixed, false)");
    assert!(mixed.is_some(), "the bar reads the mixed highlight");
    let at = mixed.expect("the highlight tool").center();
    let pressed = |shown: &mut VisualTestContext| shown.update(|_, app| bar.read(app).highlighting);
    shown.simulate_click(at, gpui::Modifiers::default());
    let first = pressed(shown);
    shown.simulate_click(at, gpui::Modifiers::default());
    let second = pressed(shown);
    settle(shown, |app| view.read(app).reached(view.read(app).sent()));
    settle(shown, |app| view.read(app).state(".uno:CharBackColor") != Some(ely_lok::MIXED));
    let lit = shown.update(|_, app| view.read(app).state(".uno:CharBackColor").and_then(|state| state.parse::<u32>().ok()));
    assert!(first.is_some(), "the first press ran");
    // Held: all yellow; let through after the report: cleared.
    match first == second {
        true => assert_eq!(lit, Some(0xFFFF00), "one press: all yellow"),
        false => assert_eq!(lit, None, "a press after the report: cleared"),
    }
}

#[test]
fn union_bounds_merges_multiline_selection() {
    assert_eq!(union_bounds(&[]), None);
    let a = Bounds::new(point(px(120.0), px(200.0)), size(px(180.0), px(20.0)));
    let b = Bounds::new(point(px(80.0), px(220.0)), size(px(140.0), px(20.0)));
    let merged = union_bounds(&[a, b]).expect("merged");
    assert_eq!(merged.left(), px(80.0));
    assert_eq!(merged.top(), px(200.0));
    assert_eq!(merged.right(), px(300.0));
    assert_eq!(merged.bottom(), px(240.0));
}

#[test]
fn anchor_places_above_flips_below_near_top_and_clamps_sides() {
    let viewport = Bounds::new(point(px(100.0), px(80.0)), size(px(800.0), px(600.0)));
    let mid = Bounds::new(point(px(400.0), px(300.0)), size(px(100.0), px(20.0)));
    let above = anchor_point(mid, viewport, (200.0, 34.0), 8.0);
    assert_eq!(above, point(px(350.0), px(258.0)));

    let top = Bounds::new(point(px(110.0), px(90.0)), size(px(40.0), px(20.0)));
    let below = anchor_point(top, viewport, (200.0, 34.0), 8.0);
    assert_eq!(below.x, px(108.0));
    assert_eq!(below.y, px(118.0));

    let right = Bounds::new(point(px(860.0), px(300.0)), size(px(30.0), px(20.0)));
    let clamped = anchor_point(right, viewport, (200.0, 34.0), 8.0);
    assert_eq!(clamped.x, px(692.0));
}
