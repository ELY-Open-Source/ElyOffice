//! Hyperlinks, cell notes, and row/column outlines.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::DescriptionList,
    forms::{Input, TextInput},
    overlays::Dialog as Card,
};
use ely_office::prelude::*;
use gpui::{
    App, AppContext as _, Context, Div, Entity, InteractiveElement as _, Menu, MenuItem,
    ParentElement as _, Styled as _, Window, actions, div,
};

use crate::book::Book;
use crate::dialog::Dialog;

actions!(
    table,
    [
        InsertLink,
        RemoveLink,
        InsertNote,
        DeleteNote,
        ShowNote,
        HideNote,
        GroupOutline,
        UngroupOutline,
        ShowOutline,
        HideOutline,
        ClearOutline
    ]
);

/// Text fields for the hyperlink dialog.
pub struct LinkFields {
    pub text: Entity<TextInput>,
    pub url: Entity<TextInput>,
}

/// Insert menu entries for hyperlinks and cell notes.
pub fn insert_items(cx: &App) -> [MenuItem; 8] {
    let label = |key: &str| Book::text(cx, key, &[]);
    [
        MenuItem::separator(),
        MenuItem::action(label("table.link.insert"), InsertLink),
        MenuItem::action(label("table.link.remove"), RemoveLink),
        MenuItem::separator(),
        MenuItem::action(label("table.note.insert"), InsertNote),
        MenuItem::action(label("table.note.delete"), DeleteNote),
        MenuItem::action(label("table.note.show"), ShowNote),
        MenuItem::action(label("table.note.hide"), HideNote),
    ]
}

/// Outline submenu for grouping and collapsing rows or columns.
pub fn outline_menu(cx: &App) -> MenuItem {
    let label = |key: &str| Book::text(cx, key, &[]);
    MenuItem::submenu(Menu::new(label("table.outline.menu")).items([
        MenuItem::action(label("table.outline.group"), GroupOutline),
        MenuItem::action(label("table.outline.ungroup"), UngroupOutline),
        MenuItem::separator(),
        MenuItem::action(label("table.outline.show"), ShowOutline),
        MenuItem::action(label("table.outline.hide"), HideOutline),
        MenuItem::separator(),
        MenuItem::action(label("table.outline.clear"), ClearOutline),
    ]))
}

pub fn bind(root: Div, cx: &mut Context<Book>) -> Div {
    root.on_action(cx.listener(|book, _: &InsertLink, window, cx| book.ask_link(window, cx)))
        .on_action(
            cx.listener(|book, _: &RemoveLink, _, cx| book.run_active("link.remove", &[], cx)),
        )
        .on_action(cx.listener(|book, _: &InsertNote, window, cx| book.ask_note(window, cx)))
        .on_action(
            cx.listener(|book, _: &DeleteNote, _, cx| book.run_active("note.delete", &[], cx)),
        )
        .on_action(cx.listener(|book, _: &ShowNote, _, cx| book.run_active("note.show", &[], cx)))
        .on_action(cx.listener(|book, _: &HideNote, _, cx| book.run_active("note.hide", &[], cx)))
        .on_action(cx.listener(|book, _: &GroupOutline, _, cx| book.outline("outline.group", cx)))
        .on_action(
            cx.listener(|book, _: &UngroupOutline, _, cx| book.outline("outline.ungroup", cx)),
        )
        .on_action(
            cx.listener(|book, _: &ShowOutline, _, cx| book.run_active("outline.show", &[], cx)),
        )
        .on_action(
            cx.listener(|book, _: &HideOutline, _, cx| book.run_active("outline.hide", &[], cx)),
        )
        .on_action(
            cx.listener(|book, _: &ClearOutline, _, cx| book.run_active("outline.clear", &[], cx)),
        )
}

/// Columns when every marked range spans whole columns.
fn axis(marks: &ely_lok::sheet::Marks) -> &'static str {
    let whole = |range: &[u32; 5]| range[2] == 0 && range[4] == marks.max_row;
    if marks.ranges.iter().all(whole) {
        "C"
    } else {
        "R"
    }
}

