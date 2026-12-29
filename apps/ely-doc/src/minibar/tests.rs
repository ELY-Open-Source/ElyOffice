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

/// Page, bar, an openable menu, a right panel's width.
struct Page(
    Entity<LokView>,
    Entity<MiniBar>,
    Option<(u64, Point<Pixels>)>,
    f32,
);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let menu =
            ContextMenu::new("test-menu", Menu::new().item(MenuItem::new("One"))).manual(self.2);
        let page = div()
            .size_full()
            .pr(px(self.3))
            .child(menu.size_full().child(self.0.clone()));
        div()
            .size_full()
            .relative()
            .child(page)
            .child(self.1.clone())
    }
}

/// Paints the front page and bar; the page has keys.
fn paint<'a>(
    cx: &'a mut TestAppContext,
    docs: &Entity<Docs>,
) -> (
    Entity<LokView>,
    Entity<MiniBar>,
    Entity<Page>,
    &'a mut VisualTestContext,
) {
    let (view, doc, bar, props) = cx.update(|app| {
        ely_gpui_component::init_for_tests(app);
        ely_ui::install_theme(app);
        let docs = docs.read(app);
        let tab = docs.active_tab().expect("a tab");
        (
            tab.view.clone(),
            tab.doc.clone(),
            docs.minibar.clone(),
            docs.props.clone(),
        )
    });
    // As each Docs render tells the panel the front tab.
    cx.update(|app| props.update(app, |props, cx| props.show(Some((&view, &doc)), cx)));
    cx.update(|app| bar.update(app, |bar, cx| bar.follow(Some(&view), cx)));
    let (page, shown) = cx.add_window_view(|_, _| Page(view.clone(), bar.clone(), None, 0.0));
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
    shown.update(|_, app| {
        view.update(app, |view, _| {
            view.run("edit.select_all", &[]).expect("select all")
        })
    });
    settle(shown, |app| !view.read(app).selection().is_empty());
    frame(shown);
}

/// A blank document holding `words`, painted.
fn typed<'a>(
    cx: &'a mut TestAppContext,
    docs: &Entity<Docs>,
    words: &str,
) -> (
    Entity<LokView>,
    Entity<MiniBar>,
    Entity<Page>,
    &'a mut VisualTestContext,
) {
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
    shown.update(|_, app| {
        page.update(app, |page, cx| {
            page.2 = Some((1, point(px(300.0), px(200.0))));
            cx.notify();
        })
    });
    frame(shown);
    assert!(!shows(shown), "an open menu hides it");
    shown.simulate_keystrokes("escape");
    frame(shown);
    assert!(
        shows(shown),
        "the menu shut, the bar is back over the selection"
    );
    // A menu and its submenu; both must close.
    shown.simulate_app_menu(true);
    shown.simulate_app_menu(true);
    frame(shown);
    assert!(!shows(shown), "a native menu hides it");
    shown.simulate_app_menu(false);
    frame(shown);
    assert!(!shows(shown), "the submenu shut, the menu is still open");
    shown.simulate_app_menu(false);
    frame(shown);
    assert!(shows(shown), "the native menu shut, the bar is back");
    shown.update(|_, app| {
        docs.update(app, |docs, cx| {
            docs.dialog = Some(crate::actions::Dialog::Templates);
            cx.notify();
        })
    });
    frame(shown);
    assert!(!shows(shown), "a dialog hides it");
}

#[test]
fn an_object_not_laid_out_hides_the_bar_and_leads_the_panel() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let props = cx.update(|app| docs.read(app).props.clone());
    let (view, _, _, shown) = typed(&mut cx, &docs, "Alpha beta");
    select_all(shown, &view);
    for object in [false, true, false] {
        // One step: no kernel batch comes between.
        shown.update(|window, app| {
            view.update(app, |view, cx| {
                let batch = ely_lok::Events {
                    object,
                    selection: view.selection().to_vec(),
                    ..Default::default()
                };
                view.told(batch, cx);
                assert!(view.graphic().is_none(), "it has no place");
            });
            window.refresh();
        });
        assert_eq!(shows(shown), !object, "the bar, an object {object}");
        let led = shown.update(|_, app| props.read(app).on_object(app));
        assert_eq!(led, object, "the panel, an object {object}");
    }
}

#[test]
fn escape_on_a_tool_puts_the_bar_away_until_the_selection_moves() {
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
        (
            view.focus_handle().is_focused(window),
            !view.selection().is_empty(),
        )
    });
    assert!(
        page_keys && selected,
        "the page has the keys and the selection stays"
    );
    // A click drops it; the same selection again shows.
    let (at, keys) = (point(px(400.0), px(300.0)), gpui::Modifiers::default());
    shown.simulate_click(at, keys);
    settle(shown, |app| view.read(app).selection().is_empty());
    select_all(shown, &view);
    assert!(shows(shown), "the same selection, made again, shows it");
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
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_find(&ely_office::FindReplace, window, cx)
    });
    assert!(
        cx.update(|app| docs.read(app).core.finder.is_some()),
        "find is open on the first tab"
    );
    let (view, _, _, shown) = typed(&mut cx, &docs, "Bravo");
    select_all(shown, &view);
    assert!(shows(shown), "the second tab's selection shows the bar");
}

