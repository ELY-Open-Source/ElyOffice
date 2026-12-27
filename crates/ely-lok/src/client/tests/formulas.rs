//! #271: formulas listed, inserted and changed by their place.

use std::path::Path;

use super::analysis::steps;
use super::independent::read_with;
use super::input::{open, saved};
use super::*;
use crate::review;

const TEXT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:body><office:text><text:p>first line</text:p><text:p>second line</text:p></office:text></office:body>
</office:document>"#;

/// Shift and the right arrow.
const EXTEND: i32 = 4096 | 1027;
const END: i32 = 1029;
const DELETE: i32 = 1286;
/// Long enough for a state already sent to arrive.
const SETTLE: std::time::Duration = std::time::Duration::from_secs(3);

fn listed(worker: &mut Worker, doc: &Doc) -> Vec<String> {
    let json = worker.values(doc, review::FORMULAS).expect("the formulas");
    let read = review::formulas(&json).expect("the formulas parse");
    read.into_iter().map(|it| it.expect("it runs")).collect()
}

fn lines(worker: &mut Worker, doc: &Doc) -> Vec<String> {
    let json = worker.values(doc, review::BODY).expect("the body");
    let read = review::body(&json).expect("the body parses");
    read.into_iter().map(|it| it.text).collect()
}

/// Inserts, or with `index` sets; `after` empty means the end.
fn put(
    worker: &mut Worker,
    doc: &Doc,
    formula: &str,
    after: &str,
    index: &str,
) -> std::io::Result<()> {
    worker.run(doc, "text.formula", &[formula, after, index])
}

/// Each saved frame's width, height and place on its line.
fn frames(xml: &str) -> Vec<[String; 3]> {
    xml.split("<draw:frame ")
        .skip(1)
        .map(|frame| {
            let tag = frame.split('>').next().expect("a tag");
            ["svg:width=\"", "svg:height=\"", "svg:y=\""].map(|name| {
                tag.split(name)
                    .nth(1)
                    .and_then(|rest| rest.split('"').next())
                    .unwrap_or_default()
                    .to_owned()
            })
        })
        .collect()
}

#[test]
fn formulas_go_in_by_place_and_leave_the_selection() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (dir, mut worker, doc) = open(TEXT);
    for _ in 0..5 {
        worker.post_key(&doc, 0, EXTEND).expect("a key");
    }
    let start = std::time::Instant::now();
    while doc.selection_text(&mut worker).expect("the selection") != "first" {
        assert!(start.elapsed() < HANG, "five letters get selected");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let before = steps(&mut worker, &doc);
    put(&mut worker, &doc, "a over b", "", "").expect("at the end");
    put(&mut worker, &doc, "x^2", "first", "").expect("after a match");
    assert_eq!(listed(&mut worker, &doc), ["x^2", "a over b"]);
    let body = lines(&mut worker, &doc);
    assert_eq!(body.len(), 4, "a paragraph each: {body:?}");
    assert_eq!((&*body[0], &*body[2]), ("first line", "second line"));
    assert_eq!(steps(&mut worker, &doc), before + 2, "one step each");
    let kept = doc.selection_text(&mut worker).expect("the selection");
    assert_eq!(kept, "first", "the selection stays");

    let refused = put(&mut worker, &doc, "y", "zebra", "").expect_err("no such text");
    assert!(crate::is_nothing(&refused), "{refused}");
    assert_eq!(lines(&mut worker, &doc), body, "a refusal changes nothing");
    assert_eq!(steps(&mut worker, &doc), before + 2, "nor adds a step");

    // One typed into the same document sits the same.
    worker
        .run(&doc, "formula.insert", &["a over b"])
        .expect("a typed one");
    let shapes = frames(&saved(&dir, &mut worker, &doc, "out.fodt"));
    assert_eq!(shapes.len(), 3, "{shapes:?}");
    assert!(shapes[0].iter().all(|it| !it.is_empty()), "{shapes:?}");
    assert_eq!(shapes[0], shapes[2], "typed, then inserted: {shapes:?}");

    for _ in 0..3 {
        worker.run(&doc, "edit.undo", &[]).expect("undone");
    }
    assert_eq!(lines(&mut worker, &doc), ["first line", "second line"]);
    for _ in 0..2 {
        worker.run(&doc, "edit.redo", &[]).expect("redone");
    }
    assert_eq!(listed(&mut worker, &doc), ["x^2", "a over b"]);
}

