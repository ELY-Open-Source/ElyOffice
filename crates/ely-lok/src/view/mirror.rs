//! A right-to-left sheet: kernel twips stay, the screen mirrors (#256).

use gpui::{Bounds, Context, Pixels, Point, point};

use super::LokView;

impl LokView {
    /// Whether the view shows its sheet right to left.
    pub fn mirrored(&self) -> bool {
        self.mirrored
    }

    /// Mirrors the view for a right-to-left sheet, or ends it.
    pub fn set_mirrored(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.mirrored == on {
            return;
        }
        log::info!("lok: mirrored {on}");
        self.mirrored = on;
        self.stop_glide();
        // Every tile and the held screen faced the other way.
        self.retire_tiles();
        self.whole = None;
        self.hold = None;
        self.failed.clear();
        cx.notify();
    }

    /// A window point across the view's middle, when mirrored.
    pub(super) fn flip(&self, at: Point<Pixels>) -> Point<Pixels> {
        if !self.mirrored {
            return at;
        }
        let across = self.origin.x + self.origin.x + gpui::px(self.viewport.0);
        point(across - at.x, at.y)
    }

    /// Window bounds across the view's middle, when mirrored.
    pub(super) fn flip_bounds(&self, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
        if !self.mirrored {
            return bounds;
        }
        Bounds {
            origin: point(self.flip(bounds.top_right()).x, bounds.origin.y),
            ..bounds
        }
    }

    /// Screen pixels along x, as the document runs.
    pub(super) fn along_x(&self, dx: f32) -> f32 {
        if self.mirrored { -dx } else { dx }
    }
}
