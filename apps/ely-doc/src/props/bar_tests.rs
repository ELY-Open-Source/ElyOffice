//! The toolbar runs the kernel's commands (GitHub #67).

use ely_gpui_component::theme::Theme;
use gpui::{Entity, TestAppContext, VisualTestContext};

use crate::docs::Docs;
use crate::tests::{blank, docs, settle, type_into};
use ely_office::prelude::*;

/// The docs, under one Edit item when named.
pub(crate) struct Host(Entity<Docs>, pub(crate) Option<&'static str>);

impl gpui::Render for Host {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement as _, Styled as _};
        let bar = self.1.map(|key| {
            let name = Docs::text(cx, key, &[]);
            let mut menu = crate::menu::edit_menu((false, false), true, cx);
            menu.items.retain(
                |item| matches!(item, gpui::MenuItem::Action { name: of, .. } if *of == name),
            );
            ely_gpui_component::menus::MenuBar::new("menu-bar", vec![menu.owned()])
        });
        gpui::div()
            .size_full()
            .flex()
            .flex_col()
            .children(bar)
            .child(gpui::div().flex_1().min_h_0().child(self.0.clone()))
    }
}

pub(crate) fn frames(shown: &mut VisualTestContext) {
    // Frames past reduced motion's 1 ms folds.
    for _ in 0..3 {
        std::thread::sleep(std::time::Duration::from_millis(2));
        shown.update(|window, _| window.refresh());
        shown.run_until_parked();
    }
}

/// Clicks `selector` once a frame shows it; states arrive late.
#[track_caller]
pub(crate) fn click(shown: &mut VisualTestContext, selector: &'static str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let bounds = loop {
        frames(shown);
        if let Some(bounds) = shown.debug_bounds(selector) {
            break bounds;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "no {selector} in a minute"
        );
    };
    shown.simulate_click(bounds.center(), gpui::Modifiers::none());
    shown.run_until_parked();
}

pub(crate) fn state(app: &gpui::App, docs: &Entity<Docs>, uno: &str) -> Option<String> {
    docs.read(app)
        .active_tab()?
        .view
        .read(app)
        .state(uno)
        .map(str::to_string)
}

#[test]
fn the_toolbar_bolds_centers_and_undoes() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        ely_lok::init(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
        ely_ui::set_document_menus(
            ely_platform::AppId::Doc,
            &ely_ui::commands::FILE,
            Vec::new(),
            cx,
        );
    });
    let id = blank(&mut cx, &docs);
    let window = cx.add_window(|_, _| Host(docs.clone(), None));
    let mut shown = VisualTestContext::from_window(window.into(), &cx);
    frames(&mut shown);
    assert!(
        shown.debug_bounds("doc-bar-undo Nothing to undo").is_some(),
        "Undo says why it is grey"
    );
    assert!(
        shown.debug_bounds("doc-bar-redo Nothing to redo").is_some(),
        "Redo says why it is grey"
    );
    type_into(&mut cx, &docs, "Bold");
    cx.update(|app| docs.update(app, |docs, cx| docs.run_active("edit.select_all", &[], cx)));
    shown.update(|window, app| {
        docs.update(app, |docs, cx| {
            docs.own_window(window, cx);
            let focus = docs
                .tab(id)
                .expect("open")
                .view
                .read(cx)
                .focus_handle()
                .clone();
            window.focus(&focus, cx);
        })
    });
    settle(&cx, |app| {
        state(app, &docs, ".uno:Bold").as_deref() == Some("false")
    });
    click(&mut shown, "doc-bar format.bold");
    settle(&cx, |app| {
        state(app, &docs, ".uno:Bold").as_deref() == Some("true")
    });
    click(&mut shown, "doc-bar paragraph.center");
    settle(&cx, |app| {
        state(app, &docs, ".uno:CenterPara").as_deref() == Some("true")
    });
    click(&mut shown, "doc-bar-undo Undo");
    settle(&cx, |app| {
        state(app, &docs, ".uno:CenterPara").as_deref() == Some("false")
    });
    assert_eq!(
        cx.update(|app| state(app, &docs, ".uno:Bold")).as_deref(),
        Some("true"),
        "one step back"
    );
    click(&mut shown, "doc-bar-redo Redo");
    settle(&cx, |app| {
        state(app, &docs, ".uno:CenterPara").as_deref() == Some("true")
    });
    assert!(
        shown.debug_bounds("doc-bar-style").is_some(),
        "the toolbar shows the paragraph style box"
    );
    settle(&cx, |app| state(app, &docs, ".uno:ControlCodes").is_some());
    let was = cx.update(|app| state(app, &docs, ".uno:ControlCodes").as_deref() == Some("true"));
    let want = if was { "false" } else { "true" };
    click(&mut shown, "doc-bar view.formatting_marks");
    settle(&cx, |app| {
        state(app, &docs, ".uno:ControlCodes").as_deref() == Some(want)
    });
}

