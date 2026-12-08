//! R28.43: with deletions hidden, every insertion keeps its mark.

use super::input::open;
use super::*;

const WIDTH: usize = 1224;

/// An insertion alone, then an insertion beside a deletion.
fn revised() -> String {
    let change = |id: &str, kind: &str, deleted: &str| {
        format!(
            r#"<text:changed-region xml:id="{id}" text:id="{id}"><text:{kind}><office:change-info><dc:creator>Alice</dc:creator><dc:date>2026-01-01T00:00:00</dc:date></office:change-info>{deleted}</text:{kind}></text:changed-region>"#
        )
    };
    let regions = change("lone", "insertion", "")
        + &change("put", "insertion", "")
        + &change("cut", "deletion", "<text:p>DELETED WORDS</text:p>");
    let body = r#"<text:p text:style-name="Big">Kept <text:change-start text:change-id="lone"/>INSERTED WORDS<text:change-end text:change-id="lone"/></text:p><text:p text:style-name="Big">Kept <text:change-start text:change-id="put"/>INSERTED<text:change-end text:change-id="put"/> <text:change text:change-id="cut"/>end</text:p>"#;
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:style style:name="Big" style:family="paragraph"><style:paragraph-properties fo:margin-bottom="0.5cm"/><style:text-properties fo:font-size="28pt" fo:font-weight="bold"/></style:style></office:automatic-styles>
 <office:body><office:text><text:tracked-changes>{regions}</text:tracked-changes>{body}</office:text></office:body>
</office:document>"#
    )
}

/// What one paragraph's line shows.
#[derive(Debug)]
struct Line {
    /// Coloured pixels.
    coloured: usize,
    /// The longest coloured run in a row: an underline.
    underline: usize,
    /// The rightmost ink.
    right: usize,
}

/// A row without the border round the page.
fn page(row: &[[u8; 4]]) -> &[[u8; 4]] {
    &row[60..]
}

/// The first two lines of text, top first.
fn lines(worker: &mut Worker, doc: &Doc) -> [Line; 2] {
    let tile = doc
        .paint_tile(worker, (0, 0, 12240, 4800), (WIDTH as u32, 480))
        .expect("the tile paints");
    let rows: Vec<&[[u8; 4]]> = tile.pixels.as_chunks::<4>().0.chunks(WIDTH).collect();
    let ink = |px: &[u8; 4]| px[..3].iter().any(|c| *c < 160);
    let coloured =
        |px: &[u8; 4]| px[..3].iter().max().unwrap() - px[..3].iter().min().unwrap() >= 60;
    let inked: Vec<bool> = rows
        .iter()
        .enumerate()
        .map(|(y, row)| y >= 60 && page(row).iter().any(ink))
        .collect();
    let mut bands = Vec::new();
    let mut y = 0;
    while y < inked.len() && bands.len() < 2 {
        if !inked[y] {
            y += 1;
            continue;
        }
        let top = y;
        while y < inked.len() && inked[y] {
            y += 1;
        }
        bands.push(top..y);
    }
    assert_eq!(bands.len(), 2, "two lines of text");
    bands
        .into_iter()
        .map(|band| {
            let band = &rows[band];
            let coloured_px = band
                .iter()
                .map(|row| page(row).iter().filter(|px| coloured(px)).count())
                .sum();
            let underline = band
                .iter()
                .map(|row| {
                    page(row)
                        .iter()
                        .fold((0, 0), |(run, best), px| {
                            let run = if coloured(px) { run + 1 } else { 0 };
                            (run, best.max(run))
                        })
                        .1
                })
                .max()
                .unwrap_or(0);
            let right = band
                .iter()
                .filter_map(|row| page(row).iter().rposition(ink))
                .max()
                .unwrap_or(0);
            Line {
                coloured: coloured_px,
                underline,
                right,
            }
        })
        .collect::<Vec<_>>()
        .try_into()
        .expect("two lines")
}

fn saved(worker: &mut Worker, doc: &Doc, dir: &std::path::Path, name: &str) -> Vec<u8> {
    let path = dir.join(name);
    doc.save_as(worker, &crate::file_url(&path), "fodt")
        .expect("the save works");
    std::fs::read(path).expect("the save reads")
}

#[test]
fn hidden_deletions_leave_every_insertion_marked() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (dir, mut worker, doc) = open(&revised());
    let [lone, beside] = lines(&mut worker, &doc);
    assert!(
        lone.underline > 200 && beside.underline > 100,
        "struck: {lone:?} {beside:?}"
    );
    let before = saved(&mut worker, &doc, dir.path(), "struck.fodt");
    worker
        .run(&doc, "track.hide", &["true"])
        .expect("deletions hidden");
    let [hidden_lone, hidden_beside] = lines(&mut worker, &doc);
    assert!(
        hidden_lone.underline > 200 && hidden_lone.coloured * 10 > lone.coloured * 9,
        "the lone insertion stays marked: {hidden_lone:?} against {lone:?}"
    );
    assert!(
        hidden_beside.underline > 100 && hidden_beside.coloured > 0,
        "the insertion beside a deletion stays marked: {hidden_beside:?}"
    );
    assert!(
        hidden_beside.right + 150 < beside.right,
        "the deleted words leave the line: {hidden_beside:?} against {beside:?}"
    );
    assert!(
        saved(&mut worker, &doc, dir.path(), "hidden.fodt") == before,
        "the file keeps its bytes"
    );
}
