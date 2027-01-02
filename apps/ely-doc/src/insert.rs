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
        SplitTable,
        TextToTableTabs,
        TextToTableCommas,
        TextToTableSemicolons,
        TableToTextTabs,
        TableToTextCommas,
        TableToTextParagraphs,
        EditHeader,
        EditFooter,
        InsertImage,
        InsertLineBreak,
        InsertPageBreak,
        InsertColumnBreak,
        InsertSectionBreak,
        InsertPageNumber,
        InsertPageCount,
        InsertPageOfCount,
        StyleNormal,
        StyleHeading1,
        StyleHeading2,
        StyleHeading3,
        ToggleFormattingMarks,
        InsertNonBreakingSpace,
        InsertNonBreakingHyphen,
        InsertSoftHyphen,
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

/// What the kernel offers a table's text now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Tables {
    pub(crate) split: bool,
    pub(crate) from_text: bool,
    pub(crate) to_text: bool,
}

fn table_tools(tables: Tables, cx: &App) -> Menu {
    let label = |key: &str| Docs::text(cx, key, &[]);
    let from = Menu::new(label("doc.table.from_text")).items(
        [
            MenuItem::action(label("doc.table.by_tabs"), TextToTableTabs),
            MenuItem::action(label("doc.table.by_commas"), TextToTableCommas),
            MenuItem::action(label("doc.table.by_semicolons"), TextToTableSemicolons),
        ]
        .map(|item| item.disabled(!tables.from_text)),
    );
    let to = Menu::new(label("doc.table.to_text")).items(
        [
            MenuItem::action(label("doc.table.by_tabs"), TableToTextTabs),
            MenuItem::action(label("doc.table.by_commas"), TableToTextCommas),
            MenuItem::action(label("doc.table.by_paragraphs"), TableToTextParagraphs),
        ]
        .map(|item| item.disabled(!tables.to_text)),
    );
    Menu::new(label("doc.insert.table_tools")).items([
        MenuItem::action(label("doc.table.split_table"), SplitTable).disabled(!tables.split),
        MenuItem::separator(),
        MenuItem::submenu(from),
        MenuItem::submenu(to),
    ])
}

/// ElyDoc's Insert menu, after File.
pub fn menu(tables: Tables, pages: bool, cx: &App) -> Menu {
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
    let edges = Menu::new(label("doc.insert.header_footer")).items([
        MenuItem::action(label("doc.insert.edit_header"), EditHeader).disabled(!pages),
        MenuItem::action(label("doc.insert.edit_footer"), EditFooter).disabled(!pages),
        MenuItem::separator(),
        MenuItem::action(label("doc.insert.page_number"), InsertPageNumber),
        MenuItem::action(label("doc.insert.page_count"), InsertPageCount),
        MenuItem::action(label("doc.insert.page_of_count"), InsertPageOfCount),
    ]);
    let mut items = vec![
        MenuItem::action(label("doc.insert.table"), InsertTable),
        MenuItem::submenu(table_tools(tables, cx)),
        MenuItem::action(label("doc.insert.image"), InsertImage),
        MenuItem::separator(),
        MenuItem::action(label("doc.insert.line_break"), InsertLineBreak),
        MenuItem::action(label("doc.insert.page_break"), InsertPageBreak),
        MenuItem::action(label("doc.insert.column_break"), InsertColumnBreak),
        MenuItem::action(label("doc.insert.section_break"), InsertSectionBreak),
        MenuItem::separator(),
        MenuItem::submenu(edges),
        MenuItem::submenu(fields),
        MenuItem::separator(),
        MenuItem::action(label("doc.insert.symbol"), crate::symbols::InsertSymbol),
        MenuItem::submenu(Menu::new(label("doc.insert.formatting_mark")).items([
            MenuItem::action(label("doc.insert.nbsp"), InsertNonBreakingSpace),
            MenuItem::action(label("doc.insert.nbhyphen"), InsertNonBreakingHyphen),
            MenuItem::action(label("doc.insert.soft_hyphen"), InsertSoftHyphen),
        ])),
        MenuItem::separator(),
    ];
    items.extend(crate::objects::items(cx));
    items.extend(crate::refs::items(cx));
    Menu::new(label("menu.insert")).items(items)
}