#[test]
fn a_formula_from_word_is_set_by_its_number() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/office/formulas.docx");
    let doc = worker.load(&crate::file_url(&source)).expect("loads");
    let was = listed(&mut worker, &doc);
    assert_eq!(was.len(), 24, "{was:?}");
    assert!(was[0].contains("over"), "the first in order: {was:?}");
    for index in ["0", "25"] {
        put(&mut worker, &doc, "z", "", index).expect_err("no such formula");
    }
    let before = steps(&mut worker, &doc);
    put(&mut worker, &doc, "c over d", "", "1").expect("the first is set");
    assert_eq!(steps(&mut worker, &doc), before + 1, "one step");
    let now = listed(&mut worker, &doc);
    assert_eq!((&*now[0], &now[1..]), ("c over d", &was[1..]));
    let out = dir.path().join("out.docx");
    doc.save_as(&mut worker, &crate::file_url(&out), "docx")
        .expect("saves");
    read_with("ooxml_word.py", &out, "formula-edited");
    worker.run(&doc, "edit.undo", &[]).expect("undone");
    assert_eq!(listed(&mut worker, &doc), was, "undone in its place");
    worker.run(&doc, "edit.redo", &[]).expect("redone");
    assert_eq!(listed(&mut worker, &doc), now, "and done again");
}

#[test]
fn a_recorded_set_leaves_no_mark() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    // As changing one by hand does.
    for answer in ["track.accept_all", "track.reject_all"] {
        let (_dir, mut worker, doc) = open(TEXT);
        put(&mut worker, &doc, "a", "first", "").expect("one");
        put(&mut worker, &doc, "b", "", "").expect("another");
        worker.run(&doc, "track.toggle", &[]).expect("recording");
        // A change to answer: the first letter goes.
        worker.post_key(&doc, 0, DELETE).expect("a key");
        let start = std::time::Instant::now();
        while lines(&mut worker, &doc)[0] != "irst line" {
            assert!(start.elapsed() < HANG, "the letter is marked deleted");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        put(&mut worker, &doc, "c", "", "1").expect("set");
        assert_eq!(listed(&mut worker, &doc), ["c", "b"]);
        worker.run(&doc, answer, &[]).expect(answer);
        assert_eq!(listed(&mut worker, &doc), ["c", "b"], "{answer}");
    }
}

/// A formula frame, `text` as its StarMath.
fn framed(anchor: &str, style: &str, text: &str) -> String {
    format!(
        r#"<draw:frame draw:style-name="{style}" text:anchor-type="{anchor}" svg:width="1cm" svg:height="1cm" svg:y="-0.5cm"><draw:object><math xmlns="http://www.w3.org/1998/Math/MathML"><semantics><mi>{text}</mi><annotation encoding="StarMath 5.0">{text}</annotation></semantics></math></draw:object></draw:frame>"#
    )
}

/// A document whose one paragraph holds `frames`.
fn holding(frames: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
 xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles>
  <style:style style:name="Plain" style:family="graphic"><style:graphic-properties style:vertical-pos="from-top" style:vertical-rel="baseline" fo:border="none" fo:padding="0cm"/></style:style>
  <style:style style:name="Spaced" style:family="graphic"><style:graphic-properties style:vertical-pos="from-top" style:vertical-rel="baseline" fo:border="none" fo:padding="0cm" fo:margin-top="0.2cm"/></style:style>
  <style:style style:name="Boxed" style:family="graphic"><style:graphic-properties style:vertical-pos="from-top" style:vertical-rel="baseline" fo:border="0.1cm solid #000000" fo:padding="0.4cm"/></style:style>
 </office:automatic-styles>
 <office:body><office:text><text:p>{frames}held</text:p></office:text></office:body>
</office:document>"#
    )
}

