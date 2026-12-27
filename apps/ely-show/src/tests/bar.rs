//! Toolbar, Format menu, and Find & Replace end-to-end tests.

use ely_gpui_component::{secondary, theme::Theme};
use ely_office::prelude::*;
use gpui::{
    AppContext as _, Entity, IntoElement, Modifiers, ParentElement as _, Render, Styled as _,
    TestAppContext, VisualTestContext, div, px, size,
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
fn chords_in_the_find_box_leave_the_slides_alone() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(crate::format::bind_keys);
    let mut shown = drawn(&mut cx, &deck);
    shown.simulate_keystrokes(secondary!("f"));
    frames(&mut shown);
    let focused = shown.update(|window, app| {
        let finder = deck.read(app).core.finder.as_ref().expect("finder opens");
        gpui::Focusable::focus_handle(&finder.query, app).is_focused(window)
    });
    assert!(focused, "the find box has the keyboard");
    shown.write_to_clipboard(gpui::ClipboardItem::new_string("word".into()));
    shown.dispatch_action(crate::format::EditPaste);
    frames(&mut shown);
    let asked = shown.update(|_, app| {
        let finder = deck.read(app).core.finder.as_ref().expect("finder opens");
        finder.query.read(app).text().to_string()
    });
    assert_eq!(asked, "word", "the Edit menu pastes in the find box");
    let bound = shown.update(|window, app| {
        let stack = window.context_stack();
        let keymap = app.key_bindings();
        let taken = |keys: &'static str| {
            let keys = [gpui::Keystroke::parse(keys).expect("a chord")];
            let (bindings, _) = keymap.borrow().bindings_for_input(&keys, &stack);
            bindings
                .iter()
                .any(|binding| binding.action().name().starts_with("show::"))
        };
        [
            "ctrl-m",
            secondary!("shift-d"),
            secondary!("l"),
            secondary!("b"),
            secondary!("1"),
        ]
        .map(|keys| (keys, taken(keys)))
    });
    for (keys, taken) in bound {
        assert!(!taken, "{keys} would change the slide behind the box");
    }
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
    let canvas = cx.update(|app| {
        let tab = deck.read(app).active_tab().expect("a tab");
        tab.view.read(app).focus_handle().clone()
    });
    let slides = |app: &gpui::App| {
        let tab = deck.read(app).active_tab().expect("a tab");
        tab.extra.slides.list.len()
    };

    shown.update(|window, app| window.focus(&canvas, app));
    shown.simulate_keystrokes("ctrl-m");
    settle(&cx, |app| slides(app) == 2);

    // The strip takes slide chords too.
    click(&mut shown, "show-slide-0");
    shown.simulate_keystrokes(secondary!("shift-d"));
    settle(&cx, |app| slides(app) == 3);
    shown.update(|window, app| window.focus(&canvas, app));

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
    let points = |app: &gpui::App| {
        let tab = deck.read(app).active_tab().expect("a tab");
        let height = tab.view.read(app).state(".uno:FontHeight");
        height.and_then(|height| height.parse::<f32>().ok())
    };
    settle(&cx, |app| points(app).is_some());
    let before = cx.update(|app| points(app)).expect("a size");
    shown.simulate_keystrokes(secondary!(">"));
    settle(&cx, |app| points(app).is_some_and(|size| size > before));
    shown.simulate_keystrokes(secondary!("<"));
    settle(&cx, |app| points(app) == Some(before));
    shown.simulate_keystrokes(secondary!("i"));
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

/// The matches, the chosen one and the slide shown.
fn found_at(app: &gpui::App, deck: &Entity<Deck>) -> (usize, Option<usize>, usize) {
    let deck = deck.read(app);
    let finder = deck.core.finder.as_ref().expect("finder opens");
    let slide = deck.active_tab().expect("a tab").extra.slides.current;
    (finder.all.len(), finder.current, slide)
}

/// Two like slides, stepped through to the second one's match.
fn stepped(
    cx: &mut TestAppContext,
    dir: &std::path::Path,
) -> Option<(Entity<Deck>, VisualTestContext)> {
    let deck = deck(cx, dir)?;
    let path = dir.join("like.fodp");
    let like = TWO_SLIDES
        .replace("Alpha slide", "Same words")
        .replace("Beta target", "Same words");
    std::fs::write(&path, like).expect("writes fixture");
    update(cx, &deck, |deck, cx| deck.open_file(path, cx));
    settle(cx, |app| super::counts(app, &deck) == (2, 2));
    let mut shown = drawn(cx, &deck);
    click(&mut shown, "show-bar-find Find and Replace");
    let query = cx
        .update(|app| deck.read(app).core.finder.as_ref().map(|f| f.query.clone()))
        .expect("finder opens");
    cx.update(|app| query.update(app, |input, cx| input.set_text("Same", cx)));
    settle(cx, |app| found_at(app, &deck).0 == 2);
    for slide in [0, 1] {
        update(cx, &deck, |deck, cx| deck.step(true, cx));
        settle(cx, |app| found_at(app, &deck) == (2, Some(slide), slide));
    }
    super::quiet(cx, &deck);
    Some((deck, shown))
}

