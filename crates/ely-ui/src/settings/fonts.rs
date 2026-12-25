//! Fonts the user picks for documents (#261, #264).

use std::{collections::BTreeMap, rc::Rc};

use ely_gpui_component::forms::{Choice, Combobox, TextInput};
use ely_platform::settings::{FONT_PICKS, SHEET_FONT};
use gpui::{App, IntoElement, RenderOnce, SharedString, Window};
use serde_json::Value;

use super::picks::{pick, waiting};
use crate::i18n::text;

mod names;

#[cfg(any(test, feature = "test-support"))]
pub use names::set_names_of;
pub use names::{choice, need_names, read_names};

/// What draws each missing font, a pick being saved included.
pub fn picks(cx: &App) -> BTreeMap<String, String> {
    match waiting(FONT_PICKS, cx) {
        Some(picks) => (picks.as_object().into_iter().flatten())
            .filter_map(|(font, family)| Some((font.clone(), family.as_str()?.to_string())))
            .collect(),
        None => super::current(cx).font_picks.clone(),
    }
}

/// Draws `font`, where missing, in `family`; none is automatic.
pub fn set_pick(font: &str, family: Option<&str>, cx: &mut App) {
    let mut picks = picks(cx);
    match family {
        Some(family) => picks.insert(font.into(), family.into()),
        None => picks.remove(font),
    };
    pick(FONT_PICKS, serde_json::json!(picks), cx);
}

/// New workbooks' and text imports' font; empty is automatic.
pub fn sheet(cx: &App) -> String {
    match waiting(SHEET_FONT, cx) {
        Some(Value::String(family)) => family,
        _ => super::current(cx).sheet_font.clone(),
    }
}

pub fn set_sheet(family: Option<&str>, cx: &mut App) {
    pick(SHEET_FONT, Value::from(family.unwrap_or_default()), cx);
}

type Picked = Rc<dyn Fn(Option<&str>, &mut App)>;
type Opened = Rc<dyn Fn(&mut App)>;

/// The families in a searchable list, "Automatic" first.
#[derive(IntoElement)]
pub struct FontBox {
    id: SharedString,
    label: SharedString,
    families: Vec<SharedString>,
    chosen: Option<SharedString>,
    on_pick: Picked,
    on_open: Option<Opened>,
}

impl FontBox {
    /// `label` names it to assistive tech.
    pub fn new(
        id: impl Into<SharedString>,
        label: SharedString,
        families: Vec<SharedString>,
        on_pick: impl Fn(Option<&str>, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label,
            families,
            chosen: None,
            on_pick: Rc::new(on_pick),
            on_open: None,
        }
    }

    pub fn chosen(mut self, family: Option<impl Into<SharedString>>) -> Self {
        self.chosen = family.map(Into::into);
        self
    }

    /// Runs as the list opens, to read the families again.
    pub fn on_open(mut self, handler: impl Fn(&mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for FontBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        need_names(cx);
        let input = window.use_keyed_state(
            SharedString::from(format!("{}-input", self.id)),
            cx,
            TextInput::new,
        );
        if input.read(cx).label_text() != &self.label {
            input.update(cx, |input, cx| input.set_label(self.label, cx));
        }
        // A family since removed still shows as chosen.
        let gone = self
            .chosen
            .iter()
            .filter(|chosen| !self.families.contains(chosen));
        let choices = std::iter::once(Choice::new("", text(cx, "office.props.automatic", &[])))
            .chain(gone.chain(&self.families).map(|family| choice(family, cx)))
            .collect::<Vec<_>>();
        let on_pick = self.on_pick;
        let list = Combobox::new(self.id, &input, choices)
            .selected(self.chosen.clone().unwrap_or_default())
            .on_change(move |family, _, cx| {
                on_pick(
                    Some(family.as_ref()).filter(|family| !family.is_empty()),
                    cx,
                )
            });
        let on_open = self.on_open;
        list.on_open(move |cx| {
            read_names(cx);
            if let Some(on_open) = &on_open {
                on_open(cx);
            }
        })
    }
}
