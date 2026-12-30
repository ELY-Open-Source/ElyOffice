//! The table group: rows, columns, cells, borders, flow (DOC-07).

use ely_gpui_component::{
    buttons::Button,
    data_display::PropertyGroup,
    forms::{Choice, Select},
    menus::{Menu, MenuItem},
    theme::ControlSize,
};
use ely_office::panel::{Panel as _, button, color_state, known, palette, row, send, toggle};
use gpui::{
    AnyElement, App, Context, Entity, InteractiveElement, IntoElement, ParentElement, SharedString,
    div,
};

use super::Props;
use super::builtin::{self, TABLE};
use crate::docs::Docs;

impl Props {
    pub(super) fn table_group(&self, cx: &mut Context<Self>) -> PropertyGroup {
        let tip = |key: &str| Docs::text(cx, key, &[]);
        let why = "doc.why.selection";
        let vertical = |id: &'static str, key| {
            div()
                .debug_selector(move || id.into())
                .child(toggle(self, id, (None, &tip(key)), ("", why), cx))
                .into_any_element()
        };
        PropertyGroup::new(tip("doc.props.table"))
            .row(tip("doc.props.table_style"), self.table_style(cx))
            .row(
                tip("doc.props.select"),
                div()
                    .debug_selector(|| "doc-props-table".into())
                    .child(row([
                        button(self, "table.select_row", "doc.props.select_row", why, cx),
                        button(
                            self,
                            "table.select_column",
                            "doc.props.select_column",
                            why,
                            cx,
                        ),
                        button(self, "table.select", "doc.props.select_table", why, cx),
                    ])),
            )
            .row(
                tip("doc.props.rows"),
                row([
                    button(self, "table.row_above", "doc.props.above_row", why, cx),
                    button(self, "table.row_below", "doc.props.below_row", why, cx),
                    button(self, "table.delete_rows", "doc.props.delete", why, cx),
                ]),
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
            .row(
                tip("doc.props.cell_align"),
                row([
                    vertical("table.vert_top", "doc.props.align_top"),
                    vertical("table.vert_center", "doc.props.align_middle"),
                    vertical("table.vert_bottom", "doc.props.align_bottom"),
                ]),
            )
            .row(tip("doc.props.borders"), self.table_border_edges(cx))
            .row(
                tip("doc.props.border_line"),
                self.border_line_row("table", cx),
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
                    Some(("doc.props.no_highlight", "table.shading", "-1")),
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

    /// The document's table styles; empty until read.
    pub(super) fn table_styles(&self) -> &[SharedString] {
        self.shown.as_ref().map_or(&[], |shown| &shown.tables)
    }

    /// The table's style, picked from the document's.
    fn table_style(&self, cx: &Context<Self>) -> AnyElement {
        let this = cx.entity();
        let names = self.table_styles();
        let current = self
            .state(".uno:TableStyle", cx)
            .filter(|name| known(name))
            .map(|name| SharedString::from(builtin::listed(&TABLE, &name)));
        let mut select = Select::new(
            "doc-props-table-style",
            names
                .iter()
                .map(|name| Choice::new(name.clone(), builtin::shown(&TABLE, name, cx))),
        )
        .label(Docs::text(cx, "doc.props.table_style", &[]))
        .size(ControlSize::Sm)
        .disabled(names.is_empty())
        .placeholder(Docs::text(cx, "doc.props.choose", &[]))
        .on_change(move |name, _, cx| {
            send(&this, "format.style", &[name.as_ref(), "TableStyles"], cx)
        });
        if let Some(name) = current {
            select = select.selected(name);
        }
        div()
            .debug_selector(|| "doc-props-table-style".into())
            .child(select)
            .into_any_element()
    }

    /// The table styles as a submenu of the context menu.
    pub(crate) fn table_style_menu(&self, docs: &Entity<Docs>, cx: &App) -> MenuItem {
        let names = self.table_styles();
        let styles = names.iter().fold(Menu::new(), |menu, name| {
            let (docs, name) = (docs.clone(), name.clone());
            let label = builtin::shown(&TABLE, &name, cx);
            menu.item(MenuItem::new(label).on_click(move |_, cx| {
                docs.update(cx, |docs, cx| {
                    docs.run_active("format.style", &[&name, "TableStyles"], cx)
                })
            }))
        });
        MenuItem::submenu(Docs::text(cx, "doc.props.table_style", &[]), styles)
            .disabled(names.is_empty())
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