/// Its font list is Docs' own, read while Docs draws.
#[test]
fn the_watermark_dialog_draws_over_the_page() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        ely_lok::init(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
        ely_ui::set_document_menus(
            ely_platform::AppId::Doc,
            &ely_ui::commands::FILE,
            Vec::new(),
            cx,
        );
    });
    blank(&mut cx, &docs);
    let window = cx.add_window(|_, _| Host(docs.clone(), None));
    let mut shown = VisualTestContext::from_window(window.into(), &cx);
    shown.update(|window, app| docs.update(app, |docs, cx| docs.ask_watermark(window, cx)));
    let angle = |app: &gpui::App| match &docs.read(app).dialog {
        Some(crate::actions::Dialog::Watermark { angle, .. }) => *angle,
        _ => panic!("the watermark dialog is open"),
    };
    assert_eq!(cx.update(|app| angle(app)), 45, "diagonal at first");
    click(&mut shown, "segment horizontal");
    assert_eq!(cx.update(|app| angle(app)), 0, "the drawn choice works");
}

/// A drawn window on `text`, its page focused.
pub(crate) fn typed(
    cx: &mut TestAppContext,
    dir: &std::path::Path,
    text: &str,
) -> Option<(Entity<Docs>, VisualTestContext)> {
    let docs = docs(cx, dir)?;
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        ely_lok::init(cx);
        crate::docs::bind_keys(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
        ely_ui::set_document_menus(
            ely_platform::AppId::Doc,
            &ely_ui::commands::FILE,
            Vec::new(),
            cx,
        );
    });
    blank(cx, &docs);
    let window = cx.add_window(|_, _| Host(docs.clone(), None));
    let mut shown = VisualTestContext::from_window(window.into(), cx);
    frames(&mut shown);
    type_into(cx, &docs, text);
    shown.update(|window, app| {
        docs.update(app, |docs, cx| {
            docs.own_window(window, cx);
            let view = &docs.active_tab().expect("open").view;
            let focus = view.read(cx).focus_handle().clone();
            window.focus(&focus, cx);
        })
    });
    frames(&mut shown);
    Some((docs, shown))
}

#[test]
fn the_toolbar_sizes_clears_and_indents() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "Title") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let sized = |app: &gpui::App, points: &str| {
        state(app, &docs, ".uno:FontHeight").as_deref() == Some(points)
    };
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.run_active("edit.select_all", &[], cx);
            docs.run_active("format.size", &["20"], cx);
        })
    });
    settle(&cx, |app| sized(app, "20"));
    click(&mut shown, "doc-bar format.grow");
    settle(&cx, |app| sized(app, "22"));
    click(&mut shown, "doc-bar format.shrink");
    settle(&cx, |app| sized(app, "20"));
    click(&mut shown, "doc-bar format.bold");
    settle(&cx, |app| {
        state(app, &docs, ".uno:Bold").as_deref() == Some("true")
    });
    click(&mut shown, "doc-bar format.clear");
    settle(&cx, |app| {
        state(app, &docs, ".uno:Bold").as_deref() == Some("false")
    });
    let margin = |app: &gpui::App| state(app, &docs, ".uno:ElyParaIndent");
    settle(&cx, |app| margin(app).is_some());
    let was = cx.update(|app| margin(app));
    click(&mut shown, "doc-bar paragraph.indent");
    settle(&cx, |app| margin(app) != was);
    click(&mut shown, "doc-bar paragraph.outdent");
    settle(&cx, |app| margin(app) == was);
}