/// Binds action `A` to a command with fixed values.
fn runs<A: gpui::Action>(
    root: Div,
    id: &'static str,
    values: &'static [&'static str],
    cx: &mut Context<Docs>,
) -> Div {
    root.on_action(cx.listener(move |docs, _: &A, _, cx| docs.run_active(id, values, cx)))
}

/// Binds the Insert and Review actions on the window root.
pub fn bind(root: Div, cx: &mut Context<Docs>) -> Div {
    let root = crate::objects::bind(root, cx);
    let root = runs::<SplitTable>(root, "table.split_table", &["3"], cx);
    let root = runs::<TextToTableTabs>(root, "table.from_text", &["\t", "true"], cx);
    let root = runs::<TextToTableCommas>(root, "table.from_text", &[",", "true"], cx);
    let root = runs::<TextToTableSemicolons>(root, "table.from_text", &[";", "true"], cx);
    let root = runs::<TableToTextTabs>(root, "table.to_text", &["\t"], cx);
    let root = runs::<TableToTextCommas>(root, "table.to_text", &[","], cx);
    let root = runs::<TableToTextParagraphs>(root, "table.to_text", &["\n"], cx);
    root.on_action(cx.listener(|docs, _: &EditHeader, _, cx| {
        docs.enter_part("header.go", "doc.header.unreached", cx)
    }))
    .on_action(cx.listener(|docs, _: &EditFooter, _, cx| {
        docs.enter_part("footer.go", "doc.footer.unreached", cx)
    }))
    .on_action(cx.listener(Docs::on_insert_table))
    .on_action(cx.listener(Docs::on_insert_image))
    .on_action(cx.listener(Docs::on_line_break))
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
    .on_action(cx.listener(Docs::on_nbsp))
    .on_action(cx.listener(Docs::on_nbhyphen))
    .on_action(cx.listener(Docs::on_soft_hyphen))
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
    .on_action(cx.listener(Docs::on_next_change))
    .on_action(cx.listener(Docs::on_prev_change))
    .on_action(cx.listener(Docs::on_next_comment))
    .on_action(cx.listener(Docs::on_prev_comment))
    .on_action(cx.listener(Docs::on_update_links))
    .on_action(cx.listener(Docs::on_show_risk))
    .on_action(cx.listener(Docs::on_compare))
    .on_action(cx.listener(Docs::on_merge))
    .on_action(cx.listener(Docs::on_export))
    .on_action(cx.listener(Docs::on_export_markdown))
    .on_action(cx.listener(Docs::on_back))
    .on_action(cx.listener(Docs::on_go_to_page))
    .on_action(cx.listener(Docs::on_word_count))
    .on_action(cx.listener(Docs::on_fit_width))
    .on_action(cx.listener(Docs::on_fit_page))
    .on_action(cx.listener(Docs::on_toggle_spellcheck))
    .on_action(cx.listener(Docs::on_print))
    .on_action(cx.listener(Docs::on_style_normal))
    .on_action(cx.listener(Docs::on_style_heading_1))
    .on_action(cx.listener(Docs::on_style_heading_2))
    .on_action(cx.listener(Docs::on_style_heading_3))
    .on_action(cx.listener(Docs::on_formatting_marks))
}

