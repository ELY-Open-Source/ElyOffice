//! The View menu: freeze, split, formulas, gridlines, headers.

use ely_gpui_component::theme::ActiveTheme as _;
use ely_office::prelude::*;
use gpui::{
    AnyElement, App, Context, Div, Entity, InteractiveElement as _, IntoElement as _, Menu,
    MenuItem, Styled as _, actions, div, px,
};

use crate::book::Book;
use crate::cells::Freeze;

actions!(
    table,
    [
        FreezeTopRow,
        FreezeFirstColumn,
        ToggleSplit,
        ToggleFormulas,
        ToggleGridlines,
        ToggleHeaders
    ]
);

/// View menu items: zoom, panel, freeze, sheet toggles.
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
            MenuItem::action(label("table.view.split"), ToggleSplit),
            MenuItem::separator(),
            MenuItem::action(label("table.view.formulas"), ToggleFormulas),
            MenuItem::action(label("table.view.gridlines"), ToggleGridlines),
            MenuItem::action(label("table.view.headers"), ToggleHeaders),
        ]),
    )
}

pub fn bind(root: Div, cx: &mut Context<Book>) -> Div {
    root.on_action(
        cx.listener(|book, _: &FreezeTopRow, _, cx| book.run_active("view.freeze_row", &[], cx)),
    )
    .on_action(
        cx.listener(|book, _: &FreezeFirstColumn, _, cx| {
            book.run_active("view.freeze_col", &[], cx)
        }),
    )
    .on_action(cx.listener(|book, _: &ToggleSplit, _, cx| book.toggle_split(cx)))
    .on_action(
        cx.listener(|book, _: &ToggleFormulas, _, cx| book.run_active("view.formulas", &[], cx)),
    )
    .on_action(
        cx.listener(|book, _: &ToggleGridlines, _, cx| book.run_active("view.gridlines", &[], cx)),
    )
    .on_action(cx.listener(|book, _: &ToggleHeaders, _, cx| book.toggle_headers(cx)))
}

/// The split's dividers over the sheet.
pub fn split_bars(view: &Entity<ely_lok::LokView>, cx: &App) -> Vec<AnyElement> {
    let read = view.read(cx);
    let Some((x, y)) = read.split() else {
        return Vec::new();
    };
    // A mirrored sheet's first panes sit on the right.
    let x = match (read.mirrored(), x > 0.0) {
        (true, true) => read.viewport().0 - x,
        _ => x,
    };
    let color = cx.theme().colors.border;
    let bar = |id: &'static str| {
        div()
            .id(id)
            .debug_selector(move || id.into())
            .absolute()
            .bg(color)
    };
    let mut bars = Vec::new();
    if x > 0.0 {
        bars.push(
            bar("table-split-x")
                .top_0()
                .bottom_0()
                .left(px(x - 1.0))
                .w(px(2.0))
                .into_any_element(),
        );
    }
    if y > 0.0 {
        bars.push(
            bar("table-split-y")
                .left_0()
                .right_0()
                .top(px(y - 1.0))
                .h(px(2.0))
                .into_any_element(),
        );
    }
    bars
}

impl Book {
    /// Splits at the cursor or ends the split; unfreezes first.
    pub(crate) fn toggle_split(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else {
            return self.warn_key("command.blocked.no_document", cx);
        };
        let view = tab.view.clone();
        if view.read(cx).split().is_none() && view.read(cx).frozen() != (0, 0) {
            self.run_active("view.freeze", &[], cx);
        }
        view.update(cx, |view, cx| view.toggle_split(cx));
    }

