//! The first-line indent counts CJK characters (#76, #184).

use super::input::{open, saved};
use super::*;

/// Two paragraphs of the same Chinese text.
const TWICE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:body><office:text><text:p>中文排版首行缩进两个字符</text:p><text:p>中文排版首行缩进两个字符</text:p></office:text></office:body>
</office:document>"#;

const STATE: &str = ".uno:ElyFirstLineChars";
const MOD1: i32 = 0x2000;
const HOME: i32 = 1028;
const DOWN: i32 = 1024;
const RIGHT: i32 = 1027;
const END: i32 = 1029;

fn state<'a>(seen: &'a Events, uno: &str) -> Option<&'a str> {
    seen.states
        .iter()
        .rev()
        .find(|(name, _)| name == uno)
        .map(|(_, value)| value.as_str())
}

/// Posts `keys`; the resting cursor's edge and states seen.
fn cursor_after(worker: &mut Worker, doc: &Doc, keys: &[i32]) -> (i32, Events) {
    let before = poll_until(
        worker,
        doc,
        &Events::default(),
        std::time::Duration::from_millis(300),
        |_| false,
    );
    for key in keys {
        worker.post_key(doc, 0, *key).expect("a key");
    }
    let mut seen = poll_until(
        worker,
        doc,
        &before,
        std::time::Duration::from_millis(600),
        |_| false,
    );
    // States come once; keep the earlier poll's.
    seen.states.splice(0..0, before.states);
    (seen.cursor.expect("a cursor").0, seen)
}

#[test]
fn two_characters_indent_the_first_line_by_two_of_its_own() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (dir, mut worker, doc) = open(TWICE);
    click(&mut worker, &doc, 150, 150);
    let (start, early) = cursor_after(&mut worker, &doc, &[MOD1 | HOME]);
    let none = match state(&early, STATE) {
        Some(_) => early,
        None => poll_until(&mut worker, &doc, &early, HANG, |seen| {
            state(seen, STATE).is_some()
        }),
    };
    assert_eq!(
        state(&none, STATE),
        Some("0,twip"),
        "a plain paragraph has no indent"
    );
    worker
        .run(&doc, "paragraph.first_line", &["200"])
        .expect("two characters");
    let set = poll_until(&mut worker, &doc, &none, HANG, |seen| {
        state(seen, STATE) == Some("200,ic")
    });
    assert_eq!(state(&set, STATE), Some("200,ic"));
    let (indented, _) = cursor_after(&mut worker, &doc, &[MOD1 | HOME]);
    // The second paragraph, unindented: two characters in.
    let (second, _) = cursor_after(&mut worker, &doc, &[DOWN, HOME, RIGHT, RIGHT]);
    assert!(indented > start, "the first line moved in");
    assert_eq!(
        indented, second,
        "the indent is two of the line's own characters"
    );
    // DOCX keeps it as characters, not as a length.
    let docx = dir.path().join("indent.docx");
    doc.save_as(&mut worker, &crate::file_url(&docx), "docx")
        .expect("saves");
    let back = worker.load(&crate::file_url(&docx)).expect("reloads");
    click(&mut worker, &back, 150, 150);
    worker
        .post_key(&back, 0, MOD1 | HOME)
        .expect("to the start");
    let read = poll_until(&mut worker, &back, &Events::default(), HANG, |seen| {
        state(seen, STATE) == Some("200,ic")
    });
    assert_eq!(
        state(&read, STATE),
        Some("200,ic"),
        "DOCX brought back another indent"
    );
    let flat = saved(&dir, &mut worker, &doc, "indent.fodt");
    assert!(
        flat.contains(r#"loext:text-indent="2ic""#),
        "ODF writes the unit"
    );
}

