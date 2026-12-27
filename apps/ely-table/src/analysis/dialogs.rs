//! The pivot table and chart dialogs.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    data_display::DescriptionList,
    forms::{Choice, Input, Select, TextInput},
    layout::ScrollArea,
    overlays::Dialog as Card,
    primitives::IconName,
    theme::{ActiveTheme as _, ControlSize},
};
use ely_lok::sheet::{Chart, Layout, Look, PIVOT_FUNCTIONS, SPARK_KINDS};
use gpui::{App, Entity, ParentElement as _, Styled as _, Window, div};

use super::{ChartFields, SparkFields};
use crate::book::Book;
use crate::dialog::{Dialog, edit};

/// Where a field goes; empty for nowhere.
const ROLES: [(&str, &str); 5] = [
    ("", "table.pivot.unused"),
    ("rows", "table.pivot.rows"),
    ("columns", "table.pivot.columns"),
    ("pages", "table.pivot.pages"),
    ("data", "table.pivot.data"),
];

fn role_of(layout: &Layout, field: &str) -> &'static str {
    let has = |list: &[String]| list.iter().any(|name| name == field);
    if has(&layout.rows) {
        "rows"
    } else if has(&layout.columns) {
        "columns"
    } else if has(&layout.pages) {
        "pages"
    } else if layout.data.iter().any(|(name, _)| name == field) {
        "data"
    } else {
        ""
    }
}

/// Moves `field` to the end of `role`'s list.
fn place(layout: &mut Layout, field: &str, role: &str) {
    for list in [&mut layout.rows, &mut layout.columns, &mut layout.pages] {
        list.retain(|name| name != field);
    }
    layout.data.retain(|(name, _)| name != field);
    let field = field.to_string();
    match role {
        "rows" => layout.rows.push(field),
        "columns" => layout.columns.push(field),
        "pages" => layout.pages.push(field),
        "data" => layout.data.push((field, "sum".into())),
        _ => {}
    }
}

/// Swaps item `at` one slot up or down inside `list`.
fn move_item<T>(list: &mut [T], at: usize, up: bool) {
    if up && at > 0 && at < list.len() {
        list.swap(at - 1, at);
    } else if !up && at + 1 < list.len() {
        list.swap(at, at + 1);
    }
}

fn layout_of(dialog: &mut Dialog) -> &mut Layout {
    match dialog {
        Dialog::Pivot { layout, .. } => layout,
        _ => unreachable!("a pivot dialog"),
    }
}

/// One field's primary area picker.
fn field_row(this: &Entity<Book>, at: usize, field: &str, layout: &Layout, cx: &App) -> gpui::Div {
    let label = |key: &str| Book::text(cx, key, &[]);
    let role = role_of(layout, field);
    let (picking, name) = (this.clone(), field.to_string());
    let roles = Select::new(
        ("table-pivot-role", at),
        ROLES
            .iter()
            .map(|(value, key)| Choice::new(*value, label(key))),
    )
    .label(field.to_string())
    .selected(role.to_string())
    .on_change(move |value, _, cx| {
        let value = value.to_string();
        edit(&picking, cx, |dialog, _, _| {
            place(layout_of(dialog), &name, &value)
        })
    });
    div()
        .flex()
        .gap_2()
        .child(div().w_full().max_w_32().child(roles))
}

/// Reorderable axis fields when an area holds two or more.
fn axis_order(
    this: &Entity<Book>,
    area: &'static str,
    title_key: &str,
    items: &[String],
    cx: &App,
) -> Option<gpui::Div> {
    if items.len() < 2 {
        return None;
    }
    let muted = cx.theme().colors.fg_muted;
    let rows = items.iter().enumerate().map(|(at, name)| {
        let (up_book, down_book) = (this.clone(), this.clone());
        let step = move |layout: &mut Layout, up: bool| match area {
            "rows" => move_item(&mut layout.rows, at, up),
            "columns" => move_item(&mut layout.columns, at, up),
            _ => move_item(&mut layout.pages, at, up),
        };
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(div().text_xs().child(name.clone()))
            .child(
                div()
                    .flex()
                    .gap_1()
                    .child(
                        IconButton::new((area, at * 2), IconName::ChevronUp)
                            .tooltip(Book::text(cx, "table.pivot.field_up", &[]))
                            .size(ControlSize::Sm)
                            .disabled(at == 0)
                            .on_click(move |_, _, cx| {
                                edit(&up_book, cx, |d, _, _| step(layout_of(d), true))
                            }),
                    )
                    .child(
                        IconButton::new((area, at * 2 + 1), IconName::ChevronDown)
                            .tooltip(Book::text(cx, "table.pivot.field_down", &[]))
                            .size(ControlSize::Sm)
                            .disabled(at + 1 >= items.len())
                            .on_click(move |_, _, cx| {
                                edit(&down_book, cx, |d, _, _| step(layout_of(d), false))
                            }),
                    ),
            )
    });
    Some(
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(Book::text(cx, title_key, &[])),
            )
            .children(rows),
    )
}