#[test]
fn formulas_at_one_paragraph_keep_their_order() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let text = holding(
        &["a", "b", "c"]
            .map(|it| framed("paragraph", "Plain", it))
            .join(""),
    );
    let (_dir, mut worker, doc) = open(&text);
    assert_eq!(listed(&mut worker, &doc), ["a", "b", "c"]);
    let before = steps(&mut worker, &doc);
    put(&mut worker, &doc, "x", "", "1").expect("set");
    assert_eq!(listed(&mut worker, &doc), ["x", "b", "c"]);
    put(&mut worker, &doc, "y", "", "1").expect("set again");
    assert_eq!(listed(&mut worker, &doc), ["y", "b", "c"]);
    assert_eq!(steps(&mut worker, &doc), before + 2, "one step each");
    let named = worker.values(&doc, ".uno:Undo").expect("the history");
    assert!(!named.contains('$'), "{named}");
    for _ in 0..2 {
        worker.run(&doc, "edit.undo", &[]).expect("undone");
    }
    assert_eq!(listed(&mut worker, &doc), ["a", "b", "c"]);
    worker.run(&doc, "edit.redo", &[]).expect("redone");
    assert_eq!(listed(&mut worker, &doc), ["x", "b", "c"]);
}

#[test]
fn a_border_and_padding_count_in_size_and_baseline() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let text = holding(
        &["Plain", "Boxed"]
            .map(|it| framed("as-char", it, "a"))
            .join(""),
    );
    let (dir, mut worker, doc) = open(&text);
    let before = steps(&mut worker, &doc);
    let was = frames(&saved(&dir, &mut worker, &doc, "was.fodt"));
    // At first set the frames leave the file's made-up size.
    for index in ["1", "2"] {
        put(&mut worker, &doc, "a", "", index).expect("set");
    }
    let fitted = frames(&saved(&dir, &mut worker, &doc, "fitted.fodt"));
    for index in ["1", "2"] {
        put(&mut worker, &doc, "a over b", "", index).expect("set");
    }
    let set = frames(&saved(&dir, &mut worker, &doc, "set.fodt"));
    assert_ne!(set, fitted, "a fraction is taller");
    assert_eq!(steps(&mut worker, &doc), before + 4, "one step each");
    let [plain, boxed]: [[String; 3]; 2] = set.clone().try_into().expect("two frames");
    let cm = |it: &str| -> f64 {
        let (n, unit) = it.split_at(it.len() - 2);
        n.parse::<f64>().expect("a length") * if unit == "in" { 2.54 } else { 1.0 }
    };
    // 0.1 of line and 0.4 of padding a side.
    for (side, more) in [(0, 1.0), (1, 1.0), (2, -0.5)] {
        let got = cm(&boxed[side]) - cm(&plain[side]);
        assert!((got - more).abs() < 0.02, "{side}: {plain:?} {boxed:?}");
    }
    for _ in 0..2 {
        worker.run(&doc, "edit.undo", &[]).expect("undone");
    }
    let back = frames(&saved(&dir, &mut worker, &doc, "back.fodt"));
    assert_eq!(back, fitted, "undo brings the size and place back");
    for _ in 0..2 {
        worker.run(&doc, "edit.undo", &[]).expect("undone");
    }
    // Writer's own refit must add no step.
    let first = frames(&saved(&dir, &mut worker, &doc, "first.fodt"));
    let place = |all: &[[String; 3]]| all.iter().map(|it| it[2].clone()).collect::<Vec<_>>();
    assert_ne!(place(&was), place(&fitted), "the file has its own place");
    assert_eq!(place(&first), place(&was), "which undo brings back");
    assert_eq!(steps(&mut worker, &doc), before, "all undone");
    for _ in 0..4 {
        worker.run(&doc, "edit.redo", &[]).expect("redone");
    }
    assert_eq!(listed(&mut worker, &doc), ["a over b", "a over b"]);
    let again = frames(&saved(&dir, &mut worker, &doc, "again.fodt"));
    assert_eq!(again, set, "redo brings them back");
}

