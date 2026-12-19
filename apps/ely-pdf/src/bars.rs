//! The page stack's scrollbars (#84).

use ely_gpui_component::layout::{ScrollModel, ScrollPlace, ScrollSource, Scrollbar};
use gpui::{App, Axis, Bounds, Entity, Hsla, Pixels, Point, ScrollHandle, point};
use std::rc::Rc;

use crate::view::PdfView;

/// The view's scroll; a drag leaves the kept place.
struct Bar(Entity<PdfView>);

impl ScrollModel for Bar {
    fn place(&self, axis: Axis, cx: &App) -> Option<ScrollPlace> {
        place(&self.0.read(cx).scroll, axis)
    }

    fn set(&self, axis: Axis, ratio: f32, cx: &mut App) {
        self.0.update(cx, |view, cx| {
            view.forget_place();
            let (max, current) = (view.scroll.max_offset(), view.scroll.offset());
            view.scroll.set_offset(match axis {
                Axis::Vertical => point(current.x, -(max.y * ratio)),
                Axis::Horizontal => point(-(max.x * ratio), current.y),
            });
            cx.notify();
        });
    }

    fn offset(&self, cx: &App) -> Point<Pixels> {
        self.0.read(cx).scroll.offset()
    }
}

/// Where a bar along `axis` stands over `handle`'s view.
pub(crate) fn place(handle: &ScrollHandle, axis: Axis) -> Option<ScrollPlace> {
    let (view, max, offset) = (handle.bounds().size, handle.max_offset(), handle.offset());
    let (span, reach, scrolled) = match axis {
        Axis::Vertical => (view.height, max.y, -offset.y),
        Axis::Horizontal => (view.width, max.x, -offset.x),
    };
    (reach > Pixels::ZERO).then(|| ScrollPlace {
        span,
        shown: span / (span + reach),
        passed: (scrolled / reach).clamp(0.0, 1.0),
    })
}

/// Both bars; over a page, each stands out on `paper`.
pub(crate) fn bars(view: &Entity<PdfView>, paper: Hsla, paged: (bool, bool)) -> [Scrollbar; 2] {
    let kept: Rc<dyn ScrollModel> = Rc::new(Bar(view.clone()));
    let on = |bar: Scrollbar, paged: bool| if paged { bar.over(paper) } else { bar };
    [
        on(
            Scrollbar::new(
                "pdf-bar-x",
                ScrollSource::Model(kept.clone()),
                Axis::Horizontal,
            ),
            paged.0,
        ),
        on(
            Scrollbar::new("pdf-bar-y", ScrollSource::Model(kept), Axis::Vertical),
            paged.1,
        ),
    ]
}

/// Whether pages lie under most of each thumb: bottom, right.
pub(crate) fn paged(
    pages: &[Bounds<Pixels>],
    room: Bounds<Pixels>,
    (track, thickness, least): (Pixels, Pixels, Pixels),
    places: [Option<ScrollPlace>; 2],
) -> (bool, bool) {
    let on = |place: &Option<ScrollPlace>, axis: Axis| {
        let Some(place) = place else {
            return false;
        };
        // Where the bar lays the thumb.
        let length = (place.span * place.shown).max(least).min(place.span);
        let start = (place.span - length) * place.passed;
        // The bar centres its thumb in the track.
        let middle = track.max(thickness) / 2.0;
        let (line, from) = match axis {
            Axis::Horizontal => (room.bottom() - middle, room.left()),
            Axis::Vertical => (room.right() - middle, room.top()),
        };
        let (a, b) = (from + start, from + start + length);
        let covered = pages.iter().fold(Pixels::ZERO, |sum, p| {
            let ((low, high), (lo, hi)) = match axis {
                Axis::Horizontal => ((p.top(), p.bottom()), (p.left(), p.right())),
                Axis::Vertical => ((p.left(), p.right()), (p.top(), p.bottom())),
            };
            match low <= line && line <= high {
                true => sum + (hi.min(b) - lo.max(a)).max(Pixels::ZERO),
                false => sum,
            }
        });
        covered * 2.0 >= length
    };
    (
        on(&places[0], Axis::Horizontal),
        on(&places[1], Axis::Vertical),
    )
}
