//! Edit and Format menus and presentation shortcuts.

use ely_gpui_component::{forms, secondary};
use ely_office::prelude::*;
use ely_ui::commands;
use gpui::{App, Context, Div, InteractiveElement as _, KeyBinding, Menu, MenuItem, actions};

use crate::deck::Deck;
use crate::menu::Pick;

actions!(
    show,
    [
        EditCut,
        EditCopy,
        EditPaste,
        EditSelectAll,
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
        DecreaseIndent,
        PromoteLevel,
        DemoteLevel,
        GroupObjects,
        UngroupObjects,
        BringToFront,
        BringForward,
        SendBackward,
        SendToBack
    ]
);

/// ElyShow's Edit menu with clipboard, Select All, and Find.
pub fn edit_menu(undo: (bool, bool), cx: &App) -> Menu {
    let label = |key: &str| Deck::text(cx, key, &[]);
    Menu::new(label("menu.edit")).items(ely_office::undo_items(undo, cx).into_iter().chain([
        MenuItem::separator(),
        MenuItem::action(label("office.menu.cut"), EditCut),
        MenuItem::action(label("office.menu.copy"), EditCopy),
        MenuItem::action(label("office.menu.paste"), EditPaste),
        MenuItem::action(label("office.menu.select_all"), EditSelectAll),
        MenuItem::separator(),
        MenuItem::action(label("office.find.open"), ely_office::FindReplace),
    ]))
}

/// ElyShow's Format menu, placed after Insert.
pub fn menu(cx: &App) -> Menu {
    let label = |key: &str| Deck::text(cx, key, &[]);
    Menu::new(label("menu.format")).items([
        MenuItem::action(label("doc.props.bold"), FormatBold),
        MenuItem::action(label("doc.props.italic"), FormatItalic),
        MenuItem::action(label("doc.props.underline"), FormatUnderline),
        MenuItem::action(label("doc.props.strikeout"), FormatStrikeout),
        MenuItem::action(label("doc.props.superscript"), FormatSuperscript),
        MenuItem::action(label("doc.props.subscript"), FormatSubscript),
        MenuItem::separator(),
        MenuItem::action(label("show.format.grow"), GrowFont),
        MenuItem::action(label("show.format.shrink"), ShrinkFont),
        MenuItem::submenu(Menu::new(label("doc.props.case")).items([
            MenuItem::action(label("show.format.case_upper"), CaseUpper),
            MenuItem::action(label("show.format.case_lower"), CaseLower),
            MenuItem::action(label("show.format.case_title"), CaseTitle),
            MenuItem::action(label("show.format.case_sentence"), CaseSentence),
        ])),
        MenuItem::action(label("show.format.clear"), ClearFormatting),
        MenuItem::separator(),
        MenuItem::submenu(Menu::new(label("doc.props.align")).items([
            MenuItem::action(label("doc.props.left"), AlignLeft),
            MenuItem::action(label("doc.props.center"), AlignCenter),
            MenuItem::action(label("doc.props.right"), AlignRight),
            MenuItem::action(label("doc.props.justify"), AlignJustify),
        ])),
        MenuItem::submenu(Menu::new(label("doc.props.line")).items([
            MenuItem::action(label("show.format.spacing_1"), Spacing1),
            MenuItem::action(label("show.format.spacing_15"), Spacing15),
            MenuItem::action(label("show.format.spacing_2"), Spacing2),
        ])),
        MenuItem::submenu(Menu::new(label("doc.props.lists")).items([
            MenuItem::action(label("doc.props.bullets"), ToggleBullets),
            MenuItem::action(label("doc.props.numbering"), ToggleNumbering),
            MenuItem::separator(),
            MenuItem::action(label("show.format.indent"), IncreaseIndent),
            MenuItem::action(label("show.format.outdent"), DecreaseIndent),
            MenuItem::separator(),
            MenuItem::action(label("doc.props.promote"), PromoteLevel),
            MenuItem::action(label("doc.props.demote"), DemoteLevel),
        ])),
        MenuItem::separator(),
        MenuItem::submenu(Menu::new(label("show.object.arrange")).items([
            MenuItem::action(label("show.object.group"), GroupObjects),
            MenuItem::action(label("show.object.ungroup"), UngroupObjects),
            MenuItem::separator(),
            MenuItem::action(label("show.object.front"), BringToFront),
            MenuItem::action(label("show.object.forward"), BringForward),
            MenuItem::action(label("show.object.backward"), SendBackward),
            MenuItem::action(label("show.object.back"), SendToBack),
        ])),
    ])
}

/// Binds PowerPoint-standard slide, find, format, and arrange shortcuts.
pub fn bind_keys(cx: &mut App) {
    let at = Some(commands::CONTEXT);
    // A field, box or dialog keeps these chords to itself.
    let slide = Some(ely_lok::CONTEXT);
    let strip = Some(crate::slides::SLIDES);
    cx.bind_keys([
        KeyBinding::new(secondary!("f"), ely_office::FindReplace, at),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-h", ely_office::FindReplace, at),
    ]);
    let chords = vec![
        KeyBinding::new("ctrl-m", crate::slides::NewSlide, strip),
        KeyBinding::new(secondary!("shift-d"), crate::slides::DuplicateSlide, strip),
        KeyBinding::new(secondary!("b"), FormatBold, slide),
        KeyBinding::new(secondary!("i"), FormatItalic, slide),
        KeyBinding::new(secondary!("u"), FormatUnderline, slide),
        // Every platform reports the shifted sign, without its Shift.
        KeyBinding::new(secondary!(">"), GrowFont, slide),
        KeyBinding::new(secondary!("<"), ShrinkFont, slide),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-space", ClearFormatting, slide),
        KeyBinding::new(secondary!("l"), AlignLeft, slide),
        KeyBinding::new(secondary!("r"), AlignRight, slide),
        KeyBinding::new(secondary!("j"), AlignJustify, slide),
        KeyBinding::new(secondary!("1"), Spacing1, slide),
        KeyBinding::new(secondary!("5"), Spacing15, slide),
        KeyBinding::new(secondary!("2"), Spacing2, slide),
        KeyBinding::new(secondary!("shift-l"), ToggleBullets, slide),
        KeyBinding::new(secondary!("g"), GroupObjects, slide),
        KeyBinding::new(secondary!("shift-g"), UngroupObjects, slide),
    ];
    ely_office::bind_page_keys(chords, cx);
}

