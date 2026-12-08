//! The show start: bounds, links and screens.

use gpui::{Bounds, DisplayId, WindowBounds, point, px, size};

#[test]
fn a_show_covers_the_display_on_every_platform() {
    let area = Bounds::new(point(px(0.), px(0.)), size(px(1920.), px(1080.)));
    let want = match cfg!(target_os = "macos") {
        true => WindowBounds::Windowed(area),
        false => WindowBounds::Fullscreen(area),
    };
    assert_eq!(super::bounds(area), want);
}

#[test]
fn the_kernels_copy_gives_each_slide_its_links() {
    use ely_office::prelude::*;

    use crate::slideshow::links::Goto;
    use crate::tests::{settle, update};
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = gpui::TestAppContext::single();
    let Some(deck) = crate::tests::deck(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/show/links.fodp");
    let from = dir.path().join("links.fodp");
    std::fs::copy(&fixture, &from).expect("copies");
    update(&mut cx, &deck, |deck, cx| deck.open_file(from.clone(), cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 3)
    });
    let path = dir.path().join("copy.odp");
    let (slides, links) = cx.update(|app| {
        let deck = deck.read(app);
        let tab = deck.active_tab().expect("a tab");
        let mut worker = deck.core.worker.lock().expect("the worker lock");
        let (_, doc, slides, links, ids) =
            super::copy(&mut worker, &tab.doc, &path).expect("a copy");
        worker.close_doc(doc).expect("the copy closes");
        assert_eq!(ids.len(), 3, "one id a slide");
        (slides, links)
    });
    let goes: Vec<Vec<(i64, Goto)>> = links
        .iter()
        .map(|page| {
            page.iter()
                .map(|link| (link.bounds.1, link.to.clone()))
                .collect()
        })
        .collect();
    assert_eq!(slides.len(), 3);
    // A copy whose pages and slides differ never plays.
    super::paired(&slides, &links).expect("paired");
    let refused = super::paired(&slides, &links[..2]).expect_err("a slide without links");
    assert_eq!(refused.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(refused.to_string(), "3 slides but links for 2");
    assert!(
        super::paired(&slides[..2], &links).is_err(),
        "links without a slide"
    );
    assert_eq!(
        goes,
        vec![
            vec![(2000, Goto::Slide(1))],
            vec![
                (2000, Goto::Address("https://example.com/".into())),
                (8000, Goto::Broken("Gone".into()))
            ],
            vec![(2000, Goto::Slide(0))],
        ]
    );
}

#[test]
fn a_start_whose_screen_was_unplugged_says_so_and_drops_its_copy() {
    use ely_office::prelude::*;
    use gpui::AppContext as _;

    use crate::tests::{settle, update};
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = gpui::TestAppContext::single();
    cx.simulate_display_added(DisplayId::new(2), None);
    let Some(deck) = crate::tests::deck(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| deck.new_blank(cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| !tab.extra.slides.list.is_empty())
    });
    // The window's toasts live on its root.
    let handle = cx
        .update(|app| deck.read(app).core.window)
        .expect("a window");
    let root = cx
        .update_window(handle, |_, window, app| {
            let root = ely_ui::document_root(
                ely_platform::AppId::Show,
                deck.clone().into(),
                &ely_ui::commands::FILE,
                Vec::new(),
                window,
                app,
            );
            deck.update(app, |deck, _| deck.core.root = root.downgrade());
            root
        })
        .expect("the window lives");
    let path = dir.path().join("copy.odp");
    let starting = cx.update(|app| {
        let deck = deck.read(app);
        let tab = deck.active_tab().expect("a tab");
        let mut worker = deck.core.worker.lock().expect("the worker lock");
        let (_, doc, slides, links, ids) =
            super::copy(&mut worker, &tab.doc, &path).expect("a copy");
        let (audience, seen) = (
            Some(DisplayId::new(2)),
            crate::slideshow::screen::unplugs(app),
        );
        super::Starting {
            tab: tab.id,
            slides: slides.into(),
            links: links.into(),
            first: 0,
            ids,
            doc,
            copy: path.clone(),
            audience,
            seen,
            presenter: false,
        }
    });
    // A new screen takes the unplugged one's number.
    cx.simulate_display_removed(DisplayId::new(2));
    cx.simulate_display_added(DisplayId::new(2), None);
    // Go keeps nothing and moves nowhere..
    let (moved, kept) = cx
        .update_window(handle, |_, window, app| {
            deck.update(app, |deck, cx| {
                let kept = deck.remember_screen(DisplayId::new(2), starting.seen, cx);
                deck.play_on_screen(starting, window, cx);
                (deck.show_starting, kept)
            })
        })
        .expect("the window lives");
    assert!(!kept && !moved, "refused before the move, not after");
    settle(&cx, |_| !path.exists());
    let (toasts, gone) = cx.update(|app| {
        (
            root.read(app).toasts(app),
            crate::deck::Deck::text(app, "show.play.gone", &[]),
        )
    });
    assert!(toasts.iter().any(|(text, _)| *text == gone), "{toasts:?}");
    assert!(cx.update(|app| !deck.read(app).show_starting && deck.read(app).show.is_none()));
}

#[test]
fn a_deck_gone_while_its_show_opens_leaves_no_show() {
    use ely_office::prelude::*;

    use crate::tests::{settle, update};
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = gpui::TestAppContext::single();
    let Some(deck) = crate::tests::deck(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| deck.new_blank(cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| !tab.extra.slides.list.is_empty())
    });
    let path = dir.path().join("copy.odp");
    let before = cx.update(|app| app.windows().len());
    cx.update(|app| {
        let audience = app.primary_display().expect("a screen").id();
        let seen = crate::slideshow::screen::unplugs(app);
        deck.update(app, |deck, cx| {
            let tab = deck.active_tab().expect("a tab");
            let copied = {
                let mut worker = deck.core.worker.lock().expect("the worker lock");
                super::copy(&mut worker, &tab.doc, &path).expect("a copy")
            };
            let (_, doc, slides, links, ids) = copied;
            let starting = super::Starting {
                tab: tab.id,
                slides: slides.into(),
                links: links.into(),
                first: 0,
                ids,
                doc,
                copy: path.clone(),
                audience: Some(audience),
                seen,
                presenter: false,
            };
            deck.open_show(starting, cx);
        });
    });
    // The deck goes before its show's window opens.
    let gone = deck.downgrade();
    drop(deck);
    cx.run_until_parked();
    assert!(gone.upgrade().is_none(), "the deck is gone");
    settle(&cx, |app| app.windows().len() == before && !path.exists());
}