/// Clicks the formula `x`, `y` twips into the text.
fn select(worker: &mut Worker, doc: &Doc, x: i32, y: i32) {
    for kind in [0, 1] {
        let click = Mouse {
            kind,
            // The page border, then its margin.
            x: 284 + 1134 + x,
            y: 284 + 1134 + y,
            count: 1,
            buttons: 1,
            modifiers: 0,
        };
        worker.post_mouse(doc, click).expect("the click posts");
    }
    let seen = poll_until(worker, doc, &Events::default(), HANG, |seen| {
        seen.graphic.is_some()
    });
    assert!(seen.graphic.is_some(), "the click selects the formula");
}

#[test]
fn a_selected_formula_stays_selected_when_set() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (_dir, mut worker, doc) = open(TEXT);
    put(&mut worker, &doc, "a over b", "first", "").expect("one");
    // On the second line.
    select(&mut worker, &doc, 150, 276 + 250);
    put(&mut worker, &doc, "c over d", "", "1").expect("set");
    assert_eq!(listed(&mut worker, &doc), ["c over d"]);
    worker.post_key(&doc, 0, DELETE).expect("a key");
    let start = std::time::Instant::now();
    while !listed(&mut worker, &doc).is_empty() {
        assert!(start.elapsed() < HANG, "Delete takes the selected formula");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let body = lines(&mut worker, &doc);
    assert_eq!((&*body[0], &*body[2]), ("first line", "second line"));
}

#[test]
fn a_match_over_a_deleted_break_takes_the_formula_after_it() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let text = TEXT.replace(
        "<text:p>second line</text:p>",
        "<text:p>second line</text:p><text:p>linesecond again</text:p>",
    );
    let (_dir, mut worker, doc) = open(&text);
    worker.run(&doc, "track.toggle", &[]).expect("recording");
    for key in [END, DELETE] {
        worker.post_key(&doc, 0, key).expect("a key");
    }
    let start = std::time::Instant::now();
    while lines(&mut worker, &doc)[0] != "first linesecond line" {
        assert!(start.elapsed() < HANG, "the break is marked deleted");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    put(&mut worker, &doc, "x", "linesecond", "").expect("the first match");
    let body = lines(&mut worker, &doc);
    assert_eq!(body.len(), 3, "{body:?}");
    assert_eq!(
        (&*body[0], &*body[2]),
        ("first linesecond line", "linesecond again")
    );
}

#[test]
fn a_formula_wider_than_the_text_is_one_step() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let long = vec!["alpha"; 60].join(" + ");
    let (dir, mut worker, doc) = open(TEXT);
    put(&mut worker, &doc, "a", "first", "").expect("a short one");
    let short = frames(&saved(&dir, &mut worker, &doc, "short.fodt"));
    let before = steps(&mut worker, &doc);
    put(&mut worker, &doc, &long, "", "1").expect("set");
    let set = frames(&saved(&dir, &mut worker, &doc, "set.fodt"));
    assert_eq!(steps(&mut worker, &doc), before + 1, "set: {set:?}");
    put(&mut worker, &doc, &long, "", "").expect("inserted");
    let both = frames(&saved(&dir, &mut worker, &doc, "both.fodt"));
    assert_eq!(steps(&mut worker, &doc), before + 2, "inserted: {both:?}");
    assert_eq!(both[0], both[1], "set as inserted");
    for _ in 0..2 {
        worker.run(&doc, "edit.undo", &[]).expect("undone");
    }
    let back = frames(&saved(&dir, &mut worker, &doc, "back.fodt"));
    assert_eq!(back, short, "undone");
    for _ in 0..2 {
        worker.run(&doc, "edit.redo", &[]).expect("redone");
    }
    let again = frames(&saved(&dir, &mut worker, &doc, "again.fodt"));
    assert_eq!(again, both, "redone");
    assert_eq!(steps(&mut worker, &doc), before + 2, "no more steps");
}