#[test]
fn a_value_sent_again_after_a_mixed_state_arrives() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (_dir, mut worker, doc) = open(TWICE);
    click(&mut worker, &doc, 150, 150);
    cursor_after(&mut worker, &doc, &[MOD1 | HOME]);
    let mut seen = Events::default();
    let mut reach = |worker: &mut Worker, id: &str, values: &[&str], want: &str| {
        worker.run(&doc, id, values).expect("the command runs");
        seen = poll_until(worker, &doc, &seen, HANG, |seen| {
            state(seen, STATE) == Some(want)
        });
        assert_eq!(state(&seen, STATE), Some(want), "after {id}");
    };
    reach(&mut worker, "paragraph.first_line", &["200"], "200,ic");
    reach(&mut worker, "edit.select_all", &[], crate::MIXED);
    reach(&mut worker, "paragraph.first_line", &["-150"], "-150,ic");
    reach(&mut worker, "edit.undo", &[], crate::MIXED);
    // The same value as before the mixed state.
    reach(&mut worker, "edit.redo", &[], "-150,ic");
}

#[test]
fn a_zero_character_indent_keeps_the_list_level_s_hanging_indent() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/office/list-indent.docx");
    let doc = worker.load(&crate::file_url(&fixture)).expect("loads");
    let flat = saved(&dir, &mut worker, &doc, "list.fodt");
    let firsts = first_lines(&flat);
    // Zero-count items keep no first line of their own (#184).
    assert_eq!(
        firsts[1..5],
        [None, None, None, None],
        "the zero-count items"
    );
    // Body, level 9, is not numbered: the style's indent stays.
    assert_eq!(firsts[5].as_deref(), Some(r#"fo:text-indent="0.2917in""#));
    // Style numbering, base right indent: as before 0201.
    assert_eq!(firsts[6].as_deref(), Some(r#"fo:text-indent="0.2917in""#));
    // Equal texts: line ends differ as text starts.
    click(&mut worker, &doc, 150, 150);
    let mut ends = vec![cursor_after(&mut worker, &doc, &[MOD1 | HOME, END]).0];
    for _ in 1..6 {
        ends.push(cursor_after(&mut worker, &doc, &[DOWN, END]).0);
    }
    // Word's starts from the files: 420, 425, 567, 569.
    for (name, at, want) in [
        ("Alpha", ends[0], 149),
        ("Beta", ends[1], 147),
        ("Zero", ends[2], 5),
    ] {
        assert!(
            (at - ends[5] - want).abs() <= 3,
            "{name} ends {} twips past Body, not {want}",
            at - ends[5]
        );
    }
}

/// Each paragraph's own first-line indent, in order.
fn first_lines(flat: &str) -> Vec<Option<String>> {
    owned(flat, &["fo:text-indent=", "loext:text-indent="])
}

/// Each paragraph's own attribute starting so, in order.
fn owned(flat: &str, starts: &[&str]) -> Vec<Option<String>> {
    flat.split("<text:p text:style-name=\"")
        .skip(1)
        .map(|rest| {
            let name = &rest[..rest.find('"').expect("the name ends")];
            let style = flat
                .split("<style:style style:name=\"")
                .find(|at| at.starts_with(&format!("{name}\"")))
                .expect("its style");
            if style[..=style.find('>').expect("the tag ends")].ends_with("/>") {
                return None;
            }
            let props = &style[..style.find("</style:style>").expect("the style ends")];
            props
                .split_whitespace()
                .find(|part| starts.iter().any(|start| part.starts_with(start)))
                .map(|part| part.trim_end_matches("/>").to_string())
        })
        .collect()
}

#[test]
fn a_set_margin_leaves_the_list_its_own_indents() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/office/list-level.docx");
    let doc = worker.load(&crate::file_url(&fixture)).expect("loads");
    let flat = saved(&dir, &mut worker, &doc, "level.fodt");
    // Copied indents would freeze the level's (R27.95).
    let deep_first = Some(r#"fo:text-indent="0.139in""#.to_string());
    let firsts = [
        None,
        None,
        None,
        Some(r#"fo:text-indent="-0.2083in""#.to_string()),
        None,
        deep_first.clone(),
        deep_first.clone(),
        None,
        deep_first,
        None,
        None,
    ];
    assert_eq!(
        first_lines(&flat),
        firsts,
        "only the given hanging indent is the item's own"
    );
    // Deep: the numbering style's own indents; above it, the list's.
    let deep_left = Some(r#"fo:margin-left="0.6252in""#.to_string());
    let lefts = [
        None,
        Some(r#"fo:margin-left="0.2953in""#.to_string()),
        None,
        None,
        None,
        deep_left.clone(),
        deep_left.clone(),
        None,
        deep_left,
        None,
        None,
    ];
    assert_eq!(
        owned(&flat, &["fo:margin-left=", "loext:margin-left="]),
        lefts,
        "only the given left margin is the item's own"
    );
    // Each item at its level; the last follows the table.
    assert_eq!(
        depths(&flat),
        [2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 0],
        "the list levels"
    );
}

/// How deep in lists each paragraph sits, in order.
fn depths(flat: &str) -> Vec<usize> {
    let mut depth = 0usize;
    let mut found = Vec::new();
    let mut rest = flat;
    while let Some(at) = rest.find('<') {
        rest = &rest[at..];
        if rest.starts_with("<text:list ") || rest.starts_with("<text:list>") {
            depth += 1;
        } else if rest.starts_with("</text:list>") {
            depth -= 1;
        } else if rest.starts_with("<text:p ") || rest.starts_with("<text:p>") {
            found.push(depth);
        }
        rest = &rest[1..];
    }
    found
}

/// One empty paragraph at 22 pt, as #152 set it.
const EMPTY: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:style style:name="P1" style:family="paragraph"><style:text-properties fo:font-size="22pt" style:font-size-asian="22pt"/></style:style></office:automatic-styles>
 <office:body><office:text><text:p text:style-name="P1"/></office:text></office:body>
</office:document>"#;

#[test]
fn an_empty_paragraph_s_cursor_takes_the_first_line_indent() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (_dir, mut worker, doc) = open(EMPTY);
    click(&mut worker, &doc, 150, 150);
    let (start, early) = cursor_after(&mut worker, &doc, &[MOD1 | HOME]);
    worker
        .run(&doc, "paragraph.first_line", &["200"])
        .expect("two characters");
    // The kernel itself reports the moved cursor, before any key.
    let moved = |seen: &Events| {
        state(seen, STATE) == Some("200,ic") && seen.cursor.is_some_and(|at| at.0 != start)
    };
    let set = poll_until(&mut worker, &doc, &early, HANG, moved);
    assert!(moved(&set), "the empty line's cursor stays at {start}");
    let empty = set.cursor.expect("a cursor").0;
    worker.post_text(&doc, false, "中").expect("types");
    worker.post_text(&doc, true, "").expect("commits");
    let (typed, _) = cursor_after(&mut worker, &doc, &[MOD1 | HOME]);
    assert_eq!(
        empty, typed,
        "the empty line's cursor sits where its 22 pt text starts"
    );
}

#[test]
fn characters_count_the_text_s_own_size_not_the_default() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/office/char-indent.docx");
    let doc = worker.load(&crate::file_url(&fixture)).expect("loads");
    click(&mut worker, &doc, 150, 150);
    let (first, _) = cursor_after(&mut worker, &doc, &[MOD1 | HOME]);
    let (wrapped, _) = cursor_after(&mut worker, &doc, &[DOWN, HOME]);
    let (left, _) = cursor_after(&mut worker, &doc, &[DOWN, HOME]);
    let (hung, _) = cursor_after(&mut worker, &doc, &[DOWN, HOME]);
    let (under, _) = cursor_after(&mut worker, &doc, &[DOWN, HOME]);
    let (bare, _) = cursor_after(&mut worker, &doc, &[DOWN, HOME]);
    // Two 17 pt characters: 680 twips, not 480 (#202).
    assert!(
        (first - wrapped - 680).abs() <= 5,
        "first line indented {} twips",
        first - wrapped
    );
    assert!(
        (left - bare - 680).abs() <= 5,
        "left indented {} twips",
        left - bare
    );
    // Hanging adds to leftChars, as Word does (tdf#83844).
    assert!(
        (hung - bare - 1360).abs() <= 5,
        "hanging first line at {} twips",
        hung - bare
    );
    assert!(
        (under - bare - 2040).abs() <= 5,
        "hanging next line at {} twips",
        under - bare
    );
}

/// Auto first line; 17 pt text but the last character.
const AUTO: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles>
  <style:style style:name="P1" style:family="paragraph"><style:paragraph-properties style:auto-text-indent="true"/><style:text-properties fo:language="zh" fo:country="CN" style:language-asian="zh" style:country-asian="CN" fo:font-size="12pt" style:font-size-asian="12pt"/></style:style>
  <style:style style:name="P2" style:family="paragraph"><style:text-properties fo:language="zh" fo:country="CN" style:language-asian="zh" style:country-asian="CN" fo:font-size="12pt" style:font-size-asian="12pt"/></style:style>
  <style:style style:name="T1" style:family="text"><style:text-properties fo:font-size="17pt" style:font-size-asian="17pt"/></style:style>
 </office:automatic-styles>
 <office:body><office:text><text:p text:style-name="P1"><text:span text:style-name="T1">自动首行缩</text:span>进</text:p><text:p text:style-name="P2"><text:span text:style-name="T1">自动首行缩</text:span>进</text:p></office:text></office:body>
</office:document>"#;

#[test]
fn an_auto_first_line_keeps_the_paragraph_font_s_size() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (_dir, mut worker, doc) = open(AUTO);
    click(&mut worker, &doc, 150, 150);
    let (auto, _) = cursor_after(&mut worker, &doc, &[MOD1 | HOME]);
    let (plain, _) = cursor_after(&mut worker, &doc, &[DOWN, HOME]);
    // Twice the 12 pt paragraph font, as before 0217.
    assert!(
        (auto - plain - 480).abs() <= 5,
        "auto first line at {} twips",
        auto - plain
    );
}

fn office(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/office")
        .join(name)
}

#[test]
fn a_doc_keeps_its_twips_left_beside_a_first_line_in_characters() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let doc = worker
        .load(&crate::file_url(&office("cover.doc")))
        .expect("loads");
    click(&mut worker, &doc, 150, 150);
    let (twips, _) = cursor_after(&mut worker, &doc, &[MOD1 | HOME]);
    let (chars, _) = cursor_after(&mut worker, &doc, &[DOWN, HOME]);
    let (bare, _) = cursor_after(&mut worker, &doc, &[DOWN, HOME]);
    // Both lines start 2100 twips in (#237).
    assert!(
        (twips - bare - 2100).abs() <= 10,
        "twips line at {} twips",
        twips - bare
    );
    assert!(
        (chars - twips).abs() <= 10,
        "the characters line is {} twips off",
        chars - twips
    );
}

/// The document's own trailing space underline setting.
fn underlines(dir: &tempfile::TempDir, worker: &mut Worker, doc: &Doc, name: &str) -> bool {
    let xml = saved(dir, worker, doc, name);
    let at = xml
        .find("\"MsWordUlTrailSpace\"")
        .expect("the setting is saved");
    xml[at..]
        .split("</config:config-item>")
        .next()
        .expect("a value")
        .ends_with(">true")
}

#[test]
fn a_doc_underlines_trailing_spaces_unless_it_says_not_to() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let again = |source: &std::path::Path, name: &str, worker: &mut Worker| {
        let doc = worker.load(&crate::file_url(source)).expect("loads");
        let out = dir.path().join(name);
        doc.save_as(worker, &crate::file_url(&out), "doc")
            .expect("saves as DOC");
        let read = worker.load(&crate::file_url(&out)).expect("reloads");
        (
            underlines(&dir, worker, &doc, &format!("{name}.fodt")),
            underlines(&dir, worker, &read, &format!("{name}.read.fodt")),
        )
    };
    // fDntULTrlSpc clear: underlined, and so after a save (#237).
    let cover = again(&office("cover.doc"), "cover", &mut worker);
    assert_eq!(cover, (true, true), "cover.doc's trailing spaces");
    // A DOCX without ulTrailSpace keeps them bare through DOC.
    let plain = again(&office("char-indent.docx"), "plain", &mut worker);
    assert_eq!(plain, (false, false), "char-indent.docx's trailing spaces");
}

/// Left one character, hanging one, as `tdf80596-hanging.fodt` but smaller.
const HANGING: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles>
  <style:style style:name="P1" style:family="paragraph"><style:paragraph-properties style:auto-text-indent="false" loext:margin-left="1ic" loext:text-indent="-1ic"/></style:style>
 </office:automatic-styles>
 <office:body><office:text><text:p text:style-name="P1">悬挂缩进一个字符</text:p></office:text></office:body>
</office:document>"#;

#[test]
fn a_hanging_indent_in_characters_survives_a_doc() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (dir, mut worker, doc) = open(HANGING);
    let out = dir.path().join("hanging.doc");
    doc.save_as(&mut worker, &crate::file_url(&out), "doc")
        .expect("saves as DOC");
    let read = worker.load(&crate::file_url(&out)).expect("reloads");
    let xml = saved(&dir, &mut worker, &read, "hanging.fodt");
    // DOC writes left zero and first minus one (#237).
    assert!(
        xml.contains("loext:margin-left=\"1ic\"") && xml.contains("loext:text-indent=\"-1ic\""),
        "the hanging paragraph reads back: {}",
        xml.split("<style:paragraph-properties")
            .nth(1)
            .unwrap_or("")
    );
}

