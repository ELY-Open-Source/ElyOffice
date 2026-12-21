//! The user's pick draws a missing font (#264).

use std::collections::BTreeMap;

use super::input::open;
use super::*;

const PICK: &str = "Liberation Mono";

/// Narrow letters in `font`: a fixed pitch widens them.
fn narrow(font: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:font-face-decls><style:font-face style:name="F" svg:font-family="&apos;{font}&apos;"/></office:font-face-decls>
 <office:styles><style:default-style style:family="paragraph"><style:text-properties style:font-name="F"/></style:default-style></office:styles>
 <office:body><office:text><text:p>iiiiiiiiiiiiiiiiiiii</text:p></office:text></office:body>
</office:document>"#
    )
}

/// The line's width in twips, selected anew.
fn width(worker: &mut Worker, doc: &Doc) -> i32 {
    const HOME: i32 = 1028;
    const END: i32 = 1029;
    const SHIFT: i32 = 0x1000;
    worker.post_key(doc, 0, HOME).expect("Home");
    let clear = poll_until(worker, doc, &Events::default(), HANG, |seen| {
        seen.selection.is_empty()
    });
    worker.post_key(doc, 0, SHIFT | END).expect("Shift+End");
    let seen = poll_until(worker, doc, &clear, HANG, |seen| !seen.selection.is_empty());
    let (from, to) = (seen.selection.iter()).fold((i32::MAX, 0), |(from, to), rect| {
        (from.min(rect.0), to.max(rect.0 + rect.2))
    });
    to - from
}

/// What draws `font` in a document loaded now, if missing.
fn drawn(worker: &mut Worker, dir: &std::path::Path, name: &str, font: &str) -> Vec<String> {
    let path = dir.join(name);
    std::fs::write(&path, narrow(font)).expect("writes");
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    let wait = std::time::Duration::from_secs(5);
    let seen = poll_until(worker, &doc, &Events::default(), wait, |seen| {
        !seen.fonts.is_empty()
    });
    worker.close_doc(doc).expect("closes");
    let found = seen.fonts.into_iter().find(|(asked, _)| asked == font);
    found.map(|(_, by)| by).unwrap_or_default()
}

fn picks(font: &str) -> BTreeMap<String, String> {
    BTreeMap::from([(font.to_string(), PICK.to_string())])
}

#[test]
fn a_pick_draws_the_missing_font_in_open_and_new_documents() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (dir, mut worker, doc) = open(&narrow("Ely Nobody"));
    let before = width(&mut worker, &doc);
    worker
        .set_font_picks(&picks("Ely Nobody"))
        .expect("the pick");
    let picked = width(&mut worker, &doc);
    assert!(
        picked > before * 3 / 2,
        "the open document lays out in the pick: {before} then {picked}"
    );
    assert_eq!(
        drawn(&mut worker, dir.path(), "new.fodt", "Ely Nobody"),
        [PICK]
    );
    worker.set_font_picks(&BTreeMap::new()).expect("no pick");
    assert_eq!(width(&mut worker, &doc), before, "automatic again");
    // Metric-compatible fonts stand behind the pick too.
    let calibri = drawn(&mut worker, dir.path(), "calibri.fodt", "Calibri");
    if !calibri.is_empty() {
        worker.set_font_picks(&picks("Calibri")).expect("the pick");
        let now = drawn(&mut worker, dir.path(), "again.fodt", "Calibri");
        assert_eq!(now, [PICK], "{calibri:?} before the pick");
    }
}

#[test]
fn a_pick_leaves_an_installed_font_alone() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (_dir, mut worker, doc) = open(&narrow("Liberation Sans"));
    let before = width(&mut worker, &doc);
    worker
        .set_font_picks(&picks("Liberation Sans"))
        .expect("the pick");
    assert_eq!(width(&mut worker, &doc), before);
    // A pick that is itself missing changes nothing either.
    let absent = BTreeMap::from([("Ely Nobody".to_string(), "Ely Nowhere".to_string())]);
    let (dir, mut worker, _doc) = open(&narrow("Ely Nobody"));
    let own = drawn(&mut worker, dir.path(), "own.fodt", "Ely Nobody");
    worker.set_font_picks(&absent).expect("the pick");
    assert_eq!(
        drawn(&mut worker, dir.path(), "same.fodt", "Ely Nobody"),
        own
    );
}
