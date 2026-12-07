//! The show's screen: picked, saved, unplugged, reused.

use std::{cell::Cell, rc::Rc};

use ely_platform::{AppId, settings::Store};
use gpui::{Context, DisplayId, IntoElement, Render, TestAppContext, Window};

use super::pick_among;

/// Counts its frames.
struct Drawn(Rc<Cell<usize>>);

impl Render for Drawn {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.set(self.0.get() + 1);
        gpui::div()
    }
}

/// Saves `display`'s id as an earlier run would have.
pub(crate) fn saved_before(display: DisplayId, cx: &mut TestAppContext) {
    let uuid = cx.update(|cx| {
        super::list(cx)
            .iter()
            .find(|screen| screen.id() == display)
            .and_then(super::id_of)
    });
    let saved = Store::app(AppId::Show)
        .and_then(|store| store.set(super::KEY, uuid.expect("a test screen's id").into()));
    saved.expect("an earlier run saved the screen");
}

fn on_disk() -> Option<String> {
    let fields = Store::app(AppId::Show)
        .and_then(|store| store.read())
        .expect("the show settings");
    fields
        .get(super::KEY)
        .and_then(|value| value.as_str())
        .map(String::from)
}

#[test]
fn this_session_s_pick_then_the_stored_one_then_a_secondary_one() {
    let ids: Vec<_> = (1..=3)
        .map(|n| (DisplayId::new(n), Some(format!("u{n}"))))
        .collect();
    let secondary = |at| at != 1;
    assert_eq!(
        pick_among(&ids, None, Some("u2"), secondary),
        1,
        "stored, even if primary"
    );
    assert_eq!(
        pick_among(&ids, Some(DisplayId::new(3)), Some("u2"), secondary),
        2,
        "this session's pick first"
    );
    assert_eq!(
        pick_among(&ids, None, None, |at| at != 0),
        1,
        "first time: a secondary one"
    );
    assert_eq!(
        pick_among(&ids, Some(DisplayId::new(9)), Some("gone"), secondary),
        0,
        "unplugged: a secondary one"
    );
    let unnamed = [(DisplayId::new(1), None), (DisplayId::new(2), None)];
    assert_eq!(
        pick_among(&unnamed, Some(DisplayId::new(2)), None, |_| true),
        1,
        "a screen without an id is kept this session"
    );
}

#[test]
fn the_saved_primary_holds_from_the_start_and_every_window_follows() {
    let _disk = super::DISK.lock().expect("the saved screen");
    ely_platform::test_root();
    let mut cx = TestAppContext::single();
    let (primary, second, third) = (DisplayId::new(1), DisplayId::new(2), DisplayId::new(3));
    cx.simulate_display_added(second, None);
    cx.simulate_display_added(third, None);
    assert_eq!(
        cx.update(|cx| cx.primary_display().map(|display| display.id())),
        Some(primary)
    );
    saved_before(primary, &mut cx);
    cx.update(super::load);
    assert_eq!(
        cx.update(super::chosen),
        Some(primary),
        "F5 at once plays on the saved screen, not a secondary"
    );
    let drawn = Rc::new(Cell::new(0));
    let count = drawn.clone();
    cx.add_window(move |_, _| Drawn(count));
    cx.run_until_parked();
    let before = drawn.get();
    assert!(
        cx.update(|cx| super::keep(third, cx)).is_some(),
        "a screen with an id is saved"
    );
    cx.run_until_parked();
    assert!(drawn.get() > before, "a pick redraws every window");
    assert_eq!(cx.update(super::chosen), Some(third));
    let (seen, before) = (cx.update(|cx| super::unplugs(cx)), drawn.get());
    cx.simulate_display_removed(third);
    cx.run_until_parked();
    assert!(drawn.get() > before, "an unplug redraws every window");
    assert_eq!(
        cx.update(super::chosen),
        Some(second),
        "the picked screen is gone: a secondary plays"
    );
    // A new screen may take the gone one's number.
    cx.simulate_display_added(third, None);
    assert_eq!(
        cx.update(super::chosen),
        Some(second),
        "a new screen with the old number is not the pick"
    );
    assert!(
        !cx.update(|cx| super::same(third, seen, cx)),
        "a start for the old screen is void"
    );
    assert!(
        !cx.update(|cx| super::live(third, seen, cx)),
        "nor is it kept or moved to"
    );
    assert!(
        cx.update(|cx| super::same(second, seen, cx)),
        "other screens stay"
    );
}

#[test]
fn a_pick_right_before_quitting_is_on_disk() {
    let _disk = super::DISK.lock().expect("the saved screen");
    ely_platform::test_root();
    let cx = TestAppContext::single();
    let second = DisplayId::new(2);
    cx.simulate_display_added(second, None);
    cx.update(super::load);
    // The background write never runs: the quit writes it.
    let (_, uuid) = cx
        .update(|cx| super::keep(second, cx))
        .expect("a screen with an id");
    cx.quit();
    assert_eq!(on_disk(), Some(uuid));
}
