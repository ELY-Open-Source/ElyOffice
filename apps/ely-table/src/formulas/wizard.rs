//! The function wizard (TABLE-03).

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::DescriptionList,
    forms::{Input, SearchInput, TextInput},
};
use ely_lok::sheet::{Detail, Function};
use gpui::{App, Entity, ParentElement as _, SharedString, Styled as _, Window, div, uniform_list};

use crate::book::Book;

/// Functions whose names contain the search.
fn shown<'a>(functions: &'a [Function], search: &str) -> Vec<&'a Function> {
    let needle = search.trim().to_ascii_uppercase();
    functions
        .iter()
        .filter(|function| {
            needle.is_empty() || function.name.to_ascii_uppercase().contains(&needle)
        })
        .collect()
}

/// What the wizard dialog draws.
pub type Shown<'a> = (
    &'a [Function],
    &'a Entity<TextInput>,
    &'a str,
    Option<&'a Detail>,
    &'a [Entity<TextInput>],
);

pub fn wizard_dialog(
    this: Entity<Book>,
    (functions, search, chosen, detail, args): Shown<'_>,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> ely_gpui_component::overlays::Dialog {
    let query = search.read(cx).text().to_string();
    let rows: Vec<(String, String)> = shown(functions, &query)
        .into_iter()
        .map(|function| {
            let label = format!("{}  {}", function.name, function.category);
            (function.name.clone(), label)
        })
        .collect();
    let (picking, current) = (this.clone(), chosen.to_string());
    let list = uniform_list("table-wizard-list", rows.len(), move |range, _, _| {
        rows[range]
            .iter()
            .map(|(name, label)| {
                let (picked, name) = (picking.clone(), name.clone());
                let variant = if name == current {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                };
                let id = SharedString::from(format!("table-fn-{name}"));
                div()
                    .w_full()
                    .child(Button::new(id, label.clone()).variant(variant).on_click(
                        move |_, _, cx| {
                            picked.update(cx, |book, cx| book.choose_function(&name, cx));
                        },
                    ))
            })
            .collect::<Vec<_>>()
    })
    .w_full()
    .h_48();
    let mut fields = DescriptionList::new();
    if let Some(detail) = detail {
        fields = fields.item(
            Book::text(cx, "table.formula.about", &[]),
            detail.description.clone(),
        );
        for (parameter, field) in detail.parameters.iter().zip(args) {
            let mut label = parameter.name.clone();
            if !parameter.description.is_empty() {
                label = format!("{label} — {}", parameter.description);
            }
            if parameter.optional {
                label = format!(
                    "{label} ({})",
                    Book::text(cx, "table.formula.optional", &[])
                );
            }
            fields = fields.item(label, div().w_full().max_w_64().child(Input::new(field)));
        }
    }
    let ready = detail.is_some_and(|detail| {
        detail
            .parameters
            .iter()
            .zip(args)
            .all(|(parameter, field)| {
                parameter.optional || !field.read(cx).text().trim().is_empty()
            })
    });
    let insert = Book::text(cx, "table.formula.insert", &[]);
    let picked = this.clone();
    ely_gpui_component::overlays::Dialog::new(
        "table-wizard",
        Book::text(cx, "table.formula.wizard_title", &[]),
        dismiss,
    )
    .child(SearchInput::new("table-wizard-search", search))
    .child(list)
    .child(fields)
    .action(ely_office::cancel(cx))
    .action(move |_| {
        Button::new("table-wizard-insert", insert.clone())
            .variant(ButtonVariant::Primary)
            .disabled(!ready)
            .on_click({
                let picked = picked.clone();
                move |_, _, cx| picked.update(cx, |book, cx| book.insert_function(cx))
            })
    })
}

/// The formula the filled parameters make.
pub fn built(detail: &Detail, args: &[Entity<TextInput>], cx: &App) -> String {
    let mut values: Vec<String> = args
        .iter()
        .map(|field| field.read(cx).text().trim().to_string())
        .collect();
    while values.last().is_some_and(String::is_empty) {
        values.pop();
    }
    format!("={}({})", detail.name, values.join(","))
}
