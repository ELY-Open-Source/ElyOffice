//! R31.101: a file whose embedded font bars editing stays whole.

use super::*;

#[test]
fn a_file_whose_font_bars_editing_saves_only_as_a_copy() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    // An open view must not take the engine's word.
    blank(&mut cx, &docs);
    for name in ["font-restricted.odt", "font-restricted.docx"] {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/office")
            .join(name);
        let bytes = std::fs::read(fixture).expect("the fixture");
        let source = dir.path().join(name);
        std::fs::write(&source, &bytes).expect("the file writes");
        let before = cx.update(|app| docs.read(app).core.tabs.len());
        with_window(&mut cx, &docs, |docs, _, cx| {
            docs.open_file(source.clone(), cx)
        });
        settle(&cx, |app| docs.read(app).core.tabs.len() > before);
        let id = cx.update(|app| {
            let tab = docs.read(app).active_tab().expect("a tab");
            assert_eq!(tab.risk, Some(ely_office::Risk::Font), "{name}");
            tab.id
        });
        type_into(&mut cx, &docs, "x");
        with_window(&mut cx, &docs, |docs, window, cx| {
            docs.save(id, None, window, cx)
        });
        settle(&cx, |app| {
            matches!(docs.read(app).core.dialog, Some(Dialog::Risk { .. }))
        });
        cx.update(|app| {
            docs.update(app, |docs, cx| {
                docs.core.dialog = None;
                cx.notify();
            })
        });
        let copy = dir.path().join(format!("copy-{name}"));
        with_window(&mut cx, &docs, |docs, window, cx| {
            docs.write_as(id, copy.clone(), None, window, cx)
        });
        written(&cx, &copy, None);
        assert!(
            text_of(&mut cx, &docs, &copy).contains("xHello"),
            "{name}: the copy holds the edit"
        );
        assert!(
            std::fs::read(&source).expect("the source") == bytes,
            "{name}: the source stays"
        );
    }
}
