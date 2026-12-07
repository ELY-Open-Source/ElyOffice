use super::input::{open, paragraphs, saved};
use super::*;

/// vcl key codes and the shift bit.
const HOME: i32 = 1028;
const END: i32 = 1029;
const RIGHT: i32 = 1027;
const SHIFT: i32 = 0x1000;
const MOD1: i32 = 0x2000;

const SOURCE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:body><office:text><text:p>Alpha one</text:p><text:p>Beta two</text:p></office:text></office:body>
</office:document>"#;

const TARGET: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:body><office:text><text:p>Gamma</text:p></office:text></office:body>
</office:document>"#;

fn keys(worker: &mut Worker, doc: &Doc, keys: &[i32]) {
    for key in keys {
        worker.post_key(doc, 0, *key).expect("the key posts");
    }
}

/// `html` pasted between "Ga" and "mma" of another document.
fn pasted_into_gamma(worker: &mut Worker, dir: &tempfile::TempDir, html: &[u8]) -> Vec<String> {
    let path = dir.path().join("gamma.fodt");
    std::fs::write(&path, TARGET).expect("the target writes");
    let gamma = worker
        .load(&crate::file_url(&path))
        .expect("the target loads");
    click(worker, &gamma, 150, 150);
    keys(worker, &gamma, &[MOD1 | HOME, RIGHT, RIGHT]);
    worker
        .paste(&gamma, "text/html", html)
        .expect("the html pastes");
    paragraphs(&saved(dir, worker, &gamma, "gamma-out.fodt"))
}

#[test]
fn an_html_paste_adds_only_the_breaks_it_copied() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let shift = |count: usize| vec![SHIFT | RIGHT; count];
    let cases: [(&str, Vec<i32>, &[&str]); 4] = [
        (
            "inside",
            [vec![RIGHT, RIGHT], shift(3)].concat(),
            &["Gaphamma"],
        ),
        ("whole", vec![SHIFT | END], &["GaAlpha onemma"]),
        (
            "whole with its mark",
            vec![SHIFT | END, SHIFT | RIGHT],
            &["GaAlpha one", "mma"],
        ),
        (
            "across",
            [vec![RIGHT, RIGHT], shift(10)].concat(),
            &["Gapha one", "Bemma"],
        ),
    ];
    for (name, selection, expected) in cases {
        let (dir, mut worker, doc) = open(SOURCE);
        click(&mut worker, &doc, 150, 150);
        keys(&mut worker, &doc, &[MOD1 | HOME]);
        keys(&mut worker, &doc, &selection);
        let flavors = worker.copy(&doc).expect("the copy runs");
        let html = flavors
            .iter()
            .find(|(mime, _)| mime == "text/html")
            .map(|(_, html)| html.clone());
        let html = html.unwrap_or_else(|| panic!("{name}: an html flavor"));
        assert_eq!(
            pasted_into_gamma(&mut worker, &dir, &html),
            expected,
            "{name}"
        );
    }
    // HTML that Writer did not write keeps its last break.
    let word = b"<html><head><meta name=\"generator\" content=\"Microsoft Word 15\"></head><body><p>a</p><p>b</p></body></html>";
    for html in [&b"<p>a</p><p>b</p>"[..], word] {
        let (dir, mut worker, _) = open(SOURCE);
        assert_eq!(
            pasted_into_gamma(&mut worker, &dir, html),
            ["Gaa", "b", "mma"]
        );
    }
}