#[test]
fn a_formula_marked_deleted_is_not_listed() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (_dir, mut worker, doc) = open(TEXT);
    put(&mut worker, &doc, "a", "first", "").expect("one");
    worker.run(&doc, "track.toggle", &[]).expect("recording");
    worker.run(&doc, "edit.select_all", &[]).expect("all");
    worker.post_key(&doc, 0, DELETE).expect("a key");
    let start = std::time::Instant::now();
    while !lines(&mut worker, &doc).concat().is_empty() {
        assert!(start.elapsed() < HANG, "the text is marked deleted");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(listed(&mut worker, &doc).is_empty(), "it is deleted");
    worker.run(&doc, "track.reject_all", &[]).expect("rejected");
    assert_eq!(listed(&mut worker, &doc), ["a"], "it is back");
}

#[test]
fn a_formula_spaced_above_sits_as_a_typed_one() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let text = holding(&framed("as-char", "Spaced", "a"));
    let (dir, mut worker, doc) = open(&text);
    put(&mut worker, &doc, "a over b", "", "1").expect("set");
    let set = frames(&saved(&dir, &mut worker, &doc, "set.fodt"));
    // Typed over, it keeps its spacing; Writer places it.
    select(&mut worker, &doc, 85, 113 + 250);
    worker
        .run(&doc, "formula.insert", &["a over b"])
        .expect("typed over");
    let xml = saved(&dir, &mut worker, &doc, "typed.fodt");
    assert_eq!(listed(&mut worker, &doc), ["a over b"]);
    let spaced = |xml: &str| -> Vec<String> {
        let above = xml.split("fo:margin-top=\"").skip(1);
        above
            .map(|it| it[..it.find('"').expect("closed")].to_owned())
            .collect()
    };
    let above = spaced(&xml);
    assert!(above.iter().any(|it| it.starts_with("0.07")), "{above:?}");
    assert_eq!(frames(&xml), set);
}

#[test]
fn a_formula_too_deep_changes_nothing() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    // Two stop the parser, two only the layout.
    for deep in [
        format!("{}a{}", "{".repeat(800), "}".repeat(800)),
        vec!["a"; 1600].join("+"),
        vec!["a"; 1200].join("+"),
        vec!["a"; 1200].join(" cdot "),
    ] {
        let kind = format!("{} long, {}", deep.len(), &deep[..8]);
        let (dir, mut worker, doc) = open(TEXT);
        put(&mut worker, &doc, "a over b", "first", "").expect("one");
        let shapes = frames(&saved(&dir, &mut worker, &doc, "was.fodt"));
        let (body, before) = (lines(&mut worker, &doc), steps(&mut worker, &doc));
        for (after, index) in [("", "1"), ("", "1"), ("", ""), ("second", "")] {
            let refused = put(&mut worker, &doc, &deep, after, index).expect_err("too deep");
            assert!(crate::is_nothing(&refused), "{kind}: {refused}");
            assert_eq!(listed(&mut worker, &doc), ["a over b"], "{kind}");
            assert_eq!(lines(&mut worker, &doc), body, "{kind}");
            assert_eq!(steps(&mut worker, &doc), before, "{kind}: no step");
        }
        let kept = frames(&saved(&dir, &mut worker, &doc, "kept.fodt"));
        assert_eq!(kept, shapes, "{kind}");
        put(&mut worker, &doc, "c", "", "1").expect("the next one is set");
        worker.run(&doc, "edit.undo", &[]).expect("undone");
        assert_eq!(listed(&mut worker, &doc), ["a over b"], "{kind}");
        worker.run(&doc, "edit.redo", &[]).expect("redone");
        let out = dir.path().join("out.odt");
        doc.save_as(&mut worker, &crate::file_url(&out), "odt")
            .expect("saves");
        let again = worker.load(&crate::file_url(&out)).expect("loads");
        assert_eq!(listed(&mut worker, &again), ["c"], "{kind}: saved");
    }
}

