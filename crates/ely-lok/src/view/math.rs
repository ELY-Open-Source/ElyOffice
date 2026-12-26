//! Opening a text document's formula in the app's editor (#270).

use gpui::{Context, EventEmitter, Modifiers, MouseButton, MouseDownEvent};

use super::LokView;
use super::input::Input;

/// The user opened the selected formula.
pub struct FormulaOpened;

/// The user double-clicked the selected object.
pub struct ChartOpened;

impl EventEmitter<FormulaOpened> for LokView {}

impl EventEmitter<ChartOpened> for LokView {}

const ESCAPE: i32 = 1281;

/// The selected formula, as last reported.
#[derive(Default)]
pub(super) struct Math {
    selected: bool,
    in_place: bool,
    opened: u64,
    held: bool,
}

impl LokView {
    /// Whether the worker kept the last left press.
    pub(super) fn press_held(&self) -> bool {
        self.math.held
    }

    /// Whether a double click passes the handles by.
    pub(super) fn on_formula(&self, event: &MouseDownEvent) -> bool {
        let Some((x, y, w, h)) = self.graphic.filter(|_| self.shows_formula()) else {
            return false;
        };
        let (left, top) = self.tile_point(event.position);
        event.button == MouseButton::Left
            && event.click_count > 1
            && event.modifiers == Modifiers::none()
            && (x..=x + w).contains(&left)
            && (y..=y + h).contains(&top)
    }

    /// Takes the worker's word on the formula and the press.
    pub(super) fn take_math(&mut self, batch: &crate::Events, cx: &mut Context<Self>) {
        let (selected, in_place, opened) = (batch.formula, batch.in_place, batch.opened);
        let began = in_place && !self.math.in_place;
        let asked = opened != self.math.opened;
        self.math = Math {
            selected,
            in_place,
            opened,
            held: batch.held,
        };
        // The kernel's own in-place edit shows nothing: it ends.
        if began && self.shows_formula() {
            log::info!("lok: a formula opens in the app, not in place");
            self.began_in_place();
            self.send(Input::Key {
                char_code: 0,
                key_code: ESCAPE,
            });
        }
        if asked || began && self.shows_formula() {
            cx.emit(FormulaOpened);
        }
    }

    /// Whether a sheet double click may open a chart.
    pub(super) fn on_chart(&self, event: &MouseDownEvent) -> bool {
        self.doc.is_sheet()
            && event.button == MouseButton::Left
            && event.click_count > 1
            && event.modifiers == Modifiers::none()
    }

    /// Whether a text document has a formula selected.
    fn shows_formula(&self) -> bool {
        self.math.selected && !self.doc.is_sheet() && !self.doc.is_deck()
    }

    #[cfg(test)]
    pub(super) fn math_selected(&self) -> bool {
        self.math.selected
    }

    #[cfg(test)]
    pub(super) fn math_in_place(&self) -> bool {
        self.math.in_place
    }
}