#[test]
fn a_zero_in_characters_yields_to_twips_either_side() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    for name in [
        "cover-zero-first.doc",
        "cover-zero-last.doc",
        "cover-styled-first.doc",
        "cover-styled-last.doc",
    ] {
        let doc = worker.load(&crate::file_url(&office(name))).expect("loads");
        click(&mut worker, &doc, 150, 150);
        cursor_after(&mut worker, &doc, &[MOD1 | HOME]);
        let (left, _) = cursor_after(&mut worker, &doc, &[DOWN, HOME]);
        let (bare, _) = cursor_after(&mut worker, &doc, &[DOWN, HOME]);
        // Zero characters beside 1504 twips, with or without style (#237).
        assert!(
            (left - bare - 1504).abs() <= 10,
            "{name}: left at {} twips",
            left - bare
        );
    }
}

/// Pixels across the top of page one.
const ACROSS: usize = 1020;

/// The longest dark horizontal run on the cover's page.
fn longest_rule(worker: &mut Worker, doc: &Doc) -> usize {
    let tile = doc
        .paint_tile(worker, (0, 0, 12240, 4800), (ACROSS as u32, 400))
        .expect("the tile paints");
    let dark = |px: &[u8; 4]| px[..3].iter().map(|c| u32::from(*c)).sum::<u32>() < 300;
    tile.pixels
        .as_chunks::<4>()
        .0
        .chunks(ACROSS)
        // Rows and columns past the border round the page.
        .skip(60)
        .map(|row| {
            row[60..]
                .chunk_by(|a, b| dark(a) == dark(b))
                .filter(|run| dark(&run[0]))
                .map(<[_]>::len)
                .max()
                .unwrap_or(0)
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn underlined_trailing_blanks_draw_their_line() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let mut rule = |name: &str| {
        let doc = worker.load(&crate::file_url(&office(name))).expect("loads");
        longest_rule(&mut worker, &doc)
    };
    // 24 blanks are 1800 twips, 150 pixels (#237).
    for name in ["cover.doc", "cover.docx"] {
        let px = rule(name);
        assert!(px > 120, "{name}: the longest rule is {px} pixels");
    }
    // Without ulTrailSpace, only the labels' strokes.
    let px = rule("cover-plain.docx");
    assert!(px < 60, "cover-plain.docx: a {px} pixel rule");
}

/// Per ink band: rightmost ink, longest rule's end and length.
fn rules(worker: &mut Worker, doc: &Doc) -> Vec<(usize, usize, usize)> {
    const SIDE: usize = 500;
    let tile = doc
        .paint_tile(worker, (0, 0, 6000, 6000), (SIDE as u32, SIDE as u32))
        .expect("the tile paints");
    let dark = |px: &[u8; 4]| px[..3].iter().map(|c| u32::from(*c)).sum::<u32>() < 300;
    let mut bands: Vec<(usize, usize, usize)> = Vec::new();
    let mut inside = false;
    // Only the page: its border is dark.
    for row in tile.pixels.as_chunks::<4>().0.chunks(SIDE).skip(30) {
        let row = &row[30..460];
        let Some(right) = row.iter().rposition(dark) else {
            inside = false;
            continue;
        };
        let mut at = 0;
        let mut best = (0, 0);
        for run in row.chunk_by(|a, b| dark(a) == dark(b)) {
            at += run.len();
            if dark(&run[0]) && run.len() > best.1 {
                best = (at + 30, run.len());
            }
        }
        let seen = (right + 31, best.0, best.1);
        match bands.last_mut() {
            Some(last) if inside => {
                last.0 = last.0.max(seen.0);
                if seen.2 > last.2 {
                    (last.1, last.2) = (seen.1, seen.2);
                }
            }
            _ => bands.push(seen),
        }
        inside = true;
    }
    bands
}

#[test]
fn trailing_blanks_draw_in_their_own_run_s_font() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let doc = worker
        .load(&crate::file_url(&office("cover-runs.docx")))
        .expect("loads");
    let bands = rules(&mut worker, &doc);
    let found: Vec<(usize, usize)> = bands
        .iter()
        .filter(|band| band.2 > 40)
        .map(|band| (band.1, band.2))
        .collect();
    assert_eq!(found.len(), 5, "five rules: {bands:?}");
    // The right margin: 284 border plus 3960 twips, 353.7 pixels.
    let margin = 4244 / 12;
    let near = |px: usize, want: usize| px.abs_diff(want) <= 4;
    // A plain blank before leaves the run 1800 twips (#237).
    assert!(near(found[0].1, 150), "after a plain blank: {bands:?}");
    // Only the underlined half of 24 blanks.
    assert!(near(found[1].1, 75), "half underlined: {bands:?}");
    // Big blanks, big label, centred: each stops at the margin.
    for (at, want) in [(2, 164), (3, 118), (4, 82)] {
        assert!(
            found[at].0 <= margin + 2 && near(found[at].1, want),
            "rule {at} of {bands:?}"
        );
    }
    // Right aligned, the blanks leave the label at the margin.
    let last = bands.last().expect("the right aligned label");
    assert!(
        last.0 + 6 >= margin,
        "the label ends at {}: {bands:?}",
        last.0
    );
}

#[test]
fn right_to_left_underlined_blanks_stay_in_their_cell() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let doc = worker
        .load(&crate::file_url(&office("cover-rtl.docx")))
        .expect("loads");
    const ACROSS_RTL: usize = 700;
    let tile = doc
        .paint_tile(&mut worker, (0, 0, 8400, 4200), (ACROSS_RTL as u32, 350))
        .expect("the tile paints");
    let dark = |px: &[u8; 4]| px[..3].iter().map(|c| u32::from(*c)).sum::<u32>() < 300;
    // Each row's longest dark run inside the border: start, end.
    let mut bands: Vec<(usize, usize)> = Vec::new();
    let mut inside = false;
    for row in tile.pixels.as_chunks::<4>().0.chunks(ACROSS_RTL).skip(30) {
        let mut at = 30;
        let mut best = (0, 0);
        for run in row[30..].chunk_by(|a, b| dark(a) == dark(b)) {
            if dark(&run[0]) && run.len() > best.1 - best.0 {
                best = (at, at + run.len());
            }
            at += run.len();
        }
        if best.1 - best.0 <= 30 {
            inside = false;
            continue;
        }
        // The right cell spans pixels 353.7 to 563.7.
        assert!(
            best.0 >= 353 && best.1 <= 565,
            "a rule spans {} to {} pixels",
            best.0,
            best.1
        );
        if !inside {
            bands.push(best);
        }
        inside = true;
    }
    // Start, centred and right aligned rows (#237).
    assert_eq!(bands.len(), 3, "{bands:?}");
    // An export takes another path; its rules stay right too.
    let png = dir.path().join("cover-rtl.png");
    doc.save_as(&mut worker, &crate::file_url(&png), "png")
        .expect("exports a PNG");
    let page = image::open(&png).expect("reads the PNG").to_rgba8();
    let width = page.width() as usize;
    // The cell border: 3960 of 7920 twips, less a pixel.
    let border = width / 2 - 1;
    for (y, row) in page.as_raw().as_chunks::<4>().0.chunks(width).enumerate() {
        let mut at = 0;
        for run in row.chunk_by(|a, b| dark(a) == dark(b)) {
            assert!(
                !dark(&run[0]) || run.len() <= 30 || at >= border,
                "row {y}: a rule from {at} of {width} pixels"
            );
            at += run.len();
        }
    }
}
