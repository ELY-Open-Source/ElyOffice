//! The cells' default font, on the settings' documents page (#261).

use std::{cell::OnceCell, rc::Rc};

use ely_gpui_component::settings::SettingsRow;
use ely_ui::{
    i18n::text,
    settings::fonts::{self, FontBox},
};
use gpui::{App, IntoElement as _, ParentElement as _, SharedString, Styled as _, div};

/// Lists the system's families, read as the page first draws.
pub(crate) fn settings_row(cx: &mut App) {
    let families: OnceCell<Vec<SharedString>> = OnceCell::new();
    let rows = move |cx: &App| {
        let label = text(cx, "table.settings.font", &[]);
        let list = FontBox::new(
            "table-settings-font",
            label.clone(),
            families.get_or_init(|| installed(cx)).clone(),
            fonts::set_sheet,
        )
        .chosen(Some(fonts::sheet(cx)).filter(|family| !family.is_empty()));
        vec![
            SettingsRow::new(label)
                .description(text(cx, "table.settings.font.hint", &[]))
                .control(div().w_64().child(list))
                .into_any_element(),
        ]
    };
    ely_ui::settings::add_document_rows(Rc::new(rows), cx);
}

fn installed(cx: &App) -> Vec<SharedString> {
    let names = cx.text_system().all_font_names().into_iter();
    (names.filter(|family| !family.starts_with('.')))
        .map(Into::into)
        .collect()
}
