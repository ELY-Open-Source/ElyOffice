//! R27.39: page list jumps; Back restores the view.

use super::*;

#[test]
fn the_page_list_shows_a_page_and_back_returns() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let (_, view, shown) = painted(
        &mut cx,
        &docs,
        &dir.path().join("long.fodt"),
        (LONG, 3, 600.0),
    );
    // A small scroll that keeps the cursor in view.
    wheel(shown, -0.25);
    let scrolled = shown.update(|_, app| view.read(app).scroll());
    assert!(scrolled.1 > 0, "the wheel scrolled");
    assert!(
        shown.update(|_, app| view
            .read(app)
            .cursor()
            .is_some_and(|c| view.read(app).was_shown((c.0, c.1, c.2.max(1), c.3.max(1))))),
        "the cursor still shows"
    );
    let weak = docs.downgrade();
    shown.update(|_, app| crate::navigate::Navigator::show_page(&weak, 2, app));
    frame(shown);
    assert_eq!(
        shown.update(|_, app| view.read(app).active_page()),
        Some(2),
        "the list shows page 3"
    );
    // Back from Home reopens the document at the saved place.
    shown.update(|_, app| docs.update(app, |docs, _| docs.core.home = true));
    assert!(
        shown.update(|_, app| docs.read(app).can_back(app)),
        "Back stays offered over Home"
    );
    with_window(shown, &docs, |docs, window, cx| {
        docs.on_back(&GoBack, window, cx)
    });
    assert!(
        !shown.update(|_, app| docs.read(app).core.home),
        "Back leaves Home"
    );
    frame(shown);
    let at = shown.update(|_, app| view.read(app).scroll());
    assert!(
        (at.0 - scrolled.0).abs() <= 15 && (at.1 - scrolled.1).abs() <= 15,
        "Back restores the scroll: {at:?}, was {scrolled:?}"
    );
}
