//! The Insert menu and its dialog (DOC-05 to 08).

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::DescriptionList,
    forms::NumberInput,
    overlays::{ConfirmDialog, Dialog as Card},
    primitives::Severity,
};
use gpui::{
    App, Context, Div, Entity, InteractiveElement as _, Menu, MenuItem, ParentElement as _,
    Styled as _, Window, actions, div,
};

use crate::actions::{Dialog, Over};
use crate::docs::Docs;
use ely_office::prelude::*;

actions!(
    doc,
    [
        InsertTable,
        InsertImage,
        InsertPageBreak,
        InsertColumnBreak,
        InsertSectionBreak,
        InsertPageNumber,
        InsertPageCount,
        InsertPageOfCount,
        InsertDate,
        InsertDateFixed,
        InsertTime,
        InsertTimeFixed,
        InsertTitleField,
        InsertAuthorField,
        InsertSubjectField,
        UpdateFields
    ]
);

/// ElyDoc's Insert menu, after File.
pub fn menu(cx: &App) -> Menu {
    let label = |key: &str| Docs::text(cx, key, &[]);
    let fields = Menu::new(label("doc.insert.fields")).items([
        MenuItem::action(label("doc.insert.date"), InsertDate),
        MenuItem::action(label("doc.insert.date_fixed"), InsertDateFixed),
        MenuItem::action(label("doc.insert.time"), InsertTime),
        MenuItem::action(label("doc.insert.time_fixed"), InsertTimeFixed),
        MenuItem::separator(),
        MenuItem::action(label("doc.insert.title_field"), InsertTitleField),
        MenuItem::action(label("doc.insert.author_field"), InsertAuthorField),
        MenuItem::action(label("doc.insert.subject_field"), InsertSubjectField),
        MenuItem::separator(),
        MenuItem::action(label("doc.insert.update_fields"), UpdateFields),
    ]);
    let mut items = vec![
        MenuItem::action(label("doc.insert.table"), InsertTable),
        MenuItem::action(label("doc.insert.image"), InsertImage),
        MenuItem::separator(),
        MenuItem::action(label("doc.insert.page_break"), InsertPageBreak),
        MenuItem::action(label("doc.insert.column_break"), InsertColumnBreak),
        MenuItem::action(label("doc.insert.section_break"), InsertSectionBreak),
        MenuItem::separator(),
        MenuItem::action(label("doc.insert.page_number"), InsertPageNumber),
        MenuItem::action(label("doc.insert.page_count"), InsertPageCount),
        MenuItem::action(label("doc.insert.page_of_count"), InsertPageOfCount),
        MenuItem::submenu(fields),
        MenuItem::separator(),
        MenuItem::action(label("doc.insert.symbol"), crate::symbols::InsertSymbol),
        MenuItem::separator(),
    ];
    items.extend(crate::objects::items(cx));
    items.extend(crate::refs::items(cx));
    Menu::new(label("menu.insert")).items(items)
}

/// Binds the Insert and Review actions on the window root.
pub fn bind(root: Div, cx: &mut Context<Docs>) -> Div {
    crate::objects::bind(root, cx)
        .on_action(cx.listener(Docs::on_insert_table))
        .on_action(cx.listener(Docs::on_insert_image))
        .on_action(cx.listener(Docs::on_page_break))
        .on_action(cx.listener(Docs::on_column_break))
        .on_action(cx.listener(Docs::on_section_break))
        .on_action(cx.listener(Docs::on_page_number))
        .on_action(cx.listener(Docs::on_page_count))
        .on_action(cx.listener(Docs::on_page_of_count))
        .on_action(cx.listener(Docs::on_date))
        .on_action(cx.listener(Docs::on_date_fixed))
        .on_action(cx.listener(Docs::on_time))
        .on_action(cx.listener(Docs::on_time_fixed))
        .on_action(cx.listener(Docs::on_title_field))
        .on_action(cx.listener(Docs::on_author_field))
        .on_action(cx.listener(Docs::on_subject_field))
        .on_action(cx.listener(Docs::on_update_fields))
        .on_action(cx.listener(Docs::on_symbol))
        .on_action(cx.listener(Docs::on_contents))
        .on_action(cx.listener(Docs::on_update))
        .on_action(cx.listener(Docs::on_footnote))
        .on_action(cx.listener(Docs::on_endnote))
        .on_action(cx.listener(Docs::on_bookmark))
        .on_action(cx.listener(Docs::on_link))
        .on_action(cx.listener(Docs::on_reference))
        .on_action(cx.listener(Docs::on_caption))
        .on_action(cx.listener(Docs::on_formula))
        .on_action(cx.listener(Docs::on_comment))
        .on_action(cx.listener(Docs::on_watermark))
        .on_action(cx.listener(Docs::on_remove_watermark))
        .on_action(cx.listener(Docs::on_track))
        .on_action(cx.listener(Docs::on_accept_all))
        .on_action(cx.listener(Docs::on_reject_all))
        .on_action(cx.listener(Docs::on_delete_comments))
        .on_action(cx.listener(Docs::on_show_review))
        .on_action(cx.listener(Docs::on_find))
        .on_action(cx.listener(Docs::on_update_links))
        .on_action(cx.listener(Docs::on_show_risk))
        .on_action(cx.listener(Docs::on_compare))
        .on_action(cx.listener(Docs::on_merge))
        .on_action(cx.listener(Docs::on_export))
        .on_action(cx.listener(Docs::on_export_markdown))
        .on_action(cx.listener(Docs::on_back))
        .on_action(cx.listener(Docs::on_go_to_page))
        .on_action(cx.listener(Docs::on_fit_width))
        .on_action(cx.listener(Docs::on_fit_page))
        .on_action(cx.listener(Docs::on_print))
}

