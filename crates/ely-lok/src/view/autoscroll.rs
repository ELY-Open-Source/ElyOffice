//! The middle button's scroll over a text document (#267).

use ely_ui::autoscroll::{Autoscroll, ON};
use gpui::{AnyElement, Context, Pixels, Point, Window};

use super::LokView;

impl LokView {
    /// Whether the middle button scrolls: text documents only.
    pub(super) fn autoscrolls(&self) -> bool {
        ON && !self.doc.is_sheet() && !self.doc.is_deck()
    }

    pub(super) fn start_autoscroll(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.scroll_limits().0.1 == 0 {
            return log::info!("lok: nothing to autoscroll");
        }
        self.stop_glide();
        self.autoscroll = Some(Autoscroll::start(
            at,
            |view| &mut view.autoscroll,
            window,
            cx,
        ));
        cx.notify();
    }

    /// Moves the scroll on; true while more remains.
    pub(super) fn autoscroll_on(&mut self) -> bool {
        if self.autoscroll.is_none() {
            return false;
        }
        let (now, y) = (self.now(), self.scroll.1);
        let place = (f64::from(y), f64::from(self.scroll_limits().0.1));
        let step = (self.autoscroll.as_mut()).and_then(|auto| auto.step(now, place));
        let Some(by) = step else {
            return false;
        };
        if by != 0.0 {
            self.stop_glide();
            self.scroll.1 = y.saturating_add(self.geom.twips_of(by));
            self.clamp_scroll();
            // Known at once here, whoever scrolls next.
            if self.scroll.1 != y
                && let Some(auto) = self.autoscroll.as_mut()
            {
                auto.moved();
            }
        }
        true
    }

    pub(super) fn autoscroll_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let auto = self.autoscroll.as_ref()?;
        Some(auto.layer(self.origin, |view| &mut view.autoscroll, cx))
    }
}
