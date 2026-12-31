//! R31.101: a deck whose embedded font bars editing stays whole.

use ely_office::Risk;

use super::*;

#[test]
fn a_deck_whose_font_bars_editing_saves_only_as_a_copy() {
    for name in ["font-restricted.odp", "font-restricted.pptx"] {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some(deck) = deck(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/office")
            .join(name);
        let bytes = std::fs::read(fixture).expect("the fixture");
        let source = dir.path().join(name);
        std::fs::write(&source, &bytes).expect("the file writes");
        update(&mut cx, &deck, |deck, cx| {
            deck.open_file(source.clone(), cx)
        });
        settle(&cx, |app| deck.read(app).active_tab().is_some());
        quiet(&cx, &deck);
        let (id, risk) = cx.update(|app| {
            let tab = deck.read(app).active_tab().expect("a tab");
            (tab.id, tab.risk)
        });
        assert_eq!(risk, Some(Risk::Font), "{name}");
        let (ask, answered) = ely_ui::Ask::for_tests(
            &serde_json::json!(["save", source.display().to_string()]).to_string(),
        );
        update(&mut cx, &deck, |deck, cx| deck.answer_request(ask, cx));
        let refused = answered.try_recv().expect("answered at once");
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.contains("another name")),
            "{name}: {refused:?}"
        );
        let copied = format!("copy-{name}");
        let copy = dir.path().join(&copied);
        let window = cx
            .update(|app| deck.read(app).core.window)
            .expect("a window");
        cx.update_window(window, |_, window, app| {
            deck.update(app, |deck, cx| {
                deck.write_as(id, copy.clone(), None, window, cx)
            })
        })
        .expect("the window lives");
        settle(&cx, |app| {
            deck.read(app)
                .active_tab()
                .is_some_and(|tab| tab.name == copied)
        });
        assert!(copy.exists(), "{name}: the copy writes");
        assert!(
            std::fs::read(&source).expect("the source") == bytes,
            "{name}: the source stays"
        );
    }
}
