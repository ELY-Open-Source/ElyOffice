//! The Format menu and Word-standard formatting shortcuts.

use ely_gpui_component::secondary;
use gpui::{App, Context, Div, InteractiveElement as _, KeyBinding, Menu, MenuItem, actions};

use crate::docs::Docs;

actions!(
    doc,
    [
        FormatBold,
        FormatItalic,
        FormatUnderline,
        FormatStrikeout,
        FormatSuperscript,
        FormatSubscript,
        GrowFont,
        ShrinkFont,
        ClearFormatting,
        CaseUpper,
        CaseLower,
        CaseTitle,
        CaseSentence,
        AlignLeft,
        AlignCenter,
        AlignRight,
        AlignJustify,
        Spacing1,
        Spacing15,
        Spacing2,
        ToggleBullets,
        ToggleNumbering,
        IncreaseIndent,
        DecreaseIndent
    ]
);

/// ElyDoc's Format menu; its items need `pages`.
pub fn menu(pages: bool, cx: &App) -> Menu {
    let label = |key: &str| Docs::text(cx, key, &[]);
    Menu::new(label("menu.format")).items([
        MenuItem::action(label("doc.props.bold"), FormatBold).disabled(!pages),
        MenuItem::action(label("doc.props.italic"), FormatItalic).disabled(!pages),
        MenuItem::action(label("doc.props.underline"), FormatUnderline).disabled(!pages),
        MenuItem::action(label("doc.props.strikeout"), FormatStrikeout).disabled(!pages),
        MenuItem::action(label("doc.props.superscript"), FormatSuperscript).disabled(!pages),
        MenuItem::action(label("doc.props.subscript"), FormatSubscript).disabled(!pages),
        MenuItem::separator(),
        MenuItem::action(label("doc.bar.grow"), GrowFont).disabled(!pages),
        MenuItem::action(label("doc.bar.shrink"), ShrinkFont).disabled(!pages),
        MenuItem::submenu(Menu::new(label("doc.props.case")).items([
            MenuItem::action(label("doc.format.case_upper"), CaseUpper).disabled(!pages),
            MenuItem::action(label("doc.format.case_lower"), CaseLower).disabled(!pages),
            MenuItem::action(label("doc.format.case_title"), CaseTitle).disabled(!pages),
            MenuItem::action(label("doc.format.case_sentence"), CaseSentence).disabled(!pages),
        ])),
        MenuItem::action(label("doc.bar.clear"), ClearFormatting).disabled(!pages),
        MenuItem::separator(),
        MenuItem::submenu(Menu::new(label("doc.props.align")).items([
            MenuItem::action(label("doc.props.left"), AlignLeft).disabled(!pages),
            MenuItem::action(label("doc.props.center"), AlignCenter).disabled(!pages),
            MenuItem::action(label("doc.props.right"), AlignRight).disabled(!pages),
            MenuItem::action(label("doc.props.justify"), AlignJustify).disabled(!pages),
        ])),
        MenuItem::submenu(Menu::new(label("doc.props.line")).items([
            MenuItem::action(label("doc.format.spacing_1"), Spacing1).disabled(!pages),
            MenuItem::action(label("doc.format.spacing_15"), Spacing15).disabled(!pages),
            MenuItem::action(label("doc.format.spacing_2"), Spacing2).disabled(!pages),
        ])),
        MenuItem::submenu(Menu::new(label("doc.props.lists")).items([
            MenuItem::action(label("doc.props.bullets"), ToggleBullets).disabled(!pages),
            MenuItem::action(label("doc.props.numbering"), ToggleNumbering).disabled(!pages),
            MenuItem::separator(),
            MenuItem::action(label("doc.bar.indent"), IncreaseIndent).disabled(!pages),
            MenuItem::action(label("doc.bar.outdent"), DecreaseIndent).disabled(!pages),
        ])),
    ])
}

/// Binds Word-standard text and paragraph formatting shortcuts.
pub fn bind_keys(cx: &mut App) {
    // A field, box or dialog keeps these chords to itself.
    let page = Some(ely_lok::CONTEXT);
    let chords = vec![
        KeyBinding::new(secondary!("b"), FormatBold, page),
        KeyBinding::new(secondary!("i"), FormatItalic, page),
        KeyBinding::new(secondary!("u"), FormatUnderline, page),
        // Every platform reports the shifted sign, without its Shift.
        KeyBinding::new(secondary!(">"), GrowFont, page),
        KeyBinding::new(secondary!("<"), ShrinkFont, page),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-space", ClearFormatting, page),
        KeyBinding::new(secondary!("l"), AlignLeft, page),
        KeyBinding::new(secondary!("r"), AlignRight, page),
        KeyBinding::new(secondary!("j"), AlignJustify, page),
        KeyBinding::new(secondary!("1"), Spacing1, page),
        KeyBinding::new(secondary!("5"), Spacing15, page),
        KeyBinding::new(secondary!("2"), Spacing2, page),
        KeyBinding::new(secondary!("shift-l"), ToggleBullets, page),
    ];
    ely_office::bind_page_keys(chords, cx);
}

