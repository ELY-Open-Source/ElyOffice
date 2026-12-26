//! The table group: rows, columns, cells, borders, flow (DOC-07).

use ely_gpui_component::{
    buttons::Button,
    data_display::PropertyGroup,
    forms::{Choice, Select},
    theme::ControlSize,
};
use ely_office::panel::{button, color_state, palette, row, send, toggle};
use gpui::{
    AnyElement, App, Context, InteractiveElement, IntoElement, ParentElement, SharedString, div,
};

use super::Props;
use crate::docs::Docs;

/// Localized display label for built-in Writer table styles.
pub(crate) fn table_style_label(name: &str, cx: &App) -> SharedString {
    let key = match name {
        "Default Style" => "doc.table_style.default",
        "Academic" => "doc.table_style.academic",
        "Box List Blue" => "doc.table_style.box_blue",
        "Box List Green" => "doc.table_style.box_green",
        "Box List Red" => "doc.table_style.box_red",
        "Box List Yellow" => "doc.table_style.box_yellow",
        "Elegant" => "doc.table_style.elegant",
        "Financial" => "doc.table_style.financial",
        "Simple Grid Columns" => "doc.table_style.grid_columns",
        "Simple Grid Rows" => "doc.table_style.grid_rows",
        "Simple List Shaded" => "doc.table_style.list_shaded",
        _ => return SharedString::from(name.to_string()),
    };
    Docs::text(cx, key, &[])
}

/// Built-in table styles used before the list loads.
pub(crate) const DEFAULT_TABLE_STYLES: &[&str] = &[
    "Default Style",
    "Academic",
    "Elegant",
    "Financial",
    "Box List Blue",
    "Box List Green",
    "Box List Red",
    "Box List Yellow",
    "Simple Grid Rows",
    "Simple Grid Columns",
    "Simple List Shaded",
];

impl Props {
    pub(super) fn table_group(&self, cx: &mut Context<Self>) -> PropertyGroup {
        let tip = |key: &str| Docs::text(cx, key, &[]);
        let why = "doc.why.selection";
        PropertyGroup::new(tip("doc.props.table"))
            .row(
                tip("doc.props.rows"),
                div()
                    .debug_selector(|| "doc-props-table".into())
                    .child(row([
                        button(self, "table.row_above", "doc.props.above_row", why, cx),
                        button(self, "table.row_below", "doc.props.below_row", why, cx),
                        button(self, "table.delete_rows", "doc.props.delete", why, cx),
                    ])),
            )
            .row(
                tip("doc.props.columns"),
                row([
                    button(self, "table.column_left", "doc.props.left_column", why, cx),
                    button(
                        self,
                        "table.column_right",
                        "doc.props.right_column",
                        why,
                        cx,
                    ),
                    button(self, "table.delete_columns", "doc.props.delete", why, cx),
                ]),
            )
            .row(
                tip("doc.props.cells"),
                row([
                    button(self, "table.merge", "doc.props.merge", "doc.why.merge", cx),
                    self.steps(
                        "doc-props-split-columns",
                        "doc.props.split_columns",
                        &[("table.split", &["2", "false"])],
                        cx,
                    ),
                    self.steps(
                        "doc-props-split-rows",
                        "doc.props.split_rows",
                        &[("table.split", &["2", "true"])],
                        cx,
                    ),
                ]),
            )
            .row(
                tip("doc.props.cell_size"),
                row([
                    self.steps(
                        "doc-props-even-columns",
                        "doc.props.even_columns",
                        &[("table.select", &[]), ("table.even_columns", &[])],
                        cx,
                    ),
                    self.steps(
                        "doc-props-even-rows",
                        "doc.props.even_rows",
                        &[("table.select", &[]), ("table.even_rows", &[])],
                        cx,
                    ),
                    self.steps(
                        "doc-props-fit-rows",
                        "doc.props.fit_rows",
                        &[("table.select", &[]), ("table.optimal_height", &[])],
                        cx,
                    ),
                ]),
            )
            .row(tip("doc.props.table_style"), self.table_style_menu(cx))
            .row(
                tip("doc.props.borders"),
                row([
                    button(self, "table.borders_all", "doc.props.borders_all", why, cx),
                    button(
                        self,
                        "table.borders_none",
                        "doc.props.borders_none",
                        why,
                        cx,
                    ),
                ]),
            )
            .row(
                tip("doc.props.shading"),
                palette(
                    &cx.entity(),
                    "table.shading",
                    (
                        color_state(self, ".uno:TableCellBackgroundColor", cx),
                        "office.props.automatic",
                    ),
                    None,
                    cx,
                ),
            )
            .row(
                tip("doc.props.heading"),
                row([toggle(
                    self,
                    "table.repeat_heading",
                    (None, &tip("doc.props.repeat")),
                    ("", "doc.why.heading"),
                    cx,
                )]),
            )
            .row(
                tip("doc.props.row_break"),
                row([
                    self.steps(
                        "doc-props-row-breaks",
                        "doc.props.may_break",
                        &[("table.row_split", &["true"])],
                        cx,
                    ),
                    self.steps(
                        "doc-props-row-whole",
                        "doc.props.keep_whole",
                        &[("table.row_split", &["false"])],
                        cx,
                    ),
                ]),
            )
            .row(
                tip("doc.props.table"),
                row([button(
                    self,
                    "table.delete",
                    "doc.props.delete_table",
                    why,
                    cx,
                )]),
            )
    }