macro_rules! run {
    ($root:expr, $cx:expr, $action:ty, $id:literal) => {
        $root.on_action($cx.listener(|deck, _: &$action, _, cx| deck.object_command($id, &[], cx)))
    };
}

/// Binds Edit, Find, Format, and Arrange actions on root.
pub fn bind(root: Div, cx: &mut Context<Deck>) -> Div {
    let root = root.on_action(cx.listener(Deck::on_find));
    let root = ely_office::menu::on_edit::<EditCut, _, _>(
        root,
        forms::Cut,
        |deck: &mut Deck, cx| deck.clipboard(Pick::Cut, cx),
        cx,
    );
    let root = ely_office::menu::on_edit::<EditCopy, _, _>(
        root,
        forms::Copy,
        |deck: &mut Deck, cx| deck.clipboard(Pick::Copy, cx),
        cx,
    );
    let root = ely_office::menu::on_edit::<EditPaste, _, _>(
        root,
        forms::Paste,
        |deck: &mut Deck, cx| deck.clipboard(Pick::Paste, cx),
        cx,
    );
    let root = ely_office::menu::on_edit::<EditSelectAll, _, _>(
        root,
        forms::SelectAll,
        |deck: &mut Deck, cx| deck.run_active("edit.select_all", &[], cx),
        cx,
    );
    let root = run!(root, cx, FormatBold, "format.bold");
    let root = run!(root, cx, FormatItalic, "format.italic");
    let root = run!(root, cx, FormatUnderline, "format.underline");
    let root = run!(root, cx, FormatStrikeout, "format.strikeout");
    let root = run!(root, cx, FormatSuperscript, "format.superscript");
    let root = run!(root, cx, FormatSubscript, "format.subscript");
    let root = run!(root, cx, GrowFont, "format.grow");
    let root = run!(root, cx, ShrinkFont, "format.shrink");
    let root = run!(root, cx, ClearFormatting, "show.clear_format");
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
    let root = run!(root, cx, DecreaseIndent, "paragraph.outdent");
    let root = run!(root, cx, PromoteLevel, "show.promote");
    let root = run!(root, cx, DemoteLevel, "show.demote");
    let root = run!(root, cx, GroupObjects, "object.group");
    let root = run!(root, cx, UngroupObjects, "object.ungroup");
    let root = run!(root, cx, BringToFront, "image.front");
    let root = run!(root, cx, BringForward, "image.forward");
    let root = run!(root, cx, SendBackward, "image.backward");
    run!(root, cx, SendToBack, "image.back")
}

#[cfg(test)]
mod tests {
    use gpui::{MenuItem, TestAppContext};

    fn names(items: &[MenuItem]) -> Vec<String> {
        items
            .iter()
            .filter_map(|item| match item {
                MenuItem::Action { name, .. } => Some(name.to_string()),
                MenuItem::Submenu(menu) => Some(menu.name.to_string()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn edit_and_format_menus_list_expected_items_and_submenus() {
        let cx = TestAppContext::single();
        cx.update(ely_gpui_component::init_for_tests);
        cx.update(|cx| {
            ely_ui::settings::install_defaults(cx);
            ely_ui::i18n::install_as("en-US", cx);

            let edit = super::edit_menu((true, false), cx);
            assert_eq!(edit.name.as_ref(), "Edit");
            let edit_names = names(&edit.items);
            assert_eq!(
                edit_names,
                [
                    "Undo",
                    "Redo",
                    "Cut",
                    "Copy",
                    "Paste",
                    "Select All",
                    "Find and Replace",
                ]
            );

            let format = super::menu(cx);
            assert_eq!(format.name.as_ref(), "Format");
            let top = names(&format.items);
            assert!(top.contains(&"Bold".to_string()));
            assert!(top.contains(&"Superscript".to_string()));
            assert!(top.contains(&"Increase Font Size".to_string()));
            assert!(top.contains(&"Clear Formatting".to_string()));
            assert!(top.contains(&"Case".to_string()));
            assert!(top.contains(&"Alignment".to_string()));
            assert!(top.contains(&"Line Spacing".to_string()));
            assert!(top.contains(&"Lists".to_string()));
            assert!(top.contains(&"Arrange".to_string()));

            let sub = |title: &str| {
                format
                    .items
                    .iter()
                    .find_map(|item| match item {
                        MenuItem::Submenu(menu) if menu.name.as_ref() == title => {
                            Some(names(&menu.items))
                        }
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("missing submenu {title}"))
            };
            assert_eq!(sub("Case").len(), 4);
            assert_eq!(sub("Alignment").len(), 4);
            assert_eq!(sub("Line Spacing").len(), 3);
            assert_eq!(sub("Lists").len(), 6);
            assert_eq!(sub("Arrange").len(), 6);
        });
    }
}