impl Docs {
    /// Runs a command on the active document.
    pub(crate) fn run_active(&mut self, id: &str, values: &[&str], cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else {
            return self.no_document(cx);
        };
        log::info!("doc: runs {id}");
        let sent = tab.view.update(cx, |view, _| view.run(id, values));
        if let Err(error) = sent {
            let text = Docs::text(cx, "office.error.engine", &[("error", &error.to_string())]);
            self.toast(text, Severity::Danger, cx);
        }
    }

    /// Says a command needs an open document.
    pub(crate) fn no_document(&mut self, cx: &mut Context<Self>) {
        let text = Docs::text(cx, "command.blocked.no_document", &[]);
        self.toast(text, Severity::Warning, cx);
    }

    pub fn on_insert_table(&mut self, _: &InsertTable, _: &mut Window, cx: &mut Context<Self>) {
        let Some(over) = self.front(cx) else {
            return self.no_document(cx);
        };
        self.dialog = Some(Dialog::Table {
            columns: 2.0,
            rows: 2.0,
            over,
        });
        cx.notify();
    }

    pub fn on_insert_image(&mut self, _: &InsertImage, _: &mut Window, cx: &mut Context<Self>) {
        self.pick(false, cx, |docs, path, cx| {
            let url = ely_lok::file_url(&path);
            docs.run_active("image.insert", &[&url], cx)
        });
    }

    pub fn on_page_break(&mut self, _: &InsertPageBreak, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("page.break", &[], cx);
    }

    pub fn on_column_break(
        &mut self,
        _: &InsertColumnBreak,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_active("page.column_break", &[], cx);
    }

    /// Asks first: a new section clears the undo history.
    pub fn on_section_break(
        &mut self,
        _: &InsertSectionBreak,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(over) = self.front(cx) else {
            return self.no_document(cx);
        };
        self.dialog = Some(Dialog::Section { over });
        cx.notify();
    }

    /// Copies this page's style, then breaks into it.
    pub fn insert_section(&mut self, over: &Over, cx: &mut Context<Self>) {
        if !self.asked_in_front(over, cx) {
            return;
        }
        let id = over.tab;
        // Page style names are read off the window thread.
        self.ask_in(
            id,
            |worker, doc| ely_lok::commands::styles(&worker.values(doc, ".uno:StyleApply")?, "8"),
            move |docs, listed, _, cx| {
                let names = match listed {
                    Ok(names) => names,
                    Err(error) => return docs.engine_failed(&error.to_string(), cx),
                };
                let name = (2..)
                    .map(|n| {
                        Docs::text(cx, "doc.section.name", &[("n", &n.to_string())]).to_string()
                    })
                    .find(|name| !names.contains(name))
                    .expect("a free section name");
                log::info!("doc: a new section");
                docs.run_in(Some(id), "style.new", &[&name, "8"], cx);
                docs.run_in(Some(id), "page.section", &["3", &name], cx);
                docs.props.update(cx, |props, _| props.refresh_lists());
                cx.notify();
            },
            cx,
        );
    }

    pub fn on_page_number(&mut self, _: &InsertPageNumber, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("field.page", &[], cx);
    }

    pub fn on_page_count(&mut self, _: &InsertPageCount, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("field.pages", &[], cx);
    }

    pub fn on_date(&mut self, _: &InsertDate, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("field.date_var", &[], cx);
    }

    pub fn on_date_fixed(&mut self, _: &InsertDateFixed, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("field.date", &[], cx);
    }

    pub fn on_time(&mut self, _: &InsertTime, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("field.time_var", &[], cx);
    }

    pub fn on_time_fixed(&mut self, _: &InsertTimeFixed, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("field.time", &[], cx);
    }

    pub fn on_title_field(&mut self, _: &InsertTitleField, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("field.title", &[], cx);
    }

    pub fn on_author_field(
        &mut self,
        _: &InsertAuthorField,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_active("field.author", &[], cx);
    }

    pub fn on_subject_field(
        &mut self,
        _: &InsertSubjectField,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_active("field.subject", &[], cx);
    }

