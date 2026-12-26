//! Step evaluation of the current formula (TABLE-04).

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::DescriptionList,
};
use ely_lok::sheet::Step;
use gpui::{App, Entity, ParentElement as _, Window};

use crate::book::Book;

pub fn evaluate_dialog(
    this: Entity<Book>,
    step: &Step,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> ely_gpui_component::overlays::Dialog {
    let fields = DescriptionList::new()
        .item(
            Book::text(cx, "table.formula.shown", &[]),
            step.formula.clone(),
        )
        .item(Book::text(cx, "table.formula.next", &[]), step.next.clone())
        .item(
            Book::text(cx, "table.formula.value", &[]),
            step.value.clone(),
        );
    let done = step.done;
    let label = Book::text(cx, "table.formula.step", &[]);
    ely_gpui_component::overlays::Dialog::new(
        "table-evaluate",
        Book::text(cx, "table.formula.evaluate_title", &[]),
        dismiss,
    )
    .child(fields)
    .action(ely_office::cancel(cx))
    .action(move |_| {
        let this = this.clone();
        let label = label.clone();
        Button::new("table-evaluate-step", label)
            .variant(ButtonVariant::Primary)
            .disabled(done)
            .on_click(move |_, _, cx| this.update(cx, |book, cx| book.step_formula(cx)))
    })
}
