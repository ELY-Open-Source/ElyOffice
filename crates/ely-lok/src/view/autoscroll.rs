//! The middle button's scroll over texts and sheets (#267).

use ely_ui::autoscroll::{Autoscroll, ON};
use gpui::{AnyElement, Context, Pixels, Point, Window};

use super::LokView;

impl LokView {
    /// Whether the middle button scrolls; slides turn instead.
    pub(super) fn autoscrolls(&self) -> bool {
        ON && !self.doc.is_deck()
    }

    /// Whether a middle click's scroll is under way.
    pub fn autoscrolling(&self) -> bool {
        self.autoscroll.is_some()
    }

    /// The upper or lower panes' scroll down, and its end.
    fn down(&self, upper: bool) -> (i32, i32) {
        let ((_, main), (_, first)) = self.scroll_limits();
        match self.split.filter(|_| upper) {
            Some(split) => (split.first.1, first),
            None => (self.scroll.1, main),
        }
    }

    pub(super) fn start_autoscroll(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.down(self.first_panes(at).1).1 == 0 {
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
        let Some(auto) = self.autoscroll.as_ref() else {
            return false;
        };
        let (now, upper) = (self.now(), self.first_panes(auto.from()).1);
        let (y, end) = self.down(upper);
        let place = (f64::from(y), f64::from(end));
        let step = (self.autoscroll.as_mut()).and_then(|auto| auto.step(now, place));
        let Some(by) = step else {
            return false;
        };
        if by != 0.0 {
            self.stop_glide();
            let to = y.saturating_add(self.geom.twips_of(by));
            match self.split.as_mut().filter(|_| upper) {
                Some(split) => split.first.1 = to,
                None => self.scroll.1 = to,
            }
            self.clamp_scroll();
            // Known at once here, whoever scrolls next.
            if self.down(upper).0 != y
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
