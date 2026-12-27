//! #277: a zero-width character in a cell paints nothing.

use super::analysis::skip;
use super::sheet::open_book;
use super::*;

/// A cell of two looks: the text editor paints it.
fn book(end: &str) -> String {
    format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:automatic-styles>
  <style:style style:name="Red" style:family="text"><style:text-properties fo:color="#ff0000"/></style:style>
 </office:automatic-styles>
 <office:body><office:spreadsheet><table:table table:name="S"><table:table-row><table:table-cell office:value-type="string"><text:p><text:span text:style-name="Red">12</text:span>34{end}</text:p></table:table-cell></table:table-row></table:table></office:spreadsheet></office:body>
</office:document>"##
    )
}

/// The first four tiles of the sheet, two by two.
fn tiles(end: &str) -> Vec<Vec<u8>> {
    let (_dir, mut worker, doc) = open_book(&book(end));
    [(0, 0), (3840, 0), (0, 3840), (3840, 3840)]
        .map(|(x, y)| {
            doc.paint_tile(&mut worker, (x, y, 3840, 3840), (256, 256))
                .expect("the tile paints")
                .pixels
        })
        .into()
}

#[test]
fn a_zero_width_character_in_a_cell_paints_nothing() {
    if skip() {
        return;
    }
    let plain = tiles("");
    assert!(
        plain[0]
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[2] > 200 && p[0] < 60),
        "the red digits paint"
    );
    for end in ["\u{200B}", "\u{2060}"] {
        for (at, (seen, plain)) in tiles(end).iter().zip(&plain).enumerate() {
            let odd = (seen.as_chunks::<4>().0.iter())
                .zip(plain.as_chunks::<4>().0)
                .filter(|(seen, plain)| seen != plain)
                .count();
            assert_eq!(odd, 0, "{end:?}: pixels that differ in tile {at}");
        }
    }
}