/// Value entries with aggregation pickers, reorder, and add-more.
fn values_section(this: &Entity<Book>, fields: &[String], layout: &Layout, cx: &App) -> gpui::Div {
    let label = |key: &str| Book::text(cx, key, &[]);
    let muted = cx.theme().colors.fg_muted;
    let rows = layout
        .data
        .iter()
        .enumerate()
        .map(|(at, (field, function))| {
            let mut functions: Vec<&str> = PIVOT_FUNCTIONS.to_vec();
            if !functions.contains(&function.as_str()) {
                functions.push("other");
            }
            let shown = if PIVOT_FUNCTIONS.contains(&function.as_str()) {
                function.clone()
            } else {
                "other".into()
            };
            let choices = functions
                .into_iter()
                .map(|value| Choice::new(value, label(&format!("table.pivot.{value}"))));
            let (picking, up_book, down_book, del_book) =
                (this.clone(), this.clone(), this.clone(), this.clone());
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_1().text_xs().child(field.clone()))
                .child(
                    div().w_32().child(
                        Select::new(("table-pivot-val-fn", at), choices)
                            .label(Book::text(
                                cx,
                                "table.pivot.function_of",
                                &[("field", field)],
                            ))
                            .selected(shown)
                            .on_change(move |value, _, cx| {
                                let value = value.to_string();
                                edit(&picking, cx, |dialog, _, _| {
                                    if let Some(entry) = layout_of(dialog).data.get_mut(at) {
                                        entry.1 = value;
                                    }
                                })
                            }),
                    ),
                )
                .child(
                    IconButton::new(("table-pivot-val-up", at), IconName::ChevronUp)
                        .tooltip(Book::text(cx, "table.pivot.field_up", &[]))
                        .size(ControlSize::Sm)
                        .disabled(at == 0)
                        .on_click(move |_, _, cx| {
                            edit(&up_book, cx, |d, _, _| {
                                move_item(&mut layout_of(d).data, at, true)
                            })
                        }),
                )
                .child(
                    IconButton::new(("table-pivot-val-down", at), IconName::ChevronDown)
                        .tooltip(Book::text(cx, "table.pivot.field_down", &[]))
                        .size(ControlSize::Sm)
                        .disabled(at + 1 >= layout.data.len())
                        .on_click(move |_, _, cx| {
                            edit(&down_book, cx, |d, _, _| {
                                move_item(&mut layout_of(d).data, at, false)
                            })
                        }),
                )
                .child(
                    IconButton::new(("table-pivot-val-del", at), IconName::X)
                        .tooltip(Book::text(cx, "table.pivot.field_remove", &[]))
                        .size(ControlSize::Sm)
                        .on_click(move |_, _, cx| {
                            edit(&del_book, cx, |d, _, _| {
                                let data = &mut layout_of(d).data;
                                if at < data.len() {
                                    data.remove(at);
                                }
                            })
                        }),
                )
        });
    let adding = this.clone();
    let add_choices = std::iter::once(Choice::new("", label("table.pivot.add_value"))).chain(
        fields
            .iter()
            .map(|name| Choice::new(name.clone(), name.clone())),
    );
    let add_picker = Select::new("table-pivot-add-value", add_choices)
        .label(label("table.pivot.add_value"))
        .selected("")
        .on_change(move |value, _, cx| {
            let field = value.to_string();
            if field.is_empty() {
                return;
            }
            edit(&adding, cx, |dialog, _, _| {
                layout_of(dialog).data.push((field, "sum".into()));
            })
        });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .pt_2()
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child(label("table.pivot.data")),
        )
        .children(rows)
        .child(div().w_48().child(add_picker))
}

pub fn pivot_dialog(
    this: Entity<Book>,
    (source, fields, layout, dest, editing): (&str, &[String], &Layout, &Entity<TextInput>, bool),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let label = |key: &str| Book::text(cx, key, &[]);
    let mut rows = fields
        .iter()
        .enumerate()
        .fold(DescriptionList::new(), |rows, (at, field)| {
            rows.item(field.clone(), field_row(&this, at, field, layout, cx))
        });
    if !editing {
        rows = rows.item(
            label("table.pivot.dest"),
            div().w_full().max_w_48().child(Input::new(dest)),
        );
    }
    let body = div()
        .flex()
        .flex_col()
        .gap_2()
        .child(rows)
        .children(axis_order(
            &this,
            "rows",
            "table.pivot.rows",
            &layout.rows,
            cx,
        ))
        .children(axis_order(
            &this,
            "columns",
            "table.pivot.columns",
            &layout.columns,
            cx,
        ))
        .children(axis_order(
            &this,
            "pages",
            "table.pivot.pages",
            &layout.pages,
            cx,
        ))
        .child(values_section(&this, fields, layout, cx));
    let go = label(if editing {
        "table.pivot.apply"
    } else {
        "table.pivot.go"
    });
    let del_label = label("table.pivot.delete");
    let off = layout.data.is_empty() || layout.data.iter().any(|(_, f)| f == "other");
    let deleting = this.clone();
    let mut card = Card::new("table-pivot", label("table.pivot.title"), dismiss)
        .detail(Book::text(cx, "table.pivot.source", &[("range", source)]))
        .child(
            div().max_h_96().child(
                ScrollArea::new("table-pivot-scroll")
                    .size_full()
                    .child(body),
            ),
        )
        .action(ely_office::cancel(cx));
    if editing {
        card = card.action(move |_| {
            Button::new("table-pivot-delete", del_label)
                .variant(ButtonVariant::Danger)
                .on_click(move |_, _, cx| deleting.update(cx, |book, cx| book.pivot_deleted(cx)))
        });
    }
    card.action(move |_| {
        Button::new("table-pivot-go", go)
            .variant(ButtonVariant::Primary)
            .disabled(off)
            .on_click(move |_, _, cx| this.update(cx, |book, cx| book.pivot_asked(cx)))
    })
}

