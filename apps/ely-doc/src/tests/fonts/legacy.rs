//! An old `_GB2312` name draws in its family (#246).

use ely_office::prelude::*;
use gpui::TestAppContext;

use crate::tests::{docs, settle, settled, with_window};

/// One span asking for a shipped family's legacy name.
fn document(font: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text"><office:font-face-decls><style:font-face style:name="{font}" svg:font-family="&apos;{font}&apos;"/></office:font-face-decls><office:automatic-styles><style:style style:name="T0" style:family="text"><style:text-properties style:font-name="{font}"/></style:style></office:automatic-styles><office:body><office:text><text:p><text:span text:style-name="T0">word</text:span></text:p></office:text></office:body></office:document>"#
    )
}

#[test]
fn a_gb2312_name_draws_in_its_family() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let path = dir.path().join("legacy.fodt");
    std::fs::write(&path, document("Montserrat_GB2312")).expect("the file writes");
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.open_file(path.clone(), cx)
    });
    settle(&cx, |app| {
        let tab = docs.read(app).active_tab();
        tab.is_some_and(|tab| !tab.view.read(app).missing_fonts().is_empty())
    });
    settled(&cx, &docs);
    let missing = cx.update(|app| {
        docs.read(app)
            .active_tab()
            .expect("a tab")
            .view
            .read(app)
            .missing_fonts()
            .to_vec()
    });
    let drawn = missing
        .iter()
        .find(|(name, _)| name == "Montserrat_GB2312")
        .map(|(_, drawn)| drawn.clone());
    assert_eq!(
        drawn,
        Some(vec!["Montserrat".to_string()]),
        "the suffix drops before the generic fallback: {missing:?}"
    );
}