/// The modified states reported since `from`, in order.
fn marks(worker: &mut Worker, doc: &Doc, from: &Events) -> (Events, Vec<String>) {
    let seen = poll_until(worker, doc, from, SETTLE, |_| false);
    let all = seen.states.iter();
    let marks = all.filter(|(name, _)| name == ".uno:ModifiedStatus");
    let marks = marks.map(|(_, state)| state.clone()).collect();
    (seen, marks)
}

#[test]
fn a_refused_formula_leaves_the_modified_state_alone() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let (dir, mut worker, doc) = open(TEXT);
    put(&mut worker, &doc, "a over b", "", "").expect("one");
    // Word's own format gives the text braces.
    for (kind, text) in [("odt", "a over b"), ("docx", "{a} over {b}")] {
        let url = crate::file_url(&dir.path().join(format!("out.{kind}")));
        doc.save_as(&mut worker, &url, kind).expect("saves");
        // Its own process, so no other document's state comes in.
        let profile = dir.path().join(format!("profile-{kind}"));
        let mut worker = Worker::spawn(&install, &profile).expect("the worker");
        let doc = worker.load(&url).expect("loads");
        let deep = [
            format!("{}a{}", "{".repeat(800), "}".repeat(800)),
            vec!["a"; 1200].join("+"),
        ];
        let refuse = |worker: &mut Worker| {
            for (formula, index) in [(&deep[0], "1"), (&deep[1], "1"), (&deep[0], "")] {
                let refused = put(worker, &doc, formula, "", index).expect_err("too deep");
                assert!(crate::is_nothing(&refused), "{kind}: {refused}");
            }
            assert_eq!(listed(worker, &doc)[0], text, "{kind}");
        };
        let (seen, loaded) = marks(&mut worker, &doc, &Events::default());
        assert!(
            !loaded.contains(&"true".into()),
            "{kind}: the load marked it"
        );
        refuse(&mut worker);
        let (seen, clean) = marks(&mut worker, &doc, &seen);
        assert!(clean.is_empty(), "{kind}: a saved one, {clean:?}");
        put(&mut worker, &doc, "d", "", "").expect("another");
        let (seen, edited) = marks(&mut worker, &doc, &seen);
        assert_eq!(edited.last().map(String::as_str), Some("true"), "{kind}");
        refuse(&mut worker);
        let (_, kept) = marks(&mut worker, &doc, &seen);
        assert!(kept.is_empty(), "{kind}: an edited one, {kept:?}");
    }
}

#[test]
fn a_formula_set_after_a_refusal_outlives_the_cache() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (_dir, mut worker, doc) = open(TEXT);
    // Writer keeps the last 20 running, and stores changed ones.
    let many: Vec<String> = (0..45).map(|n| format!("x_{n}")).collect();
    for formula in &many {
        put(&mut worker, &doc, formula, "", "").expect("one more");
    }
    assert_eq!(listed(&mut worker, &doc), many);
    let deep = format!("{}a{}", "{".repeat(800), "}".repeat(800));
    put(&mut worker, &doc, &deep, "", "1").expect_err("too deep");
    put(&mut worker, &doc, "c", "", "1").expect("the next one is set");
    let mut wanted = many;
    wanted[0] = "c".into();
    for _ in 0..2 {
        assert_eq!(listed(&mut worker, &doc), wanted);
    }
}

#[test]
fn a_typed_formula_too_deep_changes_nothing() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (_dir, mut worker, doc) = open(TEXT);
    for _ in 0..5 {
        worker.post_key(&doc, 0, EXTEND).expect("a key");
    }
    let start = std::time::Instant::now();
    while doc.selection_text(&mut worker).expect("the selection") != "first" {
        assert!(start.elapsed() < HANG, "five letters get selected");
    }
    let (body, before) = (lines(&mut worker, &doc), steps(&mut worker, &doc));
    let long = vec!["a"; 20_000].join(" + ");
    let deep = format!("{}a{}", "{".repeat(800), "}".repeat(800));
    for formula in [&deep, &long] {
        let refused = worker
            .run(&doc, "formula.insert", &[formula])
            .expect_err("too deep");
        assert!(crate::is_refused(&refused), "{refused}");
        assert_eq!(lines(&mut worker, &doc), body);
        assert_eq!(steps(&mut worker, &doc), before, "no step");
        let kept = doc.selection_text(&mut worker).expect("the selection");
        assert_eq!(kept, "first", "the selection stays");
    }
    // The next goes over the selection, and is selected itself.
    worker
        .run(&doc, "formula.insert", &["a over b"])
        .expect("one that fits");
    assert_eq!(listed(&mut worker, &doc), ["a over b"]);
    let refused = worker
        .run(&doc, "formula.insert", &[&deep])
        .expect_err("over a formula");
    assert!(crate::is_refused(&refused), "{refused}");
    assert_eq!(listed(&mut worker, &doc), ["a over b"], "it stays");
    assert_eq!(steps(&mut worker, &doc), before + 1);
}

