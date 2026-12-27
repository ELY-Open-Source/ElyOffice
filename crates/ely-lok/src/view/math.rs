//! Opening a text document's formula in the app's editor (#270).

use gpui::{Context, EventEmitter, Modifiers, MouseButton, MouseDownEvent};

use super::LokView;
use super::input::Input;

/// The user opened the selected formula.
pub struct FormulaOpened;

/// A sheet's selected chart was double-clicked.
pub struct ChartOpened;

impl EventEmitter<FormulaOpened> for LokView {}

impl EventEmitter<ChartOpened> for LokView {}

const ESCAPE: i32 = 1281;

/// The selected formula, as last reported.
#[derive(Default)]
pub(super) struct Math {
    selected: bool,
    chart: bool,
    in_place: bool,
    opened: u64,
    held: bool,
    /// The left press opened a chart; its release goes nowhere.
    opening: bool,
}

impl LokView {
    /// Whether the worker kept the last left press.
    pub(super) fn press_held(&self) -> bool {
        self.math.held
    }

    /// Whether a double click passes the handles by.
    pub(super) fn on_formula(&self, event: &MouseDownEvent) -> bool {
        self.shows_formula() && self.twice_on_object(event)
    }

    /// Whether a left press opens a sheet's selected chart.
    pub(super) fn opens_chart(&mut self, event: &MouseDownEvent) -> bool {
        self.math.opening = self.math.chart && self.doc.is_sheet() && self.twice_on_object(event);
        self.math.opening
    }

    /// Whether the press that opened a chart ends here.
    pub(super) fn ends_opening(&mut self) -> bool {
        std::mem::take(&mut self.math.opening)
    }

    /// A plain left double click on the selected object.
    fn twice_on_object(&self, event: &MouseDownEvent) -> bool {
        let Some((x, y, w, h)) = self.graphic else {
            return false;
        };
        // The frame is in print twips.
        let (left, top) = self.doc_point(event.position);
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
            chart: batch.chart,
            in_place,
            opened,
            held: batch.held,
            opening: self.math.opening,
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
