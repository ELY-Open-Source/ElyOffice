//! What the kernel makes of every formula the tables give.

use ely_lok::{Doc, Worker, review};

use super::{samples, starmath};

const BLANK: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:body><office:text><text:p/></office:text></office:body>
</office:document>"#;

/// The page's top part, in twips and pixels.
const TOP: ((i32, i32, i32, i32), (u32, u32)) = ((0, 0, 9600, 4800), (1920, 960));

fn blank(dir: &std::path::Path) -> Option<(Worker, Doc)> {
    let install = ely_lok::test_install()?;
    let mut worker = Worker::spawn(&install, &dir.join("profile")).expect("the worker");
    let source = dir.join("blank.fodt");
    std::fs::write(&source, BLANK).expect("the sample writes");
    let doc = worker
        .load(&ely_lok::file_url(&source))
        .expect("the sample loads");
    Some((worker, doc))
}

/// Puts `star` over the last one, as the box does.
fn insert(worker: &mut Worker, doc: &Doc, star: &str) {
    worker
        .run(doc, "formula.insert", &[star])
        .unwrap_or_else(|error| panic!("{star}: {error}"));
    let read = worker.values(doc, ".uno:Formula").expect("it reads back");
    let read = review::formula(&read).expect("the reading parses");
    assert_eq!(read.as_deref(), Some(star));
}

/// The document saved as `kind`.
fn saved(worker: &mut Worker, doc: &Doc, dir: &std::path::Path, kind: &str) -> std::path::PathBuf {
    let out = dir.join(format!("out.{kind}"));
    doc.save_as(worker, &ely_lok::file_url(&out), kind)
        .expect("the save works");
    out
}

/// The dark and red pixels; an error is red.
fn ink(worker: &mut Worker, doc: &Doc) -> (usize, usize) {
    let tile = doc.paint_tile(worker, TOP.0, TOP.1).expect("a tile");
    let pixels = tile.pixels.as_chunks::<4>().0;
    let dark = |px: &&[u8; 4]| px[..3].iter().all(|part| *part < 100);
    // Windows tints black edges, with green 39 or more.
    let red = |px: &&[u8; 4]| px[2] > 120 && px[0] < 24 && px[1] < 24;
    (
        pixels.iter().filter(dark).count(),
        pixels.iter().filter(red).count(),
    )
}

