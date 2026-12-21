//! The middle button's scroll over the pages (#267).

use ely_ui::autoscroll::{Autoscroll, ON};
use gpui::{AnyElement, Context, Pixels, Point, Window, point, px};

use crate::view::PdfView;

impl PdfView {
    pub(crate) fn start_autoscroll(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus, cx);
        if !ON || self.spot().1.1 == 0.0 {
            return log::info!("pdf: nothing to autoscroll");
        }
        self.stop_glide(cx);
        self.autoscroll = Some(Autoscroll::start(
            at,
            |view| &mut view.autoscroll,
            window,
            cx,
        ));
        cx.notify();
    }

    /// Moves the scroll to now; asks the next frame.
    pub(crate) fn autoscroll_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.autoscroll.is_none() {
            return;
        }
        let now = cx.background_executor().now();
        let ((x, y), (_, end)) = self.spot();
        let Some(auto) = self.autoscroll.as_mut() else {
            return;
        };
        // gpui cut the last write to the end it painted.
        auto.painted(self.scroll.max_offset().y.into());
        let Some(by) = auto.step(now, (y.into(), end.into())) else {
            return;
        };
        if y + by == y {
            // Far down, f32 holds no single pixel.
            auto.keep(by);
        } else {
            let to = (y + by).clamp(0.0, end);
            auto.wrote(y, to);
            self.forget_place();
            self.scroll.set_offset(point(px(-x), px(-to)));
        }
        cx.on_next_frame(window, |_, _, cx| cx.notify());
    }

    pub(crate) fn autoscroll_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let auto = self.autoscroll.as_ref()?;
        Some(auto.layer(self.room.origin, |view| &mut view.autoscroll, cx))
    }
}
