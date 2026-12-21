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
        let now = self.now();
        let Some(by) = self.autoscroll.as_mut().and_then(|auto| auto.step(now)) else {
            return false;
        };
        if by == 0.0 {
            return true;
        }
        self.stop_glide();
        let before = self.scroll;
        self.scroll.1 = before.1.saturating_add(self.geom.twips_of(by));
        self.clamp_scroll();
        // At an end no more frames are asked.
        if self.scroll == before
            && let Some(auto) = self.autoscroll.as_mut()
        {
            auto.stand();
            return false;
        }
        true
    }

    pub(super) fn autoscroll_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let auto = self.autoscroll.as_ref()?;
        Some(auto.layer(self.origin, |view| &mut view.autoscroll, cx))
    }
}