    /// Hides or shows this workbook's row and column headers.
    pub(crate) fn toggle_headers(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return;
        };
        if let Some(tab) = self.tab_mut(id) {
            tab.extra.bare = !tab.extra.bare;
            log::info!("table: tab {id} headers hidden {}", tab.extra.bare);
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use ely_gpui_component::theme::Theme;
    use ely_office::prelude::*;
    use gpui::TestAppContext;

    use crate::output::{Format, Scope};
    use crate::tests::{book, drawn, settle, update};

    /// A PDF's page count.
    fn pages(path: &std::path::Path) -> usize {
        let bytes = std::fs::read(path).expect("pdf bytes");
        assert!(bytes.starts_with(b"%PDF-"), "a PDF");
        let text = String::from_utf8_lossy(&bytes);
        text.matches("/Type/Page").count() + text.matches("/Type /Page").count()
            - text.matches("/Type/Pages").count()
            - text.matches("/Type /Pages").count()
    }

    #[test]
    fn view_toggles_and_selection_pdf_export_work() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some((_, book)) = book(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let settled = |cx: &TestAppContext| {
            settle(cx, |app| {
                book.read(app).active_tab().is_some_and(|tab| {
                    tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty()
                })
            })
        };
        update(&mut cx, &book, |book, cx| book.new_blank(cx));
        settled(&cx);
        update(&mut cx, &book, |book, cx| {
            book.run_active("cell.goto", &["A1"], cx);
            book.run_active("cell.enter", &["Header"], cx);
            book.run_active("cell.goto", &["A300"], cx);
            book.run_active("cell.enter", &["far"], cx);
            book.run_active("cell.goto", &["A2"], cx);
            book.run_active("view.freeze_row", &[], cx);
        });
        // Row 1 holds: the kernel reports the frozen row.
        settle(&cx, |app| {
            let state = book.read(app).active_tab().and_then(|tab| {
                tab.view
                    .read(app)
                    .state(".uno:FreezePanesRow")
                    .map(str::to_string)
            });
            state
                .as_deref()
                .and_then(|state| state.split('/').next())
                .map(str::trim)
                == Some("1")
        });
        // Selected Area writes fewer pages than the workbook.
        let tab = cx.update(|app| book.read(app).core.tabs[0].id);
        let (whole, part) = (dir.path().join("whole.pdf"), dir.path().join("part.pdf"));
        update(&mut cx, &book, |book, cx| {
            book.export_to(
                tab,
                (0, "Sheet1".into()),
                whole.clone(),
                Format::Pdf,
                Scope::Whole,
                cx,
            );
            book.run_active("cell.goto", &["A1:A2"], cx);
            book.export_to(
                tab,
                (0, "Sheet1".into()),
                part.clone(),
                Format::Pdf,
                Scope::Selection,
                cx,
            );
        });
        settle(&cx, |_| {
            [&whole, &part]
                .iter()
                .all(|path| std::fs::metadata(path).is_ok_and(|m| m.len() > 100))
        });
        settled(&cx);
        let (all, some) = (pages(&whole), pages(&part));
        assert!(all > 1 && some == 1, "whole {all} pages, selection {some}");
        // Headers hide per workbook: a new one still shows them.
        let mut shown = drawn(&mut cx, &book);
        shown.update(|window, app| {
            Theme::update(app, |theme| theme.reduced_motion = true);
            book.update(app, |book, cx| book.own_window(window, cx));
        });
        let redraw = |shown: &mut gpui::VisualTestContext| {
            for _ in 0..3 {
                shown.update(|window, _| window.refresh());
                shown.run_until_parked();
            }
        };
        redraw(&mut shown);
        assert!(shown.debug_bounds("table-headers").is_some());
        update(&mut cx, &book, |book, cx| book.toggle_headers(cx));
        redraw(&mut shown);
        assert!(shown.debug_bounds("table-headers").is_none(), "hidden here");
        update(&mut cx, &book, |book, cx| book.new_blank(cx));
        settle(&cx, |app| book.read(app).core.tabs.len() == 2);
        settled(&cx);
        redraw(&mut shown);
        assert!(
            shown.debug_bounds("table-headers").is_some(),
            "the new workbook shows them"
        );
    }

    #[test]
    fn formulas_and_gridlines_follow_the_sheet_and_workbook() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some((_, book)) = book(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let settled = |cx: &TestAppContext| {
            settle(cx, |app| {
                book.read(app).active_tab().is_some_and(|tab| {
                    tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty()
                })
            })
        };
        // Formulas shown and gridlines, as the kernel reports them.
        let shows = |cx: &TestAppContext, formulas: &str, grid: &str| {
            settle(cx, |app| {
                let Some(tab) = book.read(app).active_tab() else {
                    return false;
                };
                let view = tab.view.read(app);
                view.state(".uno:ToggleFormula") == Some(formulas)
                    && view.state(".uno:ToggleSheetGrid") == Some(grid)
            })
        };
        update(&mut cx, &book, |book, cx| book.new_blank(cx));
        settled(&cx);
        update(&mut cx, &book, |book, cx| {
            book.run_active("sheet.insert", &["Other", "2"], cx)
        });
        settle(&cx, |app| {
            book.read(app)
                .active_tab()
                .is_some_and(|tab| tab.extra.sheets.list.len() == 2)
        });
        update(&mut cx, &book, |book, cx| book.show_sheet(0, cx));
        shows(&cx, "false", "true");
        update(&mut cx, &book, |book, cx| {
            book.run_active("view.formulas", &[], cx);
            book.run_active("view.gridlines", &[], cx);
        });
        shows(&cx, "true", "false");
        // Formulas hold for the view; gridlines are the sheet's own.
        update(&mut cx, &book, |book, cx| book.show_sheet(1, cx));
        shows(&cx, "true", "true");
        update(&mut cx, &book, |book, cx| book.show_sheet(0, cx));
        shows(&cx, "true", "false");
        // Another workbook starts with neither.
        update(&mut cx, &book, |book, cx| book.new_blank(cx));
        settle(&cx, |app| book.read(app).core.tabs.len() == 2);
        settled(&cx);
        shows(&cx, "false", "true");
    }

    #[test]
    fn split_window_splits_at_the_cursor_and_ends_a_freeze() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some((_, book)) = book(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let read = |cx: &TestAppContext, pick: fn(&ely_lok::LokView) -> bool| {
            cx.update(|app| {
                book.read(app)
                    .active_tab()
                    .is_some_and(|tab| pick(tab.view.read(app)))
            })
        };
        update(&mut cx, &book, |book, cx| book.new_blank(cx));
        settle(&cx, |app| {
            book.read(app)
                .active_tab()
                .is_some_and(|tab| tab.view.read(app).settled())
        });
        let mut shown = drawn(&mut cx, &book);
        shown.update(|window, app| book.update(app, |book, cx| book.own_window(window, cx)));
        for _ in 0..3 {
            shown.update(|window, _| window.refresh());
            shown.run_until_parked();
        }
        assert!(
            read(&cx, |view| view.viewport().0 > 0.0),
            "the sheet is drawn"
        );
        update(&mut cx, &book, |book, cx| {
            book.run_active("cell.goto", &["C5"], cx);
            book.run_active("view.freeze", &[], cx);
        });
        settle(&cx, |app| {
            book.read(app)
                .active_tab()
                .is_some_and(|tab| tab.view.read(app).frozen() != (0, 0))
        });
        update(&mut cx, &book, |book, cx| book.toggle_split(cx));
        settle(&cx, |app| {
            book.read(app)
                .active_tab()
                .is_some_and(|tab| tab.view.read(app).frozen() == (0, 0))
        });
        assert!(
            read(&cx, |view| view
                .split()
                .is_some_and(|(x, y)| x > 0.0 && y > 0.0)),
            "split at C5, the freeze ended"
        );
        for _ in 0..3 {
            shown.update(|window, _| window.refresh());
            shown.run_until_parked();
        }
        assert!(
            shown.debug_bounds("table-split-x").is_some()
                && shown.debug_bounds("table-split-y").is_some(),
            "both dividers show"
        );
        update(&mut cx, &book, |book, cx| book.toggle_split(cx));
        assert!(
            read(&cx, |view| view.split().is_none()),
            "a second choice ends the split"
        );
    }
}