macro_rules! run {
    ($root:expr, $cx:expr, $action:ty, $id:literal) => {
        $root.on_action($cx.listener(|docs, _: &$action, _, cx| docs.run_active($id, &[], cx)))
    };
}

/// Binds the Format menu actions on the window root.
pub fn bind(root: Div, cx: &mut Context<Docs>) -> Div {
    let root = run!(root, cx, FormatBold, "format.bold");
    let root = run!(root, cx, FormatItalic, "format.italic");
    let root = run!(root, cx, FormatUnderline, "format.underline");
    let root = run!(root, cx, FormatStrikeout, "format.strikeout");
    let root = run!(root, cx, FormatSuperscript, "format.superscript");
    let root = run!(root, cx, FormatSubscript, "format.subscript");
    let root = run!(root, cx, GrowFont, "format.grow");
    let root = run!(root, cx, ShrinkFont, "format.shrink");
    let root = run!(root, cx, ClearFormatting, "format.clear");
    let root = run!(root, cx, CaseUpper, "format.case_upper");
    let root = run!(root, cx, CaseLower, "format.case_lower");
    let root = run!(root, cx, CaseTitle, "format.case_title");
    let root = run!(root, cx, CaseSentence, "format.case_sentence");
    let root = run!(root, cx, AlignLeft, "paragraph.left");
    let root = run!(root, cx, AlignCenter, "paragraph.center");
    let root = run!(root, cx, AlignRight, "paragraph.right");
    let root = run!(root, cx, AlignJustify, "paragraph.justify");
    let root = run!(root, cx, Spacing1, "paragraph.spacing_1");
    let root = run!(root, cx, Spacing15, "paragraph.spacing_15");
    let root = run!(root, cx, Spacing2, "paragraph.spacing_2");
    let root = run!(root, cx, ToggleBullets, "list.bullets");
    let root = run!(root, cx, ToggleNumbering, "list.numbering");
    let root = run!(root, cx, IncreaseIndent, "paragraph.indent");
    run!(root, cx, DecreaseIndent, "paragraph.outdent")
}

#[cfg(test)]
mod tests {
    use ely_gpui_component::secondary;
    use ely_office::prelude::*;

    use super::*;
    use crate::{
        props::bar_tests::{frames, state, typed},
        tests::settle,
    };

    /// Every item's name and whether it is grey, submenus too.
    fn items(menu: gpui::Menu) -> Vec<(String, bool)> {
        menu.items
            .into_iter()
            .flat_map(|item| match item {
                MenuItem::Submenu(sub) => items(sub),
                MenuItem::Action { name, disabled, .. } => vec![(name.to_string(), disabled)],
                _ => Vec::new(),
            })
            .collect()
    }

    #[test]
    fn the_format_menu_greys_without_pages() {
        let cx = gpui::TestAppContext::single();
        cx.update(ely_gpui_component::init_for_tests);
        cx.update(|cx| {
            ely_ui::settings::install_defaults(cx);
            ely_ui::i18n::install_as("en-US", cx);
            for pages in [true, false] {
                let items = items(menu(pages, cx));
                assert_eq!(items.len(), 24, "{items:?}");
                assert!(items.iter().all(|(_, grey)| *grey != pages), "{items:?}");
            }
        });
    }

    /// Every chord that acts on the page alone.
    const OFF_PAGE: &[&str] = &[
        secondary!("b"),
        secondary!("i"),
        secondary!("u"),
        secondary!(">"),
        secondary!("<"),
        #[cfg(not(target_os = "macos"))]
        "ctrl-space",
        secondary!("l"),
        secondary!("r"),
        secondary!("j"),
        secondary!("1"),
        secondary!("5"),
        secondary!("2"),
        secondary!("shift-l"),
        secondary!("shift-space"),
        secondary!("enter"),
        secondary!("shift-enter"),
        "f9",
        "alt-shift-up",
        "alt-shift-down",
        secondary!("k"),
        secondary!("shift-e"),
        secondary!("alt-m"),
        #[cfg(target_os = "macos")]
        "cmd-alt-e",
        #[cfg(not(target_os = "macos"))]
        "ctrl-alt-d",
        #[cfg(not(target_os = "macos"))]
        "ctrl-alt-f",
    ];