/// Opens the half-highlighted page and paints it.
fn half_lit<'a>(
    cx: &'a mut TestAppContext,
    docs: &Entity<Docs>,
    dir: &std::path::Path,
) -> (
    Entity<LokView>,
    Entity<MiniBar>,
    Entity<Page>,
    &'a mut VisualTestContext,
) {
    let file = dir.join("half.fodt");
    std::fs::write(&file, HALF_LIT).expect("the file writes");
    with_window(cx, docs, |docs, _, cx| docs.open_file(file, cx));
    settle(cx, |app| docs.read(app).core.tabs.len() == 1);
    settled(cx, docs);
    paint(cx, docs)
}

#[test]
fn a_mixed_highlight_reads_mixed_and_quick_presses_flip_from_the_last_asked() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (view, bar, _, shown) = half_lit(&mut cx, &docs, dir.path());
    select_all(shown, &view);
    settle(shown, |app| {
        view.read(app).state(".uno:CharBackColor") == Some(ely_lok::MIXED)
    });
    frame(shown);
    let mixed = shown.debug_bounds("doc-mini format.highlight Mixed false");
    assert!(mixed.is_some(), "the bar reads the mixed highlight");
    let at = mixed.expect("the highlight tool").center();
    let lit = |app: &gpui::App| {
        view.read(app)
            .state(".uno:CharBackColor")
            .and_then(|state| state.parse::<u32>().ok())
    };
    // A press lights it yellow.
    shown.simulate_click(at, gpui::Modifiers::default());
    settle(shown, |app| lit(app) == Some(0xFFFF00));
    // Two presses before any report: off, then on.
    let props = shown.update(|_, app| docs.read(app).props.clone());
    let asked = shown.update(|_, app| {
        bar.update(app, |bar, cx| {
            bar.flip_highlight((&view, &props), cx);
            let first = bar.target.as_ref().map(|(on, _, _)| *on);
            bar.flip_highlight((&view, &props), cx);
            (first, bar.target.as_ref().map(|(on, _, _)| *on))
        })
    });
    assert_eq!(
        asked,
        (Some(false), Some(true)),
        "each press flips the last asked, not the stale state"
    );
    settle(shown, |app| {
        bar.read(app).target.is_none() && lit(app) == Some(0xFFFF00)
    });
}

#[test]
fn the_bar_stays_inside_the_page_beside_a_panel_and_hides_when_it_cannot() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(|app| ely_ui::i18n::install_as("de-DE", app));
    let (view, _, page, shown) = half_lit(&mut cx, &docs, dir.path());
    // A 300 px panel beside a 420 px page.
    shown.update(|_, app| {
        page.update(app, |page, cx| {
            page.3 = 300.0;
            cx.notify();
        })
    });
    shown.simulate_resize(size(px(720.0), px(400.0)));
    select_all(shown, &view);
    let card = shown
        .debug_bounds("doc-selection-bar")
        .expect("the bar shows");
    let (origin, (across, down)) =
        shown.update(|_, app| (view.read(app).origin(), view.read(app).viewport()));
    let (left, top) = (f32::from(origin.x), f32::from(origin.y));
    assert!(
        f32::from(card.left()) >= left && f32::from(card.right()) <= left + across,
        "inside the page across: {card:?}"
    );
    assert!(
        f32::from(card.top()) >= top && f32::from(card.bottom()) <= top + down,
        "inside the page down: {card:?}"
    );
    // A page narrower than the bar shows none.
    shown.simulate_resize(size(px(440.0), px(400.0)));
    frame(shown);
    assert!(!shows(shown), "no room, no bar");
}

#[test]
fn a_pending_highlight_waits_for_its_colour_and_goes_on_a_refusal() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (view, bar, _, shown) = typed(&mut cx, &docs, "Alpha beta");
    select_all(shown, &view);
    // Landed, the colour not yet yellow: still asked.
    shown.update(|_, app| {
        bar.update(app, |bar, cx| {
            bar.target = Some((true, 0, view.read(cx).selection().to_vec()));
            bar.seen(&view, cx);
        })
    });
    assert!(
        shown.update(|_, app| bar.read(app).target.is_some()),
        "a landed input without its colour still waits"
    );
    // A refusal from the kernel: the real state shows.
    shown.update(|_, app| view.update(app, |_, cx| cx.emit(ely_lok::LokError("refused".into()))));
    frame(shown);
    assert!(
        shown.update(|_, app| bar.read(app).target.is_none()),
        "a refusal ends the wait"
    );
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
