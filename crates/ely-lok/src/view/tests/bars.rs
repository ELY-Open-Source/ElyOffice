use super::*;
use crate::view::scroll::paged;
use ely_gpui_component::layout::ScrollPlace;

fn at(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
}

/// A 600 px bar showing `shown` of the content.
fn place(shown: f32, passed: f32) -> Option<ScrollPlace> {
    Some(ScrollPlace {
        span: px(600.0),
        shown,
        passed,
    })
}

#[test]
fn a_bar_stands_on_the_page_only_where_its_thumb_does() {
    let room = at(0.0, 0.0, 800.0, 600.0);
    let bar = (px(12.0), px(6.0), px(30.0));
    let right = |pages: &[Bounds<Pixels>], shown, passed| {
        paged(pages, room, bar, [None, place(shown, passed)]).1
    };
    // A narrow page leaves the right bar on the canvas.
    assert!(!right(&[at(200.0, 0.0, 400.0, 600.0)], 0.5, 0.0));
    // A page past both edges lies under both thumbs.
    let wide = [at(-100.0, -50.0, 1200.0, 900.0)];
    assert_eq!(
        paged(&wide, room, bar, [place(0.5, 0.5), place(0.5, 0.5)]),
        (true, true)
    );
    // A thumb above the first page stays on the canvas.
    let low = [at(0.0, 76.0, 800.0, 900.0)];
    assert!(!right(&low, 0.01, 0.0), "the thumb at 0–30");
    assert!(right(&low, 0.01, 1.0), "the thumb at 570–600");
    // A sliver of page under the thumb is not enough.
    assert!(!right(&[at(0.0, 588.0, 800.0, 900.0)], 0.3, 1.0));
    // The thumb's line: 3 px past the track's inner edge.
    assert!(right(&[at(0.0, 0.0, 793.0, 600.0)], 0.5, 0.5));
    assert!(!right(&[at(0.0, 0.0, 790.0, 600.0)], 0.5, 0.5));
    // No bar, no page under it.
    assert_eq!(paged(&wide, room, bar, [None, None]), (false, false));
}

#[test]
fn a_zoomed_page_lies_under_the_right_thumb_and_a_fitted_slide_does_not() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    let bounds = at(10.0, 20.0, 800.0, 600.0);
    let bar = (px(12.0), px(6.0), px(30.0));
    let found = |view: &LokView| {
        let places = [Axis::Horizontal, Axis::Vertical].map(|axis| view.bar_place(axis));
        paged(&view.page_frames(), bounds, bar, places)
    };
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, cx| {
            view.set_zoom(4.0, cx);
            view.prepare(bounds);
            view.scroll.1 = view.extent().1 / 2;
            view.clamp_scroll();
            view.prepare(bounds);
            assert!(found(view).1, "mid page, four times over");
        });
        let deck = crate::client::tests::show::DECK;
        let (view, _) = live_view_of(app, &install, "deck.fodp", deck);
        view.update(app, |view, cx| {
            view.fit_page(cx);
            view.prepare(bounds);
            assert_eq!(found(view), (false, false), "a fitted slide");
        });
    });
}
