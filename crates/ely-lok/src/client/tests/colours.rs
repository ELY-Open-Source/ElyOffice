//! #209: tracked changes coloured by author or by kind.

use super::input::open;
use super::*;

/// Ely's colours for insertions and deletions.
const BLUE: [u8; 3] = [0x2b, 0x6c, 0xb0];
const RED: [u8; 3] = [0xc5, 0x30, 0x30];

/// One paragraph per reviser: an insertion, then a deletion.
fn revised(revisers: &[&str]) -> String {
    let change = |id: String, who: &str, kind: &str, deleted: &str| {
        format!(
            r#"<text:changed-region xml:id="{id}" text:id="{id}"><text:{kind}><office:change-info><dc:creator>{who}</dc:creator><dc:date>2026-01-01T00:00:00</dc:date></office:change-info>{deleted}</text:{kind}></text:changed-region>"#
        )
    };
    let (mut regions, mut body) = (String::new(), String::new());
    for (n, who) in revisers.iter().enumerate() {
        let (put, cut) = (format!("put{n}"), format!("cut{n}"));
        regions += &change(put.clone(), who, "insertion", "");
        regions += &change(
            cut.clone(),
            who,
            "deletion",
            "<text:p>DELETED WORDS</text:p>",
        );
        body += &format!(
            r#"<text:p text:style-name="Big">Kept <text:change-start text:change-id="{put}"/>INSERTED WORDS<text:change-end text:change-id="{put}"/> then <text:change text:change-id="{cut}"/>end</text:p>"#
        );
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:style style:name="Big" style:family="paragraph"><style:text-properties fo:font-size="28pt" fo:font-weight="bold"/></style:style></office:automatic-styles>
 <office:body><office:text><text:tracked-changes>{regions}</text:tracked-changes>{body}</office:text></office:body>
</office:document>"#
    )
}

/// A saturated colour's pixel count and mean row, most first.
fn inks(worker: &mut Worker, doc: &Doc) -> Vec<([u8; 3], usize, usize)> {
    let tile = doc
        .paint_tile(worker, (0, 0, 12240, 4800), (1224, 480))
        .expect("the tile paints");
    let mut seen: Vec<([u8; 3], usize, usize)> = Vec::new();
    for (at, px) in tile.pixels.as_chunks::<4>().0.iter().enumerate() {
        let ink = [px[0], px[1], px[2]];
        if ink.iter().max().unwrap() - ink.iter().min().unwrap() < 60 {
            continue;
        }
        match seen.iter_mut().find(|(colour, ..)| *colour == ink) {
            Some((_, n, rows)) => (*n, *rows) = (*n + 1, *rows + at / 1224),
            None => seen.push((ink, 1, at / 1224)),
        }
    }
    seen.sort_by_key(|(_, n, _)| std::cmp::Reverse(*n));
    seen.into_iter()
        .map(|(ink, n, rows)| (ink, n, rows / n))
        .collect()
}

/// Whether `ink` is `want` in either channel order.
fn is(ink: [u8; 3], want: [u8; 3]) -> bool {
    let close = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 4);
    close(ink, want) || close([ink[2], ink[1], ink[0]], want)
}

/// The two leading colours: by kind, blue and red.
fn by_kind(worker: &mut Worker, doc: &Doc) {
    let inks = inks(worker, doc);
    assert!(inks.len() >= 2 && inks[1].1 > 200, "{inks:?}");
    let two = [inks[0].0, inks[1].0];
    assert!(
        two.iter().any(|ink| is(*ink, BLUE)),
        "insertions blue: {inks:?}"
    );
    assert!(
        two.iter().any(|ink| is(*ink, RED)),
        "deletions red: {inks:?}"
    );
}

/// The two leading colours: one per reviser, neither Ely's.
fn by_author(worker: &mut Worker, doc: &Doc) -> [[u8; 3]; 2] {
    let inks = inks(worker, doc);
    assert!(inks.len() >= 2 && inks[1].1 > 200, "{inks:?}");
    let (first, second) = (inks[0], inks[1]);
    for (ink, ..) in [first, second] {
        assert!(
            !is(ink, BLUE) && !is(ink, RED),
            "an author's colour: {inks:?}"
        );
    }
    assert!(
        first.2.abs_diff(second.2) > 20,
        "each reviser's line has its own colour: {inks:?}"
    );
    [first.0, second.0]
}

fn saved(worker: &mut Worker, doc: &Doc, dir: &std::path::Path, name: &str) -> Vec<u8> {
    let path = dir.join(name);
    doc.save_as(worker, &crate::file_url(&path), "fodt")
        .expect("the save works");
    std::fs::read(path).expect("the save reads")
}

#[test]
fn changes_colour_by_kind_and_back_by_author_without_touching_files() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(&revised(&["Alice", "Bob"]));
    let authors = by_author(&mut worker, &doc);
    let before = saved(&mut worker, &doc, dir.path(), "before.fodt");
    worker
        .run(&doc, "track.colours", &["#2B6CB0", "#C53030"])
        .expect("by kind");
    by_kind(&mut worker, &doc);
    let after = saved(&mut worker, &doc, dir.path(), "after.fodt");
    assert!(before == after, "the file keeps its bytes");
    let text = String::from_utf8_lossy(&after).to_ascii_lowercase();
    assert!(!text.contains("2b6cb0") && !text.contains("c53030"));
    assert!(
        !crate::menu::runs(&mut worker, &doc, &[".uno:Undo"])
            .expect("the states read")
            .allows(".uno:Undo"),
        "no undo step"
    );
    // A document opened later takes the same colours.
    let other_path = dir.path().join("other.fodt");
    std::fs::write(&other_path, revised(&["Carol", "Dan"])).expect("the copy writes");
    let other = worker
        .load(&crate::file_url(&other_path))
        .expect("the other loads");
    by_kind(&mut worker, &other);
    let loaded = saved(&mut worker, &doc, dir.path(), "loaded.fodt");
    worker
        .run(&doc, "track.colours", &["", ""])
        .expect("by author");
    assert_eq!(
        by_author(&mut worker, &doc),
        authors,
        "the authors' colours return"
    );
    by_author(&mut worker, &other);
    assert!(
        saved(&mut worker, &doc, dir.path(), "back.fodt") == loaded,
        "the file keeps its bytes"
    );
}