impl Book {
    /// Groups rows, or whole marked columns.
    pub(crate) fn outline(&mut self, id: &'static str, cx: &mut Context<Self>) {
        let Some(tab) = self.core.active() else {
            return self.warn_key("command.blocked.no_document", cx);
        };
        self.ask_in(
            tab,
            crate::cells::seen_marks,
            move |book, read, _, cx| match read {
                Ok((read, marks)) => {
                    let along = axis(&marks).to_string();
                    book.run_read(tab, read, vec![(id, vec![along])], cx);
                }
                Err(error) => book.engine_failed(&error.to_string(), cx),
            },
            cx,
        );
    }
    /// Opens the hyperlink dialog prefilled from the active cell.
    pub(crate) fn ask_link(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return self.warn_key("command.blocked.no_document", cx);
        };
        // Only a lone cell's text names the link.
        self.ask_in(
            id,
            |worker, doc| {
                let (read, marks) = crate::cells::seen_marks(worker, doc)?;
                let lone = matches!(marks.ranges.as_slice(), [[_, c1, r1, c2, r2]] if c1 == c2 && r1 == r2);
                let current = if lone { doc.selection_text(worker)? } else { String::new() };
                Ok((read, current))
            },
            move |book, read, window, cx| {
                let (read, current) = match read {
                    Ok(read) => read,
                    Err(error) => return book.engine_failed(&error.to_string(), cx),
                };
                let text = cx.new(|cx| {
                    let mut input = TextInput::new(window, cx).label(Book::text(cx, "table.link.text", &[]));
                    input.set_text(current.trim_end_matches(['\r', '\n']), cx);
                    input
                });
                let url = cx.new(|cx| TextInput::new(window, cx).label(Book::text(cx, "table.link.url", &[])).placeholder("https://"));
                book.open_dialog(Dialog::Link { tab: id, read, fields: Box::new(LinkFields { text, url }) });
                cx.notify();
            },
            cx,
        );
    }

    /// Inserts the hyperlink from the open dialog.
    pub(crate) fn link_asked(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Link { tab, read, fields }) = &self.dialog else {
            return;
        };
        let url = fields.url.read(cx).text().trim().to_string();
        if url.is_empty() {
            return self.warn_key("table.link.empty", cx);
        }
        let text = fields.text.read(cx).text().trim().to_string();
        let shown = if text.is_empty() { url.clone() } else { text };
        let (tab, read) = (*tab, read.clone());
        self.dialog = None;
        cx.notify();
        self.run_read(tab, read, vec![("link.insert", vec![shown, url])], cx);
    }

    /// Opens the cell note dialog.
    pub(crate) fn ask_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return self.warn_key("command.blocked.no_document", cx);
        };
        let field = cx.new(|cx| {
            TextInput::new(window, cx)
                .multi_line(3, 6)
                .label(Book::text(cx, "table.note.label", &[]))
        });
        self.open_dialog(Dialog::Note { tab: id, field });
        cx.notify();
    }

    /// Inserts the cell note from the open dialog.
    pub(crate) fn note_asked(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Note { tab, field }) = &self.dialog else {
            return;
        };
        let text = field.read(cx).text().trim().to_string();
        if text.is_empty() {
            return self.warn_key("table.note.empty", cx);
        }
        let tab = *tab;
        self.dialog = None;
        cx.notify();
        self.run_in(Some(tab), "comment.insert", &[&text], cx);
    }
}

pub fn link_dialog(
    this: Entity<Book>,
    fields: &LinkFields,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let label = |key: &str| Book::text(cx, key, &[]);
    let rows = DescriptionList::new()
        .item(
            label("table.link.text"),
            div().w_full().max_w_64().child(Input::new(&fields.text)),
        )
        .item(
            label("table.link.url"),
            div().w_full().max_w_64().child(Input::new(&fields.url)),
        );
    let go = label("table.link.apply");
    Card::new("table-link", label("table.link.title"), dismiss)
        .child(rows)
        .action(ely_office::cancel(cx))
        .action(move |_| {
            Button::new("table-link-go", go)
                .variant(ButtonVariant::Primary)
                .on_click(move |_, _, cx| this.update(cx, |book, cx| book.link_asked(cx)))
        })
}

pub fn note_dialog(
    this: Entity<Book>,
    field: &Entity<TextInput>,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let label = |key: &str| Book::text(cx, key, &[]);
    let go = label("table.note.apply");
    Card::new("table-note", label("table.note.title"), dismiss)
        .child(div().w_full().max_w_80().child(Input::new(field)))
        .action(ely_office::cancel(cx))
        .action(move |_| {
            Button::new("table-note-go", go)
                .variant(ButtonVariant::Primary)
                .on_click(move |_, _, cx| this.update(cx, |book, cx| book.note_asked(cx)))
        })
}