#[test]
fn like_words_selected_by_hand_on_another_slide_are_no_match_reached() {
    const HOME: i32 = 1028;
    const SHIFT_RIGHT: i32 = 1027 | 4096;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, _shown)) = stepped(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let view = cx.update(|app| deck.read(app).active_tab().expect("a tab").view.clone());
    cx.update(|app| view.update(app, |view, _| view.show_part(0)));
    settle(&cx, |app| found_at(app, &deck) == (2, None, 0));
    super::quiet(&cx, &deck);
    super::history::type_at_end(&mut cx, &deck, "");
    super::link::kernel(&mut cx, &deck, |worker, doc| {
        for key in [HOME, SHIFT_RIGHT, SHIFT_RIGHT, SHIFT_RIGHT, SHIFT_RIGHT] {
            worker.post_key(doc, 0, key).expect("selects");
        }
    });
    settle(&cx, |app| {
        let match_at = deck.read(app).core.finder.as_ref().expect("a finder").all[1].1;
        view.read(app).selection() == [match_at]
    });
    super::quiet(&cx, &deck);
    let at = cx.update(|app| found_at(app, &deck));
    assert_eq!(at, (2, None, 0), "the number is the other slide's");
    assert!(
        !cx.update(|app| view.read(app).selects_found()),
        "a hand selection stays plain"
    );
}

#[test]
fn like_matches_on_two_slides_are_told_apart_and_replaced_everywhere() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, mut shown)) = stepped(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let pictures = |app: &gpui::App| {
        let extra = &deck.read(app).active_tab().expect("a tab").extra;
        ["One", "Two"].map(|slide| extra.thumbs.get(slide).map(|picture| picture.id))
    };
    let before = cx.update(|app| pictures(app));
    assert!(before.iter().all(Option::is_some), "both are painted");
    let with = shown.update(|window, app| {
        app.new(|cx| {
            let mut field = ely_gpui_component::forms::TextInput::new(window, cx);
            field.set_text("Other", cx);
            field
        })
    });
    update(&mut cx, &deck, |deck, cx| {
        deck.core.finder.as_mut().expect("finder opens").replace = Some(with);
        deck.replace(true, cx);
    });
    settle(&cx, |app| {
        let now = pictures(app);
        super::counts(app, &deck) == (2, 2) && (0..2).all(|slide| now[slide] != before[slide])
    });
}

#[test]
fn find_stays_shut_under_a_dialog() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(crate::format::bind_keys);
    let mut shown = drawn(&mut cx, &deck);
    update(&mut cx, &deck, |deck, cx| deck.ask_link(cx));
    settle(&cx, |app| deck.read(app).dialog.is_some());
    frames(&mut shown);
    let chords = [secondary!("f"), ely_office::REPLACE_KEYS, "f3", "shift-f3"];
    for keys in chords {
        shown.simulate_keystrokes(keys);
        frames(&mut shown);
        let (asking, finding) = cx.update(|app| {
            let deck = deck.read(app);
            (deck.dialog.is_some(), deck.core.finder.is_some())
        });
        assert!(asking && !finding, "{keys} stays with the dialog");
    }

    let close = |cx: &mut TestAppContext, shown: &mut VisualTestContext| {
        update(cx, &deck, |deck, cx| {
            deck.dialog = None;
            cx.notify();
        });
        shown.update(|window, app| {
            let focus = deck.read(app).core.focus.clone();
            window.focus(&focus, app);
        });
        frames(shown);
    };
    close(&mut cx, &mut shown);
    shown.simulate_keystrokes("f3");
    frames(&mut shown);
    let query = cx
        .update(|app| deck.read(app).core.finder.as_ref().map(|f| f.query.clone()))
        .expect("F3 asks for the words");
    cx.update(|app| query.update(app, |query, cx| query.set_text("word", cx)));
    shown.simulate_keystrokes(ely_office::REPLACE_KEYS);
    frames(&mut shown);
    let focused = shown.update(|window, app| {
        let finder = deck.read(app).core.finder.as_ref().expect("still open");
        let field = finder.replace.as_ref().expect("a Replace field");
        gpui::Focusable::focus_handle(field, app).is_focused(window)
    });
    assert!(focused, "Replace takes the keyboard");

    super::quiet(&cx, &deck);
    update(&mut cx, &deck, |deck, cx| deck.ask_link(cx));
    settle(&cx, |app| deck.read(app).dialog.is_some());
    frames(&mut shown);
    let sent = |app: &gpui::App| {
        let deck = deck.read(app);
        deck.active_tab().expect("a tab").view.read(app).sent()
    };
    let before = cx.update(|app| sent(app));
    shown.simulate_keystrokes("f3 shift-f3");
    frames(&mut shown);
    assert_eq!(cx.update(|app| sent(app)), before, "no step under a dialog");
}