fn look_of(dialog: &mut Dialog) -> &mut Look {
    match dialog {
        Dialog::Chart { look, .. } => look,
        _ => unreachable!("a chart dialog"),
    }
}

pub fn chart_dialog(
    this: Entity<Book>,
    (chart, look, fields, pivot): (Option<&Chart>, &Look, &ChartFields, bool),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let label = |key: &str| Book::text(cx, key, &[]);
    let (picking, toggling) = (this.clone(), this.clone());
    let range = div().w_full().max_w_48();
    // A pivot chart keeps its table.
    let range = if pivot {
        DescriptionList::new().item(
            label("table.pivot.title"),
            range.child(fields.range.read(cx).text().to_string()),
        )
    } else {
        DescriptionList::new().item(
            label("table.chart.range"),
            range.child(Input::new(&fields.range)),
        )
    };
    let (rows, legend) = ely_office::chart::look_rows(
        "table-chart",
        range,
        (look, &fields.look),
        move |kind, cx| edit(&picking, cx, |dialog, _, _| look_of(dialog).kind = kind),
        move |on, cx| edit(&toggling, cx, |dialog, _, _| look_of(dialog).legend = on),
        cx,
    );
    let (title, go) = if chart.is_some() {
        ("office.chart.edit_title", "office.chart.apply")
    } else {
        ("office.chart.insert_title", "office.chart.go")
    };
    let go = label(go);
    Card::new("table-chart", label(title), dismiss)
        .child(rows)
        .child(legend)
        .action(ely_office::cancel(cx))
        .action(move |_| {
            Button::new("table-chart-go", go)
                .variant(ButtonVariant::Primary)
                .on_click(move |_, _, cx| this.update(cx, |book, cx| book.chart_asked(cx)))
        })
}

pub fn spark_dialog(
    this: Entity<Book>,
    (kind, editing, fields): (&String, bool, &SparkFields),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let label = |key: &str| Book::text(cx, key, &[]);
    let picking = this.clone();
    let kinds = Select::new(
        "table-spark-kind",
        SPARK_KINDS
            .into_iter()
            .map(|value| Choice::new(value, label(&format!("table.spark.{value}")))),
    )
    .label(label("office.chart.kind"))
    .selected(kind.clone())
    .on_change(move |value, _, cx| {
        edit(&picking, cx, |dialog, _, _| {
            if let Dialog::Spark { kind, .. } = dialog {
                *kind = value.to_string();
            }
        })
    });
    let mut rows = DescriptionList::new().item(
        label("table.spark.data"),
        div().w_full().max_w_48().child(Input::new(&fields.data)),
    );
    // One already placed stays where it is.
    if !editing {
        rows = rows.item(
            label("table.spark.place"),
            div().w_full().max_w_48().child(Input::new(&fields.place)),
        );
    }
    let rows = rows.item(
        label("office.chart.kind"),
        div().w_full().max_w_48().child(kinds),
    );
    let (title, go) = if editing {
        ("table.spark.edit", "office.chart.apply")
    } else {
        ("table.spark.title", "office.chart.go")
    };
    let go = label(go);
    Card::new("table-spark", label(title), dismiss)
        .child(rows)
        .action(ely_office::cancel(cx))
        .action(move |_| {
            Button::new("table-spark-go", go)
                .variant(ButtonVariant::Primary)
                .on_click(move |_, _, cx| this.update(cx, |book, cx| book.spark_asked(cx)))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_item_reorders_within_bounds() {
        let mut items = vec!["A", "B", "C"];
        move_item(&mut items, 0, true);
        assert_eq!(items, ["A", "B", "C"]);
        move_item(&mut items, 2, true);
        assert_eq!(items, ["A", "C", "B"]);
        move_item(&mut items, 0, false);
        assert_eq!(items, ["C", "A", "B"]);
        move_item(&mut items, 2, false);
        assert_eq!(items, ["C", "A", "B"]);
    }
}
