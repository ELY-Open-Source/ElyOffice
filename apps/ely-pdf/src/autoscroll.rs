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
        let now = cx.background_executor().now();
        let Some(by) = self.autoscroll.as_mut().and_then(|auto| auto.step(now)) else {
            return;
        };
        if by != 0.0 {
            self.forget_place();
            let ((x, y), (_, end)) = self.spot();
            let to = (y + by).clamp(0.0, end);
            // At an end no more frames are asked.
            if to == y
                && let Some(auto) = self.autoscroll.as_mut()
            {
                return auto.stand();
            }
            self.scroll.set_offset(point(px(-x), px(-to)));
        }
        cx.on_next_frame(window, |_, _, cx| cx.notify());
    }

    pub(crate) fn autoscroll_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let auto = self.autoscroll.as_ref()?;
        Some(auto.layer(self.room.origin, |view| &mut view.autoscroll, cx))
    }
}