impl Docs {
    /// Runs a command on the active document, its original aside.
    pub(crate) fn run_active(&mut self, id: &str, values: &[&str], cx: &mut Context<Self>) {
        // The review panel beside the original offers these too.
        if self.behind_original(cx) && !id.starts_with("track.") {
            return self.no_document(cx);
        }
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

    /// Enters the page's header or footer, opening one if missing.
    fn enter_part(&mut self, id: &'static str, unreached: &'static str, cx: &mut Context<Self>) {
        let free = !self.behind_original(cx);
        let Some(tab) = self.active_tab().filter(|_| free).map(|tab| tab.id) else {
            return self.no_document(cx);
        };
        log::info!("doc: runs {id}");
        self.write_in(
            tab,
            move |worker, doc| match worker.run(doc, id, &[]) {
                Err(error) if ely_lok::is_nothing(&error) => Ok(false),
                done => done.map(|()| true),
            },
            |entered| matches!(entered, Ok(true)),
            move |docs, entered, _, cx| match entered {
                Ok(true) => {}
                Ok(false) => {
                    let text = Docs::text(cx, unreached, &[]);
                    docs.toast(text, Severity::Info, cx);
                }
                Err(error) => docs.engine_failed(&error.to_string(), cx),
            },
            cx,
        );
    }

    /// Whether the read-only original covers the document.
    pub(crate) fn behind_original(&self, cx: &App) -> bool {
        self.review.read(cx).original_view().is_some()
    }

    /// Says a command needs an open document, one to edit.
    pub(crate) fn no_document(&mut self, cx: &mut Context<Self>) {
        if self.refuses(cx) {
            return;
        }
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
        if self.behind_original(cx) {
            return self.no_document(cx);
        }
        self.pick(false, cx, |docs, path, cx| {
            let url = ely_lok::file_url(&path);
            docs.run_active("image.insert", &[&url], cx)
        });
    }

    pub fn on_line_break(&mut self, _: &InsertLineBreak, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("text.line_break", &[], cx);
    }

    pub fn on_nbsp(&mut self, _: &InsertNonBreakingSpace, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("text.nbsp", &[], cx);
    }

    pub fn on_nbhyphen(
        &mut self,
        _: &InsertNonBreakingHyphen,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_active("text.nbhyphen", &[], cx);
    }

    pub fn on_soft_hyphen(&mut self, _: &InsertSoftHyphen, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("text.soft_hyphen", &[], cx);
    }

    pub fn on_page_break(&mut self, _: &InsertPageBreak, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("page.break", &[], cx);
    }

    pub fn on_style_normal(&mut self, _: &StyleNormal, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_paragraph_style("Standard", cx);
    }

    pub fn on_style_heading_1(
        &mut self,
        _: &StyleHeading1,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_paragraph_style("Heading 1", cx);
    }

    pub fn on_style_heading_2(
        &mut self,
        _: &StyleHeading2,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_paragraph_style("Heading 2", cx);
    }

    pub fn on_style_heading_3(
        &mut self,
        _: &StyleHeading3,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_paragraph_style("Heading 3", cx);
    }

    pub fn on_formatting_marks(
        &mut self,
        _: &ToggleFormattingMarks,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_active("view.formatting_marks", &[], cx);
    }

    fn apply_paragraph_style(&mut self, style: &str, cx: &mut Context<Self>) {
        self.run_active("format.style", &[style, "ParagraphStyles"], cx);
        self.props.update(cx, |props, _| props.style_applied());
    }

    pub fn on_column_break(
        &mut self,
        _: &InsertColumnBreak,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_active("break.column", &[], cx);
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
        let Some(view) = self.displayed_view(cx) else {
            return self.no_document(cx);
        };
        log::info!("doc: inserts page of count in the footer");
        // One kernel step: refused unless the cursor enters the footer.
        let sent = view.update(cx, |view, _| view.run("footer.page_of_count", &[]));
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
mod table_tests;

#[cfg(test)]
mod tests {
    use gpui::{IntoElement, ParentElement as _, Styled as _, px};

    /// The Insert menu alone in its bar.
    struct Bar;

    impl gpui::Render for Bar {
        fn render(
            &mut self,
            _: &mut gpui::Window,
            cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            let menu = super::menu(Default::default(), true, cx).owned();
            gpui::div()
                .size_full()
                .child(ely_gpui_component::menus::MenuBar::new(
                    "menu-bar",
                    vec![menu],
                ))
        }
    }

    /// 1080 lines at 150%, less a taskbar.
    #[gpui::test]
    fn the_whole_menu_fits_a_small_screen(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            ely_gpui_component::init_for_tests(cx);
            ely_ui::i18n::install_as("en-US", cx);
            ely_gpui_component::theme::Theme::update(cx, |theme| theme.reduced_motion = true);
        });
        let (_, shown) = cx.add_window_view(|_, _| Bar);
        let screen = gpui::size(px(1280.0), px(672.0));
        shown.simulate_resize(screen);
        shown.simulate_click(gpui::point(px(20.0), px(12.0)), gpui::Modifiers::none());
        crate::props::bar_tests::frames(shown);
        let menu = shown.debug_bounds("menu-panel-0").expect("the menu opens");
        assert!(
            menu.top() >= px(0.0) && menu.bottom() <= screen.height,
            "rows are off the screen: {menu:?}"
        );
    }

    /// The Fields submenu's own actions, top to bottom.
    fn field_actions(cx: &gpui::App) -> Vec<Box<dyn gpui::Action>> {
        let name = crate::docs::Docs::text(cx, "doc.insert.fields", &[]);
        let fields = super::menu(Default::default(), true, cx)
            .items
            .into_iter()
            .find_map(|item| match item {
                gpui::MenuItem::Submenu(sub) if sub.name == name => Some(sub.items),
                _ => None,
            });
        let actions = fields.into_iter().flatten().filter_map(|item| match item {
            gpui::MenuItem::Action { action, .. } => Some(action),
            _ => None,
        });
        actions.collect()
    }

    #[test]
    fn a_column_break_and_every_field_land_in_docx() {
        use ely_gpui_component::secondary;
        use ely_office::prelude::*;
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = gpui::TestAppContext::single();
        let Some((docs, mut shown)) = crate::props::bar_tests::typed(&mut cx, dir.path(), "One")
        else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let id = cx.update(|app| docs.read(app).active_tab().expect("open").id);
        let sent = |app: &gpui::App| {
            let docs = docs.read(app);
            docs.active_tab().expect("open").view.read(app).sent()
        };
        cx.update(|app| docs.update(app, |docs, cx| docs.run_active("page.columns", &["2"], cx)));
        shown.simulate_keystrokes(secondary!("shift-enter"));
        crate::tests::type_into(&mut cx, &docs, "Two");
        crate::tests::settled(&cx, &docs);
        let actions = cx.update(|app| field_actions(app));
        assert_eq!(actions.len(), 8, "four times, three facts and the update");
        for action in actions {
            let (name, before) = (action.name(), cx.update(|app| sent(app)));
            shown.update(|window, app| window.dispatch_action(action, app));
            shown.run_until_parked();
            assert!(cx.update(|app| sent(app)) > before, "{name} is sent");
        }
        crate::tests::settled(&cx, &docs);
        let before = cx.update(|app| sent(app));
        shown.simulate_keystrokes("f9");
        assert!(cx.update(|app| sent(app)) > before, "F9 is sent");
        crate::tests::settled(&cx, &docs);
        let path = dir.path().join("fields.docx");
        crate::tests::with_window(&mut cx, &docs, |docs, window, cx| {
            docs.write_as(id, path.clone(), None, window, cx);
        });
        crate::tests::written(&cx, &path, None);
        let flat = crate::tests::text_of(&mut cx, &docs, &path);
        assert!(flat.contains("fo:break-before=\"column\""), "{flat}");
        for (mark, count) in [
            ("<text:date ", 2),
            ("<text:time ", 2),
            ("<text:title", 1),
            ("<text:subject", 1),
        ] {
            assert_eq!(flat.matches(mark).count(), count, "{mark}: {flat}");
        }
        let author = [
            "<text:author-name",
            "<text:initial-creator",
            "<text:creator",
        ];
        assert!(author.iter().any(|mark| flat.contains(mark)), "{flat}");
    }
}
