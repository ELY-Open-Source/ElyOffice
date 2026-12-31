//! R31.101: a sheet whose embedded font bars editing stays whole.

use ely_office::Risk;

use super::*;

#[test]
fn a_sheet_whose_font_bars_editing_saves_only_as_a_copy() {
    let name = "font-restricted.ods";
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/office")
        .join(name);
    let bytes = std::fs::read(fixture).expect("the fixture");
    let source = dir.path().join(name);
    std::fs::write(&source, &bytes).expect("the file writes");
    update(&mut cx, &book, |book, cx| {
        book.open_file(source.clone(), cx)
    });
    settle(&cx, |app| book.read(app).active_tab().is_some());
    fresh(&cx, &book);
    let (id, risk) = cx.update(|app| {
        let tab = book.read(app).active_tab().expect("a tab");
        (tab.id, tab.risk)
    });
    assert_eq!(risk, Some(Risk::Font), "{name}");
    let window = cx
        .update(|app| book.read(app).core.window)
        .expect("a window");
    cx.update_window(window, |_, window, app| {
        book.update(app, |book, cx| book.save(id, None, window, cx))
    })
    .expect("the window lives");
    settle(&cx, |app| {
        matches!(
            book.read(app).core.dialog,
            Some(ely_office::Dialog::Risk { .. })
        )
    });
    update(&mut cx, &book, |book, _| book.core.dialog = None);
    let copied = format!("copy-{name}");
    let copy = dir.path().join(&copied);
    cx.update_window(window, |_, window, app| {
        book.update(app, |book, cx| {
            book.write_as(id, copy.clone(), None, window, cx)
        })
    })
    .expect("the window lives");
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.name == copied)
    });
    assert!(copy.exists(), "{name}: the copy writes");
    assert!(
        std::fs::read(&source).expect("the source") == bytes,
        "{name}: the source stays"
    );
}
