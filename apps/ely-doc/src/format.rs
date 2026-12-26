//! The Format menu and Word-standard formatting shortcuts.

use ely_gpui_component::secondary;
use ely_ui::commands;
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

/// ElyDoc's Format menu, after Insert.
pub fn menu(cx: &App) -> Menu {
    let label = |key: &str| Docs::text(cx, key, &[]);
    Menu::new(label("menu.format")).items([
        MenuItem::action(label("doc.props.bold"), FormatBold),
        MenuItem::action(label("doc.props.italic"), FormatItalic),
        MenuItem::action(label("doc.props.underline"), FormatUnderline),
        MenuItem::action(label("doc.props.strikeout"), FormatStrikeout),
        MenuItem::action(label("doc.props.superscript"), FormatSuperscript),
        MenuItem::action(label("doc.props.subscript"), FormatSubscript),
        MenuItem::separator(),
        MenuItem::action(label("doc.format.grow"), GrowFont),
        MenuItem::action(label("doc.format.shrink"), ShrinkFont),
        MenuItem::submenu(Menu::new(label("doc.props.case")).items([
            MenuItem::action(label("doc.format.case_upper"), CaseUpper),
            MenuItem::action(label("doc.format.case_lower"), CaseLower),
            MenuItem::action(label("doc.format.case_title"), CaseTitle),
            MenuItem::action(label("doc.format.case_sentence"), CaseSentence),
        ])),
        MenuItem::action(label("doc.format.clear"), ClearFormatting),
        MenuItem::separator(),
        MenuItem::submenu(Menu::new(label("doc.props.align")).items([
            MenuItem::action(label("doc.props.left"), AlignLeft),
            MenuItem::action(label("doc.props.center"), AlignCenter),
            MenuItem::action(label("doc.props.right"), AlignRight),
            MenuItem::action(label("doc.props.justify"), AlignJustify),
        ])),
        MenuItem::submenu(Menu::new(label("doc.props.line")).items([
            MenuItem::action(label("doc.format.spacing_1"), Spacing1),
            MenuItem::action(label("doc.format.spacing_15"), Spacing15),
            MenuItem::action(label("doc.format.spacing_2"), Spacing2),
        ])),
        MenuItem::submenu(Menu::new(label("doc.props.lists")).items([
            MenuItem::action(label("doc.props.bullets"), ToggleBullets),
            MenuItem::action(label("doc.props.numbering"), ToggleNumbering),
            MenuItem::separator(),
            MenuItem::action(label("doc.format.indent"), IncreaseIndent),
            MenuItem::action(label("doc.format.outdent"), DecreaseIndent),
        ])),
    ])
}

/// Binds Word-standard text and paragraph formatting shortcuts.
pub fn bind_keys(cx: &mut App) {
    let at = Some(commands::CONTEXT);
    cx.bind_keys([
        KeyBinding::new(secondary!("b"), FormatBold, at),
        KeyBinding::new(secondary!("i"), FormatItalic, at),
        KeyBinding::new(secondary!("u"), FormatUnderline, at),
        KeyBinding::new(secondary!("shift-."), GrowFont, at),
        KeyBinding::new(secondary!("shift-,"), ShrinkFont, at),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-space", ClearFormatting, at),
        KeyBinding::new(secondary!("l"), AlignLeft, at),
        KeyBinding::new(secondary!("r"), AlignRight, at),
        KeyBinding::new(secondary!("j"), AlignJustify, at),
        KeyBinding::new(secondary!("1"), Spacing1, at),
        KeyBinding::new(secondary!("5"), Spacing15, at),
        KeyBinding::new(secondary!("2"), Spacing2, at),
        KeyBinding::new(secondary!("shift-l"), ToggleBullets, at),
    ]);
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
    use ely_office::prelude::*;

    #[test]
    fn format_menu_and_shortcuts_parse_cleanly() {
        let cx = gpui::TestAppContext::single();
        cx.update(ely_gpui_component::init_for_tests);
        cx.update(|cx| {
            ely_ui::settings::install_defaults(cx);
            ely_ui::i18n::install_as("en-US", cx);
            super::bind_keys(cx);
            let menu = super::menu(cx);
            assert_eq!(menu.name, "Format");
            let submenus: Vec<_> = menu
                .items
                .iter()
                .filter_map(|item| match item {
                    gpui::MenuItem::Submenu(sub) => Some(sub.name.to_string()),
                    _ => None,
                })
                .collect();
            assert_eq!(submenus, ["Case", "Alignment", "Line Spacing", "Lists"]);
        });
    }

    #[test]
    fn format_actions_apply_and_round_trip_through_docx() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = gpui::TestAppContext::single();
        let Some(docs) = crate::tests::docs(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let id = crate::tests::blank(&mut cx, &docs);
        crate::tests::type_into(&mut cx, &docs, "hello format");
        cx.update(|app| {
            docs.update(app, |docs, cx| {
                docs.run_active("edit.select_all", &[], cx);
                docs.run_active("format.bold", &[], cx);
                docs.run_active("format.case_upper", &[], cx);
                docs.run_active("paragraph.center", &[], cx);
                docs.run_active("paragraph.spacing_2", &[], cx);
                docs.run_active("list.bullets", &[], cx);
            })
        });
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
