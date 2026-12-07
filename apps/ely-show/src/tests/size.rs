//! The slide size the design panel shows (R27.53).

use ely_office::prelude::*;
use gpui::{Entity, TestAppContext, VisualTestContext};

use super::objects::blank;
use super::{settle, update};

#[test]
fn a_refused_size_does_not_stay_shown() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let size = |tab: &ely_office::Tab<crate::deck::Extra, ely_office::Lok>| {
        (
            tab.extra.size,
            tab.extra.design.as_ref().expect("a design").size,
        )
    };
    let before = cx.update(|app| size(deck.read(app).active_tab().expect("a tab")));
    update(&mut cx, &deck, |deck, cx| {
        deck.resize(crate::design::Side::Both((-500, -500)), cx)
    });
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.size_asked.is_none())
    });
    let (now, shown) = cx.update(|app| {
        let tab = deck.read(app).active_tab().expect("a tab");
        (size(tab), tab.extra.shown_size())
    });
    assert_eq!(now, before, "the kernel kept its size");
    assert_eq!(shown, before.1, "the fields show the page as read");
}

#[test]
fn a_page_25404_wide_shows_25_40_cm() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| {
        deck.resize(crate::design::Side::Both((25_404, 19_050)), cx)
    });
    settle(&cx, |app| {
        deck.read(app).active_tab().is_some_and(|tab| {
            tab.extra.size_asked.is_none()
                && tab
                    .extra
                    .design
                    .as_ref()
                    .is_some_and(|design| design.size.0 == 25_404)
        })
    });
    let padded = cx.update(|app| {
        crate::design::mm100(deck.read(app).active_tab().expect("a tab").extra.size).0
    });
    // The padded document size read 25.41 here (R27.53).
    assert_eq!(
        format!("{:.2}", padded as f64 / 1000.0),
        "25.41",
        "the padded size is off"
    );
    let panel = cx.update(|app| deck.read(app).panel.clone());
    let window = cx.add_window(|_, _| Shown(panel));
    let mut shown = VisualTestContext::from_window(window.into(), &cx);
    shown.run_until_parked();
    let field = shown
        .debug_bounds("show-width")
        .expect("the width field is drawn")
        .center();
    shown.simulate_click(field, gpui::Modifiers::none());
    let keys = if cfg!(target_os = "macos") {
        "cmd-a cmd-c"
    } else {
        "ctrl-a ctrl-c"
    };
    shown.simulate_keystrokes(keys);
    let copied = shown
        .read_from_clipboard()
        .and_then(|item| item.text())
        .expect("the field copies its text");
    assert_eq!(copied, "25.40", "the panel's width field");
}

/// The deck's own right-hand panel, drawn alone.
struct Shown(Entity<crate::design::Panel>);

impl gpui::Render for Shown {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement as _, Styled as _};
        gpui::div().size_full().child(self.0.clone())
    }
}