#[test]
fn a_narrow_window_scrolls_to_the_last_tool() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "Title") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let wide = gpui::px(700.);
    shown.simulate_resize(gpui::size(wide, gpui::px(600.)));
    frames(&mut shown);
    let last = "doc-bar view.formatting_marks";
    let at = shown.debug_bounds(last).expect("laid out");
    assert!(at.right() > wide, "the bar is wider than the window");
    let bar = shown.debug_bounds("doc-bar").expect("the bar");
    shown.simulate_event(gpui::ScrollEvent {
        position: bar.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(-4000.), gpui::px(0.))),
        ..Default::default()
    });
    frames(&mut shown);
    let at = shown.debug_bounds(last).expect("laid out");
    assert!(at.right() <= bar.right(), "{at:?} is inside {bar:?}");
    settle(&cx, |app| state(app, &docs, ".uno:ControlCodes").is_some());
    let was = cx.update(|app| docs.read(app).menu_now(app).3);
    click(&mut shown, last);
    settle(&cx, |app| docs.read(app).menu_now(app).3 != was);
}

#[test]
fn chords_and_menus_switch_marks_and_spelling() {
    use ely_gpui_component::secondary;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "Title") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    settle(&cx, |app| {
        state(app, &docs, ".uno:ControlCodes").is_some()
            && state(app, &docs, ".uno:SpellOnline").is_some()
    });
    let shows = |app: &gpui::App| {
        let (_, _, _, marks, spell, ..) = docs.read(app).menu_now(app);
        (marks, spell)
    };
    let (marks, spell) = cx.update(|app| shows(app));
    shown.simulate_keystrokes(secondary!("*"));
    settle(&cx, |app| shows(app) == (!marks, spell));
    shown.dispatch_action(crate::review::ToggleSpellcheck);
    settle(&cx, |app| shows(app) == (!marks, !spell));
    let checked = |app: &gpui::App, key: &str| {
        let label = Docs::text(app, key, &[]);
        crate::docs::menus(docs.read(app).menu_now(app), app)
            .into_iter()
            .flat_map(|menu| menu.items)
            .find_map(|item| match item {
                gpui::MenuItem::Action { name, checked, .. } if name == label => Some(checked),
                _ => None,
            })
    };
    cx.update(|app| {
        assert_eq!(checked(app, "doc.view.formatting_marks"), Some(!marks));
        assert_eq!(checked(app, "doc.review.spell_online"), Some(!spell));
    });
}

#[test]
fn style_chords_stay_on_the_page() {
    use ely_gpui_component::secondary;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "Title") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let style = |app: &gpui::App| state(app, &docs, ".uno:StyleApply");
    for (keys, name) in [
        (secondary!("alt-1"), "Heading 1"),
        (secondary!("alt-2"), "Heading 2"),
        (secondary!("alt-3"), "Heading 3"),
        (secondary!("alt-0"), "Default Paragraph Style"),
    ] {
        shown.simulate_keystrokes(keys);
        settle(&cx, |app| style(app).as_deref() == Some(name));
    }
    shown.simulate_keystrokes(secondary!("f"));
    frames(&mut shown);
    let bound = shown.update(|window, app| {
        let finder = docs.read(app).core.finder.as_ref().expect("finder opens");
        assert!(gpui::Focusable::focus_handle(&finder.query, app).is_focused(window));
        let stack = window.context_stack();
        let keymap = app.key_bindings();
        let keys = [gpui::Keystroke::parse(secondary!("alt-1")).expect("a chord")];
        let (bindings, _) = keymap.borrow().bindings_for_input(&keys, &stack);
        bindings.len()
    });
    assert_eq!(bound, 0, "the find box restyles nothing");
}

#[test]
fn no_second_dialog_opens_over_the_new_style_prompt() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "Title") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let props = cx.update(|app| docs.read(app).props.clone());
    cx.update(|app| props.update(app, |props, _| props.naming = Some("ParagraphStyles")));
    let opened = |app: &gpui::App| docs.read(app).dialog.is_some();
    shown.dispatch_action(crate::status::WordCount);
    shown.dispatch_action(crate::status::GoToPage);
    assert!(!cx.update(|app| opened(app)), "the prompt stays alone");
    shown.dispatch_action(ely_office::FindReplace);
    assert!(cx.update(|app| docs.read(app).core.finder.is_none()));
    cx.update(|app| props.update(app, |props, _| props.naming = None));
    shown.dispatch_action(crate::status::WordCount);
    assert!(
        cx.update(|app| opened(app)),
        "it opens once the prompt goes"
    );
}
