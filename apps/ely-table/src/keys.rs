//! ElyTable's window keys.

use ely_gpui_component::secondary;
use ely_ui::commands;
use gpui::{App, KeyBinding};

/// Binds the workbook's keys.
pub fn bind(cx: &mut App) {
    let context = Some(commands::CONTEXT);
    cx.bind_keys([
        KeyBinding::new(secondary!("f"), ely_office::FindReplace, context),
        KeyBinding::new(secondary!("t"), crate::table_style::FormatTable, context),
        KeyBinding::new(secondary!("shift-v"), crate::data::PasteValues, context),
        KeyBinding::new(
            secondary!("shift-u"),
            crate::bars::ToggleFormulaBar,
            context,
        ),
        KeyBinding::new(secondary!("`"), crate::view::ToggleFormulas, context),
        // Windows reports Ctrl+Shift+` as "~".
        KeyBinding::new(secondary!("~"), crate::view::ToggleFormulas, context),
        KeyBinding::new(secondary!("k"), crate::annotate::InsertLink, context),
        KeyBinding::new("alt-shift-right", crate::annotate::GroupOutline, context),
        KeyBinding::new("alt-shift-left", crate::annotate::UngroupOutline, context),
    ]);
    crate::bars::bind_keys(cx);
    ely_office::bind_zoom_keys(cx);
    ely_office::bind_undo_keys(cx);
}
