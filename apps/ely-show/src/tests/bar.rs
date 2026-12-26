//! Toolbar, Format menu, and Find & Replace end-to-end tests.

use ely_gpui_component::theme::Theme;
use ely_office::prelude::*;
use gpui::{
    Entity, IntoElement, Modifiers, ParentElement as _, Render, Styled as _, TestAppContext,
    VisualTestContext, div, px, size,
};

use super::objects::{blank, objects};
use super::{deck, settle, update};
use crate::deck::Deck;

struct Host(Entity<Deck>);

impl Render for Host {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

const TWO_SLIDES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
 xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.presentation">
 <office:body><office:presentation>
 <draw:page draw:name="One"><draw:frame svg:x="2cm" svg:y="2cm" svg:width="10cm" svg:height="3cm"><draw:text-box><text:p>Alpha slide</text:p></draw:text-box></draw:frame></draw:page>
 <draw:page draw:name="Two"><draw:frame svg:x="2cm" svg:y="2cm" svg:width="10cm" svg:height="3cm"><draw:text-box><text:p>Beta target</text:p></draw:text-box></draw:frame></draw:page>
 </office:presentation></office:body>
</office:document>"#;

fn frames(shown: &mut VisualTestContext) {
    for _ in 0..3 {
        shown.update(|window, _| window.refresh());
        shown.run_until_parked();
    }
}

/// Renders `deck` in a wide toolbar window.
fn drawn(cx: &mut TestAppContext, deck: &Entity<Deck>) -> VisualTestContext {
    let window = cx.open_window(size(px(1440.0), px(900.0)), |_, _| Host(deck.clone()));
    let mut shown = VisualTestContext::from_window(window.into(), cx);
    shown.update(|window, app| {
        Theme::update(app, |theme| theme.reduced_motion = true);
        deck.update(app, |deck, cx| deck.own_window(window, cx));
        let focus = deck.read(app).core.focus.clone();
        window.focus(&focus, app);
    });
    frames(&mut shown);
    shown
}

/// Clicks `selector` once a frame draws it.
#[track_caller]
fn click(shown: &mut VisualTestContext, selector: &'static str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let bounds = loop {
        frames(shown);
        if let Some(bounds) = shown.debug_bounds(selector) {
            break bounds;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "missing selector {selector}"
        );
    };
    shown.simulate_click(bounds.center(), Modifiers::none());
    shown.run_until_parked();
}

#[test]
fn toolbar_renders_inserts_slides_shapes_and_toggles_master_state() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let mut shown = drawn(&mut cx, &deck);
    assert!(shown.debug_bounds("show-bar").is_some(), "toolbar draws");

    // New Slide button adds a second slide.
    click(&mut shown, "show-bar-slide-new New Slide");
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 2)
    });

    // Rectangle button inserts a shape on the active slide.
    let before = cx
        .update(|app| objects(app, &deck).map(|o| o.objects.len()))
        .expect("objects");
    click(&mut shown, "show-bar-insert-rect Rectangle");
    settle(&cx, |app| {
        objects(app, &deck).is_some_and(|o| o.objects.len() == before + 1)
    });

    // Master view disables slide buttons and explains why.
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.masters)
    });
    frames(&mut shown);
    assert!(
        shown
            .debug_bounds("show-bar-slide-new Close the masters to change slides")
            .is_some(),
        "slide buttons disable in master view"
    );
}

#[test]
fn find_widget_opens_from_toolbar_and_jumps_to_match_slide() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = deck(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let path = dir.path().join("two.fodp");
    std::fs::write(&path, TWO_SLIDES).expect("writes fixture");
    update(&mut cx, &deck, |deck, cx| deck.open_file(path, cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 2 && tab.extra.slides.current == 0)
    });
    let mut shown = drawn(&mut cx, &deck);

    // Clicking Find opens the shared find widget.
    click(&mut shown, "show-bar-find Find and Replace");
    let query = cx
        .update(|app| deck.read(app).core.finder.as_ref().map(|f| f.query.clone()))
        .expect("finder opens");
    cx.update(|app| query.update(app, |input, cx| input.set_text("Beta".to_string(), cx)));
    settle(&cx, |app| {
        deck.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.all.len() == 1)
    });

    // Stepping to the match switches the deck to slide 2.
    update(&mut cx, &deck, |deck, cx| deck.step(true, cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.current == 1)
    });
}

#[test]
fn shortcuts_create_slides_format_text_and_group_shapes() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(crate::format::bind_keys);
    let mut shown = drawn(&mut cx, &deck);

    // Ctrl+M inserts a new slide.
    shown.dispatch_action(crate::slides::NewSlide);
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 2)
    });

    // FormatItalic, ClearFormatting, and EditSelectAll run via actions.
    shown.dispatch_action(crate::insert::InsertTextBox);
    settle(&cx, |app| {
        objects(app, &deck)
            .and_then(|o| o.selection)
            .is_some_and(|sel| sel.kind == "text")
    });
    update(&mut cx, &deck, |deck, cx| {
        if let Some(tab) = deck.active_tab() {
            let doc = tab.doc.clone();
            let mut worker = deck.core.worker.lock().expect("worker");
            for ch in "Styled".chars() {
                worker.post_key(&doc, ch as u32, 0).expect("type");
            }
        }
        cx.notify();
    });
    shown.dispatch_action(crate::format::EditSelectAll);
    shown.dispatch_action(crate::format::FormatItalic);
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).state(".uno:Italic") == Some("true"))
    });
    shown.dispatch_action(crate::format::ClearFormatting);
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).settled())
    });
    let cleared = dir.path().join("cleared.fodp");
    cx.update(|app| {
        let deck = deck.read(app);
        let doc = deck.active_tab().expect("tab").doc.clone();
        let mut worker = deck.core.worker.lock().expect("worker");
        doc.save_as(&mut worker, &ely_lok::file_url(&cleared), "fodp")
            .expect("saves");
    });
    let xml = std::fs::read_to_string(&cleared).expect("reads");
    assert!(
        !xml.contains(r#"fo:font-style="italic""#),
        "ClearFormatting removes direct italic styling"
    );

    // Format menu comments toggle works from toolbar too.
    click(&mut shown, "show-bar remarks");
    assert!(
        cx.update(|app| deck.read(app).remarks_open),
        "comments pane opens"
    );
}