    /// Applies a TableStyle to the current table.
    fn table_style_menu(&self, cx: &Context<Self>) -> AnyElement {
        let this = cx.entity();
        let listed = self.table_styles();
        let choices: Vec<Choice> = if listed.is_empty() {
            DEFAULT_TABLE_STYLES
                .iter()
                .map(|name| Choice::new(*name, table_style_label(name, cx)))
                .collect()
        } else {
            listed
                .iter()
                .map(|name| Choice::new(name.clone(), table_style_label(name, cx)))
                .collect()
        };
        Select::new("doc-props-table-style", choices)
            .size(ControlSize::Sm)
            .placeholder(Docs::text(cx, "doc.props.choose", &[]))
            .on_change(move |name, _, cx| {
                send(&this, "format.style", &[name.as_ref(), "TableStyles"], cx)
            })
            .into_any_element()
    }

    /// A button that runs `commands` in order.
    fn steps(
        &self,
        id: &'static str,
        key: &str,
        commands: &'static [(&'static str, &'static [&'static str])],
        cx: &Context<Self>,
    ) -> AnyElement {
        let this = cx.entity();
        Button::new(SharedString::from(id), Docs::text(cx, key, &[]))
            .size(ControlSize::Sm)
            .on_click(move |_, _, cx| {
                for (command, values) in commands {
                    send(&this, command, values, cx);
                }
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use ely_office::prelude::*;

    #[test]
    fn table_styles_load_and_apply_through_docx() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = gpui::TestAppContext::single();
        let Some(docs) = crate::tests::docs(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let id = crate::tests::blank(&mut cx, &docs);
        let props = cx.update(|app| docs.read(app).props.clone());
        cx.update(|app| {
            let tab = docs.read(app).active_tab().expect("a tab");
            let (view, doc) = (tab.view.clone(), tab.doc.clone());
            props.update(app, |props, cx| props.show(Some((&view, &doc)), cx));
        });
        crate::tests::settle(&cx, |app| props.read(app).table_styles().len() >= 11);
        cx.update(|app| {
            assert_eq!(
                super::table_style_label("Academic", app),
                "Academic",
                "built-in label resolves"
            );
            assert_eq!(
                super::table_style_label("Custom Table", app),
                "Custom Table",
                "custom name passes through"
            );
            docs.update(app, |docs, cx| {
                docs.run_active("table.insert", &["3", "3"], cx);
                docs.run_active("format.style", &["Box List Blue", "TableStyles"], cx);
            });
        });
        crate::tests::settled(&cx, &docs);
        let path = dir.path().join("styled_table.docx");
        crate::tests::with_window(&mut cx, &docs, |docs, window, cx| {
            docs.write_as(id, path.clone(), None, window, cx);
        });
        crate::tests::written(&cx, &path, None);
        let flat = crate::tests::text_of(&mut cx, &docs, &path);
        assert_eq!(flat.matches("<table:table ").count(), 1, "table stays");
        assert!(flat.contains("fo:background-color="), "style survives DOCX");
    }
}
