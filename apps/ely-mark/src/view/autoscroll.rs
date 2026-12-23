//! The middle button's scroll over the text (#267).

use ely_ui::autoscroll::{Autoscroll, ON};
use gpui::{AnyElement, Context, MouseDownEvent, Pixels, Window, px};

use super::MarkView;

impl MarkView {
    pub(super) fn start_autoscroll(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !ON || self.document.read(cx).scrolled(cx).1 == Pixels::ZERO {
            return log::info!("mark: nothing to autoscroll");
        }
        self.autoscroll = Some(Autoscroll::start(
            event.position,
            |view| &mut view.autoscroll,
            window,
            cx,
        ));
        cx.notify();
    }

    /// Moves the scroll to now; asks the next frame.
    pub(super) fn autoscroll_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.autoscroll.is_none() {
            return;
        }
        let now = cx.background_executor().now();
        let (y, end) = self.document.read(cx).scrolled(cx);
        let place = (f32::from(y).into(), f32::from(end).into());
        let step = (self.autoscroll.as_mut()).and_then(|auto| auto.step(now, place));
        let Some(by) = step else {
            return;
        };
        if by != 0.0 && y + px(by) == y {
            // Far down a source, f32 holds no single pixel.
            if let Some(auto) = self.autoscroll.as_mut() {
                auto.keep(by);
            }
        } else if by != 0.0 {
            let after = self.document.update(cx, |document, cx| {
                document.scroll_by(px(by), cx);
                document.scrolled(cx).0
            });
            // Known at once here, whoever scrolls next; less is rounding.
            if (after - y).abs() >= px(0.5)
                && let Some(auto) = self.autoscroll.as_mut()
            {
                auto.moved();
            }
        }
        cx.on_next_frame(window, |_, _, cx| cx.notify());
    }

    pub(super) fn autoscroll_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let auto = self.autoscroll.as_ref()?;
        Some(auto.layer(self.origin, |view| &mut view.autoscroll, cx))
    }

    /// Drawn no more: a scroll under way ends.
    pub fn hide(&mut self) {
        self.autoscroll = None;
    }
}

#[cfg(test)]
mod tests;