/// The tables' formulas draw with no error's red mark.
#[test]
fn every_command_of_the_tables_draws() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let Some((mut worker, doc)) = blank(dir.path()) else {
        return;
    };
    let (empty, _) = ink(&mut worker, &doc);
    let mut put = |formula: &str| {
        insert(&mut worker, &doc, formula);
        ink(&mut worker, &doc)
    };
    assert_eq!(put("a").1, 0, "a plain letter has no red");
    let mut wrong = Vec::new();
    for latex in samples() {
        let star = starmath(&latex).expect("the tables translate");
        // Each follows a broken one, whose mark must go.
        assert!(put("a over").1 > 0, "a broken formula has red");
        let (dark, red) = put(&star);
        if red > 0 || dark <= empty {
            wrong.push(format!("{latex} as {star}: {dark} dark, {red} red"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The limits end before what the operator takes.
#[test]
fn a_minus_after_the_limits_stays_out_of_them() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let Some((mut worker, doc)) = blank(dir.path()) else {
        return;
    };
    for (latex, end) in [
        (r"\sum_{i=1}^{n} -x", "</munderover>"),
        (r"\int\limits_0^1 -x", "</munderover>"),
        (r"\lim_{y\to0} -x", "</munder>"),
    ] {
        insert(&mut worker, &doc, &starmath(latex).expect("it translates"));
        let out = saved(&mut worker, &doc, dir.path(), "fodt");
        let xml = std::fs::read_to_string(&out).expect("the save reads");
        let (limits, rest) = xml.split_once(end).expect(latex);
        let minus = |math: &str| math.contains('\u{2212}') || math.contains(">-<");
        assert!(!minus(limits) && minus(rest), "{latex}: {xml}");
    }
}

/// Word's own operator carries the limits.
#[test]
fn word_gets_the_limits() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let Some((mut worker, doc)) = blank(dir.path()) else {
        return;
    };
    for latex in [r"\sum_{q}^{w} x", r"\int_q^w x", r"\oint\nolimits_q^w x"] {
        insert(&mut worker, &doc, &starmath(latex).expect("it translates"));
        let out = saved(&mut worker, &doc, dir.path(), "docx");
        let file = std::fs::File::open(&out).expect("the save opens");
        let mut parts = zip::ZipArchive::new(file).expect("a package");
        let body = parts.by_name("word/document.xml").expect("a body");
        let xml = std::io::read_to_string(body).expect("the body reads");
        let part = |name: &str| {
            let (_, rest) = xml.split_once(&format!("<m:{name}>")).expect(latex);
            rest.split_once(&format!("</m:{name}>")).expect(latex).0
        };
        assert!(part("sub").contains(">q<"), "{latex}: {xml}");
        assert!(part("sup").contains(">w<"), "{latex}: {xml}");
        assert!(!xml.contains("Hide"), "{latex}: {xml}");
    }
}

/// The largest the translator lets go never ends the kernel.
#[test]
fn the_largest_formulas_go_in_and_open_again() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let Some((mut worker, doc)) = blank(dir.path()) else {
        return;
    };
    for (open, middle, close) in [
        ("x+", "x", ""),
        (r"x\times ", "x", ""),
        ("x=", "x", ""),
        ("-", "x", ""),
        (r"\neg ", "x", ""),
        (r"\sum ", "x", ""),
        (r"\int_a^b ", "x", ""),
        ("(", "x", ")"),
        ("(-", "x", ")"),
        ("{-", "x", "}"),
        ("x^{", "x", "}"),
        (r"\sum_{", "x", "}x"),
        (r"\sqrt{", "x", "}"),
        (r"\sqrt[3]{-", "x", "}"),
        (r"\frac{", "x", "}{2}"),
        (r"\frac{2}{-\neg ", "x", "}"),
        (r"\binom{", "x", "}{2}"),
        (r"\mathbf{\hat{", "x", "}}"),
        (r"\left(", "x", r"\right)"),
        (r"\begin{pmatrix}-", "x", r"&y\\z\end{pmatrix}"),
        (r"\binom{\sum\sum ", "x", "}{2}"),
        (r"(\lim_a \int ", "x", ")"),
        (r"\left(\sum_a^b \neg -", "x", r"\right)"),
    ] {
        let of = |n: usize| starmath(&format!("{}{middle}{}", open.repeat(n), close.repeat(n)));
        let most = (1..).take_while(|n| of(*n).is_ok()).last().expect(open);
        let star = of(most).expect("it translates");
        insert(&mut worker, &doc, &star);
        // An open file is not written over.
        let place = tempfile::tempdir_in(dir.path()).expect("a temp dir");
        for kind in ["docx", "fodt"] {
            let out = saved(&mut worker, &doc, place.path(), kind);
            let again = worker.load(&ely_lok::file_url(&out)).expect("it opens");
            let list = worker.values(&again, review::FORMULAS).expect("a list");
            let list = review::formulas(&list).expect("the list parses");
            assert_eq!(list.len(), 1, "{open} {most} as {kind}");
            // Word's file is read into other words.
            let read = list[0].as_deref().unwrap_or_default();
            assert!(!read.is_empty(), "{open} {most} as {kind}");
            if kind == "fodt" {
                assert_eq!(read, star, "{open} {most}");
            }
        }
    }
}

#[test]
fn the_largest_matrices_go_in_and_open_again() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let Some((mut worker, doc)) = blank(dir.path()) else {
        return;
    };
    for (across, down) in [(32, 32), (256, 4), (4, 256)] {
        let row = vec!["a"; across].join("&");
        let rows = vec![row; down].join("\\\\");
        let latex = format!("\\begin{{pmatrix}}{rows}\\end{{pmatrix}}");
        let star = starmath(&latex).expect("it fits");
        insert(&mut worker, &doc, &star);
        let place = tempfile::tempdir_in(dir.path()).expect("a temp dir");
        for kind in ["docx", "fodt"] {
            let out = saved(&mut worker, &doc, place.path(), kind);
            let again = worker.load(&ely_lok::file_url(&out)).expect("it opens");
            let list = worker.values(&again, review::FORMULAS).expect("a list");
            let list = review::formulas(&list).expect("the list parses");
            let read = list[0].as_deref().unwrap_or_default();
            let cells = read.matches('a').count() - read.matches("matrix").count();
            assert_eq!(cells, across * down, "{across} by {down} as {kind}");
        }
    }
}

/// The kernel spells no word out as a name.
#[test]
fn every_word_of_the_tables_is_the_kernels() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let Some((mut worker, doc)) = blank(dir.path()) else {
        return;
    };
    let mut stars = vec!["a plusminuss b".to_string()];
    stars.extend((samples().iter()).map(|latex| starmath(latex).expect("it translates")));
    for star in &stars {
        // `formula.insert` would replace the last one.
        worker
            .run(&doc, "text.formula", &[star, "", ""])
            .unwrap_or_else(|error| panic!("{star}: {error}"));
    }
    let out = saved(&mut worker, &doc, dir.path(), "fodt");
    let xml = std::fs::read_to_string(&out).expect("the save reads");
    let saved: Vec<&str> = xml.split("<draw:object>").skip(1).collect();
    assert_eq!(saved.len(), stars.len(), "each formula is saved");
    // The kernel slants only names longer than one letter so.
    let named = |math: &str| math.contains("<mi mathvariant=\"italic\"");
    assert!(named(saved[0]), "an unknown word is a name: {}", saved[0]);
    let wrong: Vec<&String> = (stars.iter().zip(&saved).skip(1))
        .filter(|(_, math)| named(math))
        .map(|(star, _)| star)
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