#[test]
fn what_goes_after_a_match_stays_in_its_section() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let table = |inside: &str| {
        format!(
            r#"<table:table><table:table-column/><table:table-row><table:table-cell office:value-type="string">{inside}</table:table-cell></table:table-row></table:table>"#
        )
    };
    let text = TEXT
        .replace("office:version", "xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" office:version")
        .replace(
            "<text:p>second line</text:p>",
            &format!(
                r#"<text:section text:name="Plain"><text:p>one</text:p><text:p>two</text:p>{}<text:p>three</text:p><text:p>four</text:p></text:section><text:section text:name="Kept" text:protected="true"><text:p>five</text:p><text:p>six</text:p></text:section><text:p>seven</text:p><text:table-of-content text:name="Contents"><text:table-of-content-source/><text:index-body><text:p>eight</text:p><text:p>nine</text:p></text:index-body></text:table-of-content><text:p>ten</text:p>"#,
                table(&format!("<text:p>cell</text:p>{}<text:p>rest</text:p>", table("<text:p>deep</text:p>")))
            ),
        );
    let (dir, mut worker, doc) = open(&text);
    let picture = dir.path().join("dot.svg");
    std::fs::write(&picture, r#"<svg xmlns="http://www.w3.org/2000/svg" width="20pt" height="20pt"><rect width="100%" height="100%"/></svg>"#).expect("a picture");
    let url = crate::file_url(&picture);
    let body = lines(&mut worker, &doc);
    assert_eq!(
        body,
        [
            "first line",
            "one",
            "two",
            "cell",
            "deep",
            "rest",
            "three",
            "four",
            "five",
            "six",
            "seven",
            "eight",
            "nine",
            "ten"
        ]
    );
    // Where each lands, and whether the first section holds it.
    for (find, at, inside) in [
        ("one", 2, true),
        ("cell", 6, true),
        ("deep", 6, true),
        ("four", 8, true),
        ("five", 10, false),
        ("eight", 13, false),
    ] {
        for (command, args, shown) in [
            ("text.formula", ["x", find, ""], ""),
            ("text.image", [&*url, find, ""], ""),
            ("text.table", ["new", find, "false"], "new"),
        ] {
            worker.run(&doc, command, &args).expect(command);
            let mut wanted: Vec<&str> = body.iter().map(String::as_str).collect();
            wanted.insert(at, shown);
            assert_eq!(lines(&mut worker, &doc), wanted, "{command} {find}");
            let xml = saved(&dir, &mut worker, &doc, "out.fodt");
            let new = match command {
                "text.table" => xml.find(">new<"),
                _ => xml.find("<draw:frame "),
            };
            let end = xml.find("</text:section>").expect("a section");
            assert_eq!(new.expect("the new one") < end, inside, "{command} {find}");
            worker.run(&doc, "edit.undo", &[]).expect("undone");
            assert_eq!(lines(&mut worker, &doc), body, "{command} {find} undone");
        }
    }
}

#[test]
fn a_document_with_formulas_is_unsaved_until_it_is_saved() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (dir, mut worker, doc) = open(TEXT);
    let (mut seen, _) = marks(&mut worker, &doc, &Events::default());
    let last = |marks: &[String]| marks.last().cloned();
    let mut known = None;
    // The first dirties the document, the second does not again.
    for nth in ["first", "second"] {
        worker
            .run(&doc, "formula.insert", &["a over b"])
            .expect("a typed one");
        let (next, now) = marks(&mut worker, &doc, &seen);
        known = last(&now).or(known);
        assert_eq!(known.as_deref(), Some("true"), "{nth}: {now:?}");
        seen = next;
    }
    // Past some twenty, Writer stores and unloads the oldest.
    for n in 0..45 {
        put(&mut worker, &doc, &format!("x_{n}"), "", "").expect("one more");
    }
    let (seen, grown) = marks(&mut worker, &doc, &seen);
    assert!(!grown.contains(&"false".into()), "grown: {grown:?}");
    listed(&mut worker, &doc);
    let (seen, read) = marks(&mut worker, &doc, &seen);
    assert!(!read.contains(&"false".into()), "listed: {read:?}");
    let url = crate::file_url(&dir.path().join("out.odt"));
    doc.save_owned(&mut worker, &url, "odt").expect("saves");
    let (_, stored) = marks(&mut worker, &doc, &seen);
    assert_eq!(last(&stored).as_deref(), Some("false"), "{stored:?}");
}

