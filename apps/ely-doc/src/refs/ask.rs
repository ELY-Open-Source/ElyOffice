//! The one-line prompts of the Insert menu.

use ely_gpui_component::overlays::PromptDialog;
use gpui::{App, Entity, SharedString, Window};

use super::Ask;
use crate::actions::Over;
use crate::docs::Docs;
use ely_gpui_component::forms::TextInput;

/// The one-line prompt for `ask`.
pub fn ask_dialog(
    this: Entity<Docs>,
    (ask, field, over): (&Ask, &Entity<TextInput>, &Over),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> PromptDialog {
    let text = |key: &str| Docs::text(cx, key, &[]);
    let (title, label) = match ask {
        Ask::Bookmark(_) => ("doc.bookmark.title", "doc.bookmark.name"),
        Ask::Caption(_) => ("doc.caption.title", "doc.caption.text"),
        Ask::Formula(true) => ("doc.formula.edit", "doc.formula.text"),
        Ask::Formula(false) => ("doc.formula.title", "doc.formula.text"),
        Ask::Comment => ("doc.comment.title", "doc.comment.text"),
        Ask::Watermark => ("doc.watermark.title", "doc.watermark.text"),
        Ask::Number => ("doc.number.title", "doc.number.value"),
    };
    let submit = match ask {
        Ask::Formula(true) => text("doc.formula.apply"),
        Ask::Number => text("doc.number.apply"),
        _ => text("doc.insert.insert"),
    };
    let reasons: Vec<(&str, SharedString)> = [
        "doc.bookmark.empty",
        "doc.bookmark.taken",
        "doc.caption.empty",
        "doc.formula.empty",
        "doc.comment.empty",
        "doc.watermark.empty",
        "doc.number.invalid",
    ]
    .into_iter()
    .map(|key| (key, text(key)))
    .collect();
    let (asked, ask, over) = (ask.clone(), ask.clone(), over.clone());
    PromptDialog::new(SharedString::from(format!("doc-ask-{}", over.opened)), text(title), field, dismiss)
        .label(text(label))
        .submit(submit)
        .check(move |value| {
            refuse(&asked, value.trim()).map_err(|key| {
                let (_, why) = reasons
                    .iter()
                    .find(|(known, _)| *known == key)
                    .expect("a reason");
                why.clone()
            })
        })
        .on_submit(move |value, _, cx| {
            let value = value.trim().to_string();
            this.update(cx, |docs, cx| docs.answer(&ask, &value, &over, cx))
        })
}

/// Why a prompt's answer cannot go, by message key.
pub(super) fn refuse(ask: &Ask, value: &str) -> Result<(), &'static str> {
    if let Ask::Number = ask {
        return crate::numbering::refuse(value).map_or(Ok(()), Err);
    }
    if let Ask::Bookmark(taken) = ask
        && taken.iter().any(|name| name == value)
    {
        return Err("doc.bookmark.taken");
    }
    if !value.is_empty() {
        return Ok(());
    }
    Err(match ask {
        Ask::Bookmark(_) => "doc.bookmark.empty",
        Ask::Caption(_) => "doc.caption.empty",
        Ask::Formula(_) => "doc.formula.empty",
        Ask::Comment => "doc.comment.empty",
        Ask::Watermark => "doc.watermark.empty",
        Ask::Number => "doc.number.invalid",
    })
}
