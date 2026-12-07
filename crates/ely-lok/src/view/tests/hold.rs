//! Back's hold: only typing or a click lets go.

use super::*;

#[test]
fn back_holds_through_a_wheel_until_typing() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, cx| {
            view.viewport = (800.0, 200.0);
            let far = Some((1418, view.doc_size.1 - 600, 1, 276));
            let batch = || crate::Events {
                cursor: far,
                ..crate::Events::default()
            };
            let here = view.view_place();
            view.return_to(here, cx);
            view.scroll_by(0.0, 10.0, cx);
            let wheeled = view.scroll.1;
            view.apply_batch(batch(), None, cx);
            assert_eq!(
                view.scroll.1, wheeled,
                "a late report after a wheel stays put"
            );
            view.send(crate::view::input::Input::Text {
                text: "x".into(),
                ends: true,
            });
            view.apply_batch(
                crate::Events {
                    cursor: Some((1418, view.doc_size.1 - 300, 1, 276)),
                    ..crate::Events::default()
                },
                None,
                cx,
            );
            assert!(view.scroll.1 > wheeled, "typing lets the cursor lead again");
            // Plain Enter is a completion key; it lets go too.
            let here = view.view_place();
            view.return_to(here, cx);
            let held = view.scroll.1;
            view.send(crate::view::input::Input::Complete {
                name: None,
                key: Some((13, 1280)),
            });
            view.apply_batch(
                crate::Events {
                    cursor: Some((1418, 300, 1, 276)),
                    ..crate::Events::default()
                },
                None,
                cx,
            );
            assert!(view.scroll.1 < held, "Enter brings its edit into view");
        });
    });
}