/// A saved document with more formulas than Writer keeps running.
fn many(dir: &tempfile::TempDir, worker: &mut Worker, name: &str) -> Doc {
    let path = dir.path().join("many.fodt");
    std::fs::write(&path, TEXT).expect("the text");
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    for n in 0..45 {
        put(worker, &doc, &format!("x_{n}"), "", "").expect("one more");
    }
    let url = crate::file_url(&dir.path().join(name));
    doc.save_as(worker, &url, "odt").expect("saves");
    worker.close_doc(doc).expect("closes");
    worker.load(&url).expect("loads again")
}

#[test]
fn a_changed_formula_put_out_of_the_cache_is_still_unsaved() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (dir, mut worker, _first) = open(TEXT);
    let doc = many(&dir, &mut worker, "own.odt");
    let (seen, _) = marks(&mut worker, &doc, &Events::default());
    put(&mut worker, &doc, "c", "", "1").expect("set");
    let (seen, changed) = marks(&mut worker, &doc, &seen);
    assert_eq!(changed.last().map(String::as_str), Some("true"));
    // Reading them all stores the changed one and unloads it.
    assert_eq!(listed(&mut worker, &doc)[0], "c");
    let (_, read) = marks(&mut worker, &doc, &seen);
    assert!(!read.contains(&"false".into()), "{read:?}");
}

#[test]
fn a_deleted_formula_does_not_report_the_document_saved() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (_dir, mut worker, doc) = open(TEXT);
    put(&mut worker, &doc, "a over b", "first", "").expect("one");
    // On the second line.
    select(&mut worker, &doc, 150, 276 + 250);
    put(&mut worker, &doc, "c over d", "", "1").expect("set");
    let (seen, _) = marks(&mut worker, &doc, &Events::default());
    worker.post_key(&doc, 0, DELETE).expect("a key");
    let (_, deleted) = marks(&mut worker, &doc, &seen);
    assert!(listed(&mut worker, &doc).is_empty(), "Delete takes it");
    assert!(!deleted.contains(&"false".into()), "{deleted:?}");
}

#[test]
fn one_document_s_formulas_leave_another_s_state_alone() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (dir, mut worker, edited) = open(TEXT);
    let clean = many(&dir, &mut worker, "other.odt");
    put(&mut worker, &edited, "a", "", "").expect("one");
    put(&mut worker, &edited, "b", "", "1").expect("set");
    let (seen, _) = marks(&mut worker, &clean, &Events::default());
    let (kept, _) = marks(&mut worker, &edited, &Events::default());
    // All share one cache: these push the other out.
    assert_eq!(listed(&mut worker, &clean).len(), 45);
    let (_, told) = marks(&mut worker, &clean, &seen);
    assert!(told.is_empty(), "the clean one: {told:?}");
    let (_, told) = marks(&mut worker, &edited, &kept);
    assert!(!told.contains(&"false".into()), "the edited one: {told:?}");
}