    pub fn on_update_fields(&mut self, _: &UpdateFields, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("field.update_all", &[], cx);
    }

    /// "3 / 12" in this page's footer (#194).
    pub fn on_page_of_count(
        &mut self,
        _: &InsertPageOfCount,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.active_tab() else {
            return self.no_document(cx);
        };
        log::info!("doc: inserts page of count in the footer");
        // One kernel step: refused unless the cursor enters the footer.
        let sent = tab
            .view
            .clone()
            .update(cx, |view, _| view.run("footer.page_of_count", &[]));
        if let Err(error) = sent {
            let text = Docs::text(cx, "office.error.engine", &[("error", &error.to_string())]);
            self.toast(text, Severity::Danger, cx);
        }
    }

    /// Inserts the dialog's table and closes it.
    pub fn insert_table(&mut self, columns: f64, rows: f64, over: &Over, cx: &mut Context<Self>) {
        if !self.asked_in_front(over, cx) {
            return;
        }
        let (columns, rows) = (columns.round().to_string(), rows.round().to_string());
        self.run_in(Some(over.tab), "table.insert", &[&columns, &rows], cx);
    }
}

/// The section break's warning: undo clears.
pub fn section_dialog(
    this: Entity<Docs>,
    over: &Over,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> ConfirmDialog {
    ConfirmDialog::new(
        gpui::SharedString::from(format!("doc-insert-section-{}", over.opened)),
        Docs::text(cx, "doc.section.title", &[]),
        Docs::text(cx, "doc.section.detail", &[]),
        dismiss,
    )
    .confirm(Docs::text(cx, "doc.insert.insert", &[]))
    .on_confirm({
        let over = over.clone();
        move |_, cx| this.update(cx, |docs, cx| docs.insert_section(&over, cx))
    })
}

/// The Insert Table dialog: columns and rows.
pub fn table_dialog(
    this: Entity<Docs>,
    (columns, rows, over): (f64, f64, &Over),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let opened = over.opened;
    let field = |id: &'static str, value: f64, max: f64, tall: bool| {
        let this = this.clone();
        let input = NumberInput::new(id, value)
            .label(Docs::text(
                cx,
                if tall {
                    "doc.insert.rows"
                } else {
                    "doc.insert.columns"
                },
                &[],
            ))
            .range(1.0, max)
            .on_change(move |value, _, cx| {
                this.update(cx, |docs, cx| {
                    if let Some(Dialog::Table { columns, rows, .. }) = docs.dialog_opened(opened) {
                        *if tall { rows } else { columns } = value;
                    }
                    cx.notify();
                })
            });
        div().w_full().max_w_32().child(input)
    };
    let fields = DescriptionList::new()
        .item(
            Docs::text(cx, "doc.insert.columns", &[]),
            field("doc-table-columns", columns, 99.0, false),
        )
        .item(
            Docs::text(cx, "doc.insert.rows", &[]),
            field("doc-table-rows", rows, 999.0, true),
        );
    let (label, cancel) = (
        Docs::text(cx, "doc.insert.insert", &[]),
        Docs::text(cx, "office.cancel", &[]),
    );
    let over = over.clone();
    Card::new(
        gpui::SharedString::from(format!("doc-insert-table-{}", over.opened)),
        Docs::text(cx, "doc.insert.table_title", &[]),
        dismiss,
    )
    .child(fields)
    .action(move |close| {
        Button::new("doc-insert-table-cancel", cancel)
            .on_click(move |_, window, cx| close(window, cx))
    })
    .action(move |_| {
        Button::new("doc-insert-table-go", label)
            .variant(ButtonVariant::Primary)
            .on_click(move |_, _, cx| {
                this.update(cx, |docs, cx| docs.insert_table(columns, rows, &over, cx))
            })
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn insert_menu_lists_column_break_and_fields_submenu() {
        let cx = gpui::TestAppContext::single();
        cx.update(ely_gpui_component::init_for_tests);
        cx.update(|cx| {
            ely_ui::settings::install_defaults(cx);
            ely_ui::i18n::install_as("en-US", cx);
            let menu = super::menu(cx);
            let col_break = crate::docs::Docs::text(cx, "doc.insert.column_break", &[]);
            let fields_name = crate::docs::Docs::text(cx, "doc.insert.fields", &[]);
            let has_break = menu.items.iter().any(|item| match item {
                gpui::MenuItem::Action { name, .. } => *name == col_break,
                _ => false,
            });
            assert!(has_break, "column break is in Insert");
            let actions = menu.items.iter().find_map(|item| match item {
                gpui::MenuItem::Submenu(sub) if sub.name == fields_name => Some(
                    sub.items
                        .iter()
                        .filter(|entry| matches!(entry, gpui::MenuItem::Action { .. }))
                        .count(),
                ),
                _ => None,
            });
            assert_eq!(actions, Some(8), "date, time, metadata, and update fields");
        });
    }
}