    #[test]
    fn format_chords_change_the_page_alone() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = gpui::TestAppContext::single();
        let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "Styled") else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        shown.update(|_, app| bind_keys(app));
        cx.update(|app| {
            docs.update(app, |docs, cx| {
                docs.run_active("edit.select_all", &[], cx);
                docs.run_active("format.size", &["20"], cx);
            })
        });
        let is =
            |app: &App, uno: &str, value: &str| state(app, &docs, uno).as_deref() == Some(value);
        settle(&cx, |app| is(app, ".uno:FontHeight", "20"));
        shown.simulate_keystrokes(secondary!(">"));
        settle(&cx, |app| is(app, ".uno:FontHeight", "22"));
        shown.simulate_keystrokes(secondary!("<"));
        settle(&cx, |app| is(app, ".uno:FontHeight", "20"));
        for (keys, command) in [
            (secondary!("b"), "format.bold"),
            (secondary!("i"), "format.italic"),
            (secondary!("u"), "format.underline"),
            (secondary!("r"), "paragraph.right"),
            (secondary!("j"), "paragraph.justify"),
            (secondary!("l"), "paragraph.left"),
            (secondary!("2"), "paragraph.spacing_2"),
            (secondary!("5"), "paragraph.spacing_15"),
            (secondary!("1"), "paragraph.spacing_1"),
            (secondary!("shift-l"), "list.bullets"),
        ] {
            let uno = ely_lok::commands::find(command).expect("a command").uno;
            shown.simulate_keystrokes(keys);
            settle(&cx, |app| is(app, uno, "true"));
        }
        #[cfg(not(target_os = "macos"))]
        {
            shown.simulate_keystrokes("ctrl-space");
            settle(&cx, |app| is(app, ".uno:Bold", "false"));
        }

        shown.simulate_keystrokes(secondary!("f"));
        frames(&mut shown);
        let bound = shown.update(|window, app| {
            let finder = docs.read(app).core.finder.as_ref().expect("finder opens");
            assert!(gpui::Focusable::focus_handle(&finder.query, app).is_focused(window));
            let stack = window.context_stack();
            let keymap = app.key_bindings();
            let taken = |keys: &'static str| {
                let keys = [gpui::Keystroke::parse(keys).expect("a chord")];
                let (bindings, _) = keymap.borrow().bindings_for_input(&keys, &stack);
                bindings
                    .iter()
                    .any(|binding| binding.action().name().starts_with("doc::"))
            };
            let pressed = OFF_PAGE.iter().map(|&keys| (keys, taken(keys)));
            pressed.collect::<Vec<_>>()
        });
        for (keys, taken) in bound {
            assert!(!taken, "{keys} would change the page behind the box");
        }
        let edits = |app: &gpui::App| {
            let docs = docs.read(app);
            docs.active_tab().expect("open").view.read(app).edited()
        };
        crate::tests::settled(&cx, &docs);
        let before = cx.update(|app| edits(app));
        for &keys in OFF_PAGE {
            shown.simulate_keystrokes(keys);
            // macOS runs a menu's chord nobody took.
            let left = shown.update(|window, app| {
                let key = gpui::Keystroke::parse(keys).expect("a chord");
                let (bindings, _) = app
                    .key_bindings()
                    .borrow()
                    .bindings_for_input(&[key], &window.context_stack());
                bindings.is_empty()
            });
            assert!(!left, "{keys} is left to the menu bar");
        }
        crate::tests::settled(&cx, &docs);
        assert_eq!(cx.update(|app| edits(app)), before, "the page is as it was");
    }

    #[test]
    fn format_actions_apply_and_round_trip_through_docx() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = gpui::TestAppContext::single();
        let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "hello format") else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let id = cx.update(|app| docs.read(app).active_tab().expect("open").id);
        cx.update(|app| docs.update(app, |docs, cx| docs.run_active("edit.select_all", &[], cx)));
        shown.dispatch_action(FormatBold);
        shown.dispatch_action(CaseUpper);
        shown.dispatch_action(AlignCenter);
        shown.dispatch_action(Spacing2);
        shown.dispatch_action(ToggleBullets);
        crate::tests::settled(&cx, &docs);
        let path = dir.path().join("formatted.docx");
        crate::tests::with_window(&mut cx, &docs, |docs, window, cx| {
            docs.write_as(id, path.clone(), None, window, cx);
        });
        crate::tests::written(&cx, &path, None);
        let flat = crate::tests::text_of(&mut cx, &docs, &path);
        assert!(flat.contains("HELLO FORMAT"), "uppercase applied");
        assert!(flat.contains("fo:font-weight=\"bold\""), "bold applied");
        assert!(flat.contains("fo:text-align=\"center\""), "center applied");
        assert!(flat.contains("fo:line-height=\"200%\""), "double spacing");
        assert!(flat.contains("<text:list "), "bullet list applied");
    }
}
