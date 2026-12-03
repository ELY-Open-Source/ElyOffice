//! The View menu: freeze, split, formulas, gridlines, headers.

use ely_office::prelude::*;
use gpui::{App, Context, Div, InteractiveElement as _, Menu, MenuItem, actions};

use crate::book::Book;
use crate::cells::Freeze;

actions!(
    table,
    [
        FreezeTopRow,
        FreezeFirstColumn,
        SplitWindow,
        ToggleFormulas,
        ToggleGridlines,
        ToggleHeaders
    ]
);

/// View menu items: zoom, panel, freeze, split, sheet toggles.
pub fn menu(cx: &App) -> Menu {
    let label = |key: &str| Book::text(cx, key, &[]);
    Menu::new(ely_ui::i18n::text(cx, "menu.view", &[])).items(
        ely_office::zoom_items(false, cx).into_iter().chain([
            MenuItem::separator(),
            ely_ui::commands::right_panel_item(cx),
            MenuItem::separator(),
            MenuItem::action(label("table.cells.freeze"), Freeze),
            MenuItem::action(label("table.view.freeze_row"), FreezeTopRow),
            MenuItem::action(label("table.view.freeze_col"), FreezeFirstColumn),
            MenuItem::action(label("table.view.split"), SplitWindow),
            MenuItem::separator(),
            MenuItem::action(label("table.view.formulas"), ToggleFormulas),
            MenuItem::action(label("table.view.gridlines"), ToggleGridlines),
            MenuItem::action(label("table.view.headers"), ToggleHeaders),
        ]),
    )
}

pub fn bind(root: Div, cx: &mut Context<Book>) -> Div {
    root.on_action(cx.listener(|book, _: &FreezeTopRow, _, cx| book.run_active("view.freeze_row", &[], cx)))
        .on_action(cx.listener(|book, _: &FreezeFirstColumn, _, cx| book.run_active("view.freeze_col", &[], cx)))
        .on_action(cx.listener(|book, _: &SplitWindow, _, cx| book.run_active("view.split", &[], cx)))
        .on_action(cx.listener(|book, _: &ToggleFormulas, _, cx| book.run_active("view.formulas", &[], cx)))
        .on_action(cx.listener(|book, _: &ToggleGridlines, _, cx| book.run_active("view.gridlines", &[], cx)))
        .on_action(cx.listener(|book, _: &ToggleHeaders, _, cx| {
            book.headers = !book.headers;
            cx.notify();
        }))
}

#[cfg(test)]
mod tests {
    use ely_gpui_component::theme::Theme;
    use ely_office::prelude::*;
    use gpui::TestAppContext;

    use crate::output::{Format, Scope};
    use crate::tests::{book, drawn, settle, update};

    #[test]
    fn view_toggles_and_selection_pdf_export_work() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some((_, book)) = book(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        update(&mut cx, &book, |book, cx| book.new_blank(cx));
        settle(&cx, |app| {
            book.read(app)
                .active_tab()
                .is_some_and(|tab| tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty())
        });
        update(&mut cx, &book, |book, cx| {
            book.run_active("cell.goto", &["A1"], cx);
            book.run_active("cell.enter", &["Header"], cx);
            book.run_active("cell.goto", &["A2"], cx);
            book.run_active("cell.enter", &["=1+2"], cx);
            book.run_active("view.freeze_row", &[], cx);
            book.run_active("view.formulas", &[], cx);
            book.run_active("view.gridlines", &[], cx);
            book.run_active("view.split", &[], cx);
        });
        settle(&cx, |app| {
            book.read(app)
                .active_tab()
                .is_some_and(|tab| tab.view.read(app).settled())
        });
        // Toggle headers hides and restores the header strip.
        let mut shown = drawn(&mut cx, &book);
        shown.update(|window, app| {
            Theme::update(app, |theme| theme.reduced_motion = true);
            book.update(app, |book, cx| book.own_window(window, cx));
        });
        for _ in 0..3 {
            shown.update(|window, _| window.refresh());
            shown.run_until_parked();
        }
        assert!(shown.debug_bounds("table-headers").is_some());
        update(&mut cx, &book, |book, cx| {
            book.headers = false;
            cx.notify();
        });
        for _ in 0..3 {
            shown.update(|window, _| window.refresh());
            shown.run_until_parked();
        }
        assert!(shown.debug_bounds("table-headers").is_none());
        // Export PDF for selection only writes a valid PDF file.
        let tab = cx.update(|app| book.read(app).core.tabs[0].id);
        let out = dir.path().join("selection.pdf");
        update(&mut cx, &book, |book, cx| {
            book.run_active("cell.goto", &["A1:A2"], cx);
            book.export_to(tab, (0, "Sheet1".into()), out.clone(), Format::Pdf, Scope::Selection, cx);
        });
        settle(&cx, |_| out.exists() && std::fs::metadata(&out).is_ok_and(|m| m.len() > 100));
        let bytes = std::fs::read(&out).expect("pdf bytes");
        assert!(bytes.starts_with(b"%PDF-"), "expected PDF header");
    }
}
