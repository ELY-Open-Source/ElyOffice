use gpui::{
    App, Entity, KeyUpEvent, Keystroke, Menu, Modifiers, TestAppContext, VisualTestContext, point,
    px,
};

use super::tests::{current, document, opened, press, toasted};
use crate::{desk::Desk, view::Mode};

/// Selects `alpha` in the first block, opened.
fn select_alpha(desk: &Entity<Desk>, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds("markdown-block-0").expect("a block");
    let at = point(bounds.left() + px(4.), bounds.top() + px(4.));
    cx.simulate_click(at, Modifiers::none());
    press(
        "home shift-right shift-right shift-right shift-right shift-right",
        cx,
    );
    let selected = document(desk, cx).read_with(cx, |document, cx| document.selected(cx));
    assert_eq!(selected, "alpha");
}

/// Runs `menu`'s row `row` from the title bar.
fn choose(menu: fn(&App) -> Menu, row: usize, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        cx.set_menus(vec![menu(cx)]);
        window.refresh();
    });
    cx.run_until_parked();
    // The menus sit in the title row or below it.
    let menus = cx.debug_bounds("title-menus").expect("the menus");
    cx.simulate_click(
        point(menus.left() + px(12.), menus.center().y),
        Modifiers::none(),
    );
    cx.run_until_parked();
    press(&format!("{} enter", vec!["down"; row].join(" ")), cx);
    let enter = Keystroke::parse("enter").expect("a key");
    cx.simulate_event(KeyUpEvent { keystroke: enter });
    cx.run_until_parked();
}

fn edit_menu(cx: &App) -> Menu {
    let look = crate::look::Look::default();
    crate::keys::menus(&look, cx).remove(0)
}

#[gpui::test]
fn a_menu_formats_the_open_blocks_selection(cx: &mut TestAppContext) {
    let (desk, cx, _files) = opened("alpha beta\n", cx);
    select_alpha(&desk, cx);
    choose(super::format_menu, 1, cx);
    assert_eq!(current(&desk, cx), "**alpha** beta\n");
}

#[gpui::test]
fn a_menu_copies_the_open_blocks_selection(cx: &mut TestAppContext) {
    let (desk, cx, _files) = opened("alpha beta\n", cx);
    select_alpha(&desk, cx);
    // Copy as Markdown, after Copy as Plain Text.
    choose(edit_menu, 2, cx);
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("alpha"));
}

const TABLED: &str = "before\n\n| A |\n| - |\n| 1 |\n\nafter\n";

#[gpui::test]
fn delete_table_from_the_menu_is_one_undo_step(cx: &mut TestAppContext) {
    let (desk, cx, _files) = opened(TABLED, cx);
    desk.update_in(cx, |desk, window, cx| desk.switch(Mode::Source, window, cx));
    let document = document(&desk, cx);
    document.update(cx, |document, cx| document.set_caret(4, 2, cx));
    choose(crate::tools::table_menu, 13, cx);
    assert_eq!(current(&desk, cx), "before\n\nafter\n");
    press("secondary-z", cx);
    assert_eq!(current(&desk, cx), TABLED);
}

#[gpui::test]
fn delete_table_in_an_open_block_keeps_keyboard_undo(cx: &mut TestAppContext) {
    let (desk, cx, _files) = opened(TABLED, cx);
    let bounds = cx.debug_bounds("markdown-block-1").expect("the table");
    let at = point(bounds.left() + px(4.), bounds.top() + px(4.));
    cx.simulate_click(at, Modifiers::none());
    choose(crate::tools::table_menu, 13, cx);
    assert_eq!(current(&desk, cx), "before\n\nafter\n");
    press("secondary-z", cx);
    assert_eq!(current(&desk, cx), TABLED);
}

/// The clipboard after a press on the copy button.
fn copy_all(cx: &mut VisualTestContext) -> Option<String> {
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("before".into()));
    let button = cx.debug_bounds("mark-copy-all").expect("the button");
    let title = cx.debug_bounds("shell-title").expect("the title bar");
    assert!(title.contains(&button.center()), "{button:?} in {title:?}");
    cx.simulate_click(button.center(), Modifiers::none());
    cx.run_until_parked();
    cx.read_from_clipboard().and_then(|item| item.text())
}

#[gpui::test]
fn the_title_bar_copies_the_whole_text_past_a_selection(cx: &mut TestAppContext) {
    let (desk, cx, _files) = opened("alpha **b**\n\nlast\n", cx);
    select_alpha(&desk, cx);
    press("secondary-shift-c", cx);
    let held = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(
        held.as_deref(),
        Some("alpha"),
        "the old key copies the selection"
    );
    assert_eq!(copy_all(cx).as_deref(), Some("alpha **b**\n\nlast\n"));
    assert_eq!(toasted(&desk, "Content copied", cx), 1);
    // Unsaved typing counts; a field's focus changes nothing.
    press("end x", cx);
    press("secondary-f", cx);
    assert_eq!(copy_all(cx).as_deref(), Some("alpha **b**x\n\nlast\n"));
}

#[gpui::test]
fn the_copy_button_comes_with_a_document(cx: &mut TestAppContext) {
    let (data, files) = (
        tempfile::tempdir().expect("data"),
        tempfile::tempdir().expect("files"),
    );
    let path = files.path().join("a.md");
    std::fs::write(&path, "alpha\n").expect("a file");
    let (desk, cx) = crate::desk::tests::start(cx, data.path());
    assert!(
        cx.debug_bounds("mark-copy-all").is_none(),
        "nothing to copy"
    );
    crate::desk::tests::open(&desk, &path, cx);
    assert_eq!(copy_all(cx).as_deref(), Some("alpha\n"));
}

#[gpui::test]
fn finding_covers_no_row_above_the_text(cx: &mut TestAppContext) {
    let (desk, cx, files) = opened("alpha\n", cx);
    for name in ["one.md", "two.md", "three.md", "four.md"] {
        let path = files[1].path().join(name);
        std::fs::write(&path, "alpha\n").expect("a file");
        crate::desk::tests::open(&desk, &path, cx);
    }
    press("secondary-f", cx);
    for width in [1400.0, 480.0] {
        cx.simulate_resize(gpui::size(px(width), px(700.)));
        for _ in 0..4 {
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
        }
        let find = cx.debug_bounds("mark-find-box").expect("the find box");
        let text = cx.debug_bounds("shell-body").expect("the text");
        assert!(
            find.top() >= text.top(),
            "at {width}: {find:?} over {text:?}"
        );
        assert_eq!(copy_all(cx).as_deref(), Some("alpha\n"), "at {width}");
    }
}
