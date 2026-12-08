//! #209: tracked changes coloured by author or by kind.

use super::input::open;
use super::*;

/// Ely's colours for insertions and deletions.
const BLUE: [u8; 3] = [0x2b, 0x6c, 0xb0];
const RED: [u8; 3] = [0xc5, 0x30, 0x30];
/// The kernel's colour for moved text.
const GREEN: [u8; 3] = [0x00, 0x80, 0x00];
const WIDTH: usize = 1224;

/// Per reviser an insertion, then a deletion; then a move.
fn revised(revisers: &[&str]) -> String {
    let change = |id: &str, who: &str, kind: &str, deleted: &str| {
        format!(
            r#"<text:changed-region xml:id="{id}" text:id="{id}"><text:{kind}><office:change-info><dc:creator>{who}</dc:creator><dc:date>2026-01-01T00:00:00</dc:date></office:change-info>{deleted}</text:{kind}></text:changed-region>"#
        )
    };
    let put = |id: &str, words: &str| {
        format!(
            r#"<text:p text:style-name="Big">Kept <text:change-start text:change-id="{id}"/>{words}<text:change-end text:change-id="{id}"/></text:p>"#
        )
    };
    let cut = |id: &str| {
        format!(
            r#"<text:p text:style-name="Big">Kept <text:change text:change-id="{id}"/>end</text:p>"#
        )
    };
    let (mut regions, mut body) = (String::new(), String::new());
    for (n, who) in revisers.iter().enumerate() {
        let (put_id, cut_id) = (format!("put{n}"), format!("cut{n}"));
        regions += &change(&put_id, who, "insertion", "");
        regions += &change(&cut_id, who, "deletion", "<text:p>DELETED WORDS</text:p>");
        body += &put(&put_id, "INSERTED WORDS");
        body += &cut(&cut_id);
    }
    let moved = "<text:p>MOVED ALONG HERE</text:p>";
    regions += &change("from", revisers[0], "deletion", moved);
    regions += &change("to", revisers[0], "insertion", "");
    body += &cut("from");
    body += &put("to", "MOVED ALONG HERE");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:style style:name="Big" style:family="paragraph"><style:paragraph-properties fo:margin-bottom="0.3cm"/><style:text-properties fo:font-size="20pt" fo:font-weight="bold"/></style:style></office:automatic-styles>
 <office:body><office:text><text:tracked-changes>{regions}</text:tracked-changes>{body}</office:text></office:body>
</office:document>"#
    )
}

/// Each line's most common saturated colour, top first.
fn line_colours(worker: &mut Worker, doc: &Doc) -> Vec<[u8; 3]> {
    let tile = doc
        .paint_tile(worker, (0, 0, 12240, 9600), (WIDTH as u32, 960))
        .expect("the tile paints");
    let rows: Vec<&[[u8; 4]]> = tile.pixels.as_chunks::<4>().0.chunks(WIDTH).collect();
    let ink = |px: &[u8; 4]| px[..3].iter().any(|c| *c < 160);
    let mut lines: Vec<Vec<([u8; 3], usize)>> = Vec::new();
    let mut inside = false;
    // Rows past the border round the page.
    for row in &rows[60..] {
        let row = &row[60..];
        if !row.iter().any(ink) {
            inside = false;
            continue;
        }
        if !inside {
            lines.push(Vec::new());
            inside = true;
        }
        let seen = lines.last_mut().expect("a line");
        for px in row {
            let c = [px[0], px[1], px[2]];
            if c.iter().max().unwrap() - c.iter().min().unwrap() < 60 {
                continue;
            }
            match seen.iter_mut().find(|(colour, _)| *colour == c) {
                Some((_, n)) => *n += 1,
                None => seen.push((c, 1)),
            }
        }
    }
    lines
        .into_iter()
        .map(|seen| {
            seen.into_iter()
                .max_by_key(|(_, n)| *n)
                .map_or([0; 3], |(colour, _)| colour)
        })
        .collect()
}

/// Whether `ink` is `want` in either channel order.
fn is(ink: [u8; 3], want: [u8; 3]) -> bool {
    let close = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 4);
    close(ink, want) || close([ink[2], ink[1], ink[0]], want)
}

/// Insertions blue and deletions red, moves too.
fn by_kind(worker: &mut Worker, doc: &Doc) {
    let lines = line_colours(worker, doc);
    assert_eq!(lines.len(), 6, "six lines: {lines:?}");
    for (n, colour) in lines.iter().enumerate() {
        let (want, what) = match n {
            0 | 2 | 5 => (BLUE, "an insertion"),
            _ => (RED, "a deletion"),
        };
        assert!(is(*colour, want), "line {n}, {what}: {lines:?}");
    }
}

/// One colour per reviser, both kinds; moves green.
fn by_author(worker: &mut Worker, doc: &Doc) -> Vec<[u8; 3]> {
    let lines = line_colours(worker, doc);
    assert_eq!(lines.len(), 6, "six lines: {lines:?}");
    assert!(
        lines[0] == lines[1] && lines[2] == lines[3],
        "a reviser's own colour: {lines:?}"
    );
    assert_ne!(lines[0], lines[2], "each reviser's colour");
    for colour in &lines[..4] {
        assert!(
            !is(*colour, BLUE) && !is(*colour, RED),
            "an author's colour: {lines:?}"
        );
    }
    assert!(
        is(lines[4], GREEN) && is(lines[5], GREEN),
        "moves green: {lines:?}"
    );
    lines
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
