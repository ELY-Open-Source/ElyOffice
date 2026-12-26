//! The function wizard (TABLE-03).

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::DescriptionList,
    forms::{Input, SearchInput, TextInput},
};
use ely_lok::sheet::{Detail, Function};
use gpui::{App, Entity, ParentElement as _, SharedString, Styled as _, Window, div};

use crate::book::Book;

/// Functions whose names contain the search, at most twelve.
fn shown<'a>(functions: &'a [Function], search: &str) -> Vec<&'a Function> {
    let needle = search.trim().to_ascii_uppercase();
    functions
        .iter()
        .filter(|function| {
            needle.is_empty() || function.name.to_ascii_uppercase().contains(&needle)
        })
        .take(12)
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
    let mut list = div().flex().flex_col().gap_1();
    for function in shown(functions, &query) {
        let name = function.name.clone();
        let picked = this.clone();
        let label = format!("{}  {}", function.name, function.category);
        list = list.child(
            Button::new(SharedString::from(format!("table-fn-{name}")), label)
                .variant(if name == chosen {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(move |_, _, cx| {
                    let name = name.clone();
                    picked.update(cx, |book, cx| book.choose_function(&name, cx));
                }),
        );
    }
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
