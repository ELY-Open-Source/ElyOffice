//! Files written to disk: pages, PDFs and their scratch.

use std::path::Path;

use super::super::{Format, Target, write};
use super::DOT;

fn target<'a>(path: &'a Path, work: &'a Path) -> Target<'a> {
    Target {
        path,
        session: None,
        revision: 1,
        work,
    }
}

#[test]
fn a_page_carries_its_pictures_inside() {
    let dir = tempfile::tempdir().expect("a dir");
    std::fs::write(dir.path().join("dot.png"), b"png").expect("writes");
    let out = dir.path().join("out.html");
    write(
        Format::Page,
        "# Hi\n\n![d](dot.png)\n",
        Some(dir.path()),
        &target(&out, dir.path()),
    )
    .expect("writes");
    let html = std::fs::read_to_string(&out).expect("reads");
    assert!(html.starts_with("<!doctype html>") && html.contains("<title>out</title>"));
    assert!(html.contains("data:image/png;base64,"), "{html}");
}

#[test]
fn a_linked_page_copies_into_a_new_folder_only() {
    let dir = tempfile::tempdir().expect("a dir");
    std::fs::write(dir.path().join("dot.png"), b"png").expect("writes");
    let out = dir.path().join("out.html");
    write(
        Format::Linked,
        "![d](dot.png)\n",
        Some(dir.path()),
        &target(&out, dir.path()),
    )
    .expect("writes");
    assert_eq!(
        std::fs::read(dir.path().join("out_files/dot.png")).expect("copied"),
        b"png"
    );
    assert!(
        std::fs::read_to_string(&out)
            .expect("reads")
            .contains("src=\"out_files/dot.png\"")
    );
    std::fs::remove_file(&out).expect("removes");
    let error = write(
        Format::Linked,
        "![d](dot.png)\n",
        Some(dir.path()),
        &target(&out, dir.path()),
    )
    .expect_err("the folder is there");
    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
    assert!(error.to_string().contains("out_files"), "{error}");
    assert!(!out.exists(), "nothing written");
    assert!(
        dir.path().join("out_files/dot.png").exists(),
        "the folder found stays"
    );
}

#[test]
fn a_linked_page_without_pictures_makes_no_folder() {
    let dir = tempfile::tempdir().expect("a dir");
    let out = dir.path().join("out.html");
    write(
        Format::Linked,
        "Text.\n",
        Some(dir.path()),
        &target(&out, dir.path()),
    )
    .expect("writes");
    assert!(!dir.path().join("out_files").exists());
}

#[test]
fn text_is_plain_and_the_open_file_is_never_written() {
    let dir = tempfile::tempdir().expect("a dir");
    let out = dir.path().join("doc.md");
    std::fs::write(&out, "# Kept\n").expect("writes");
    let mut aimed = target(&out, dir.path());
    aimed.session = Some(&out);
    write(Format::Text, "# Other\n", None, &aimed).expect_err("refused");
    assert_eq!(std::fs::read_to_string(&out).expect("reads"), "# Kept\n");
    let txt = dir.path().join("doc.txt");
    write(
        Format::Text,
        "# Title *here*\n",
        None,
        &target(&txt, dir.path()),
    )
    .expect("writes");
    assert_eq!(
        std::fs::read_to_string(&txt).expect("reads"),
        "Title here\n"
    );
}

/// The text of a PDF's first page.
fn words(pdf: &Path) -> String {
    let mut worker = ely_pdf_engine::Worker::spawn().expect("the worker");
    let doc = worker.open(pdf).expect("opens").doc;
    worker
        .text(doc, 0)
        .expect("text")
        .iter()
        .map(|ch| ch.c)
        .collect()
}

#[test]
fn a_pdf_sets_the_page_and_leaves_no_scratch() {
    let dir = tempfile::tempdir().expect("a dir");
    let work = tempfile::tempdir().expect("work");
    let out = dir.path().join("out.pdf");
    let text = format!(
        "# Heading 标题\n\nInline $x^2$.\n\n![dot](data:image/png;base64,{DOT}) ![lost](gone.png)\n\n```mermaid\nflowchart LR\n  A --> B\n```\n"
    );
    let page = write(
        Format::Pdf,
        &text,
        Some(dir.path()),
        &target(&out, work.path()),
    )
    .expect("writes");
    assert_eq!(page.missing, ["gone.png"]);
    assert!(page.formulas.is_empty() && page.diagrams.is_empty());
    assert_eq!(
        std::fs::read_dir(work.path()).expect("work").count(),
        0,
        "the scratch is gone"
    );
    let words = words(&out);
    assert!(
        words.contains("Heading") && words.contains("标题") && words.contains("[lost]"),
        "{words:?}"
    );
}

/// `middle` printed between paragraphs: its text, ink between.
fn printed_between(middle: &str) -> (String, usize) {
    let (dir, work) = (
        tempfile::tempdir().expect("a dir"),
        tempfile::tempdir().expect("work"),
    );
    let out = dir.path().join("between.pdf");
    let text = format!("Before\n\n{middle}After\n");
    let page = write(Format::Pdf, &text, None, &target(&out, work.path())).expect("writes");
    assert!(page.formulas.is_empty(), "it drew");
    let mut worker = ely_pdf_engine::Worker::spawn().expect("the worker");
    let doc = worker.open(&out).expect("opens").doc;
    let mut edge = |needle: &str, pick: fn(&[f32; 8]) -> f32| {
        let hits = worker.search(doc, 0, needle).expect("searches");
        pick(
            &hits
                .first()
                .and_then(|quads| quads.first())
                .copied()
                .unwrap_or_else(|| panic!("no {needle}")),
        )
    };
    // Quads run top left, top right, bottom left, bottom right.
    let (top, bottom) = (
        edge("Before", |quad| quad[5].max(quad[7])),
        edge("After", |quad| quad[1].min(quad[3])),
    );
    let width = worker.bounds(doc, 0, 1).expect("the page")[0][2];
    let band = [
        0,
        top.ceil() as i32 + 1,
        width as i32,
        (bottom - top).floor() as i32 - 2,
    ];
    let tile = worker.render(doc, 0, (1.0, 0), band).expect("renders");
    let ink = tile
        .bgra
        .chunks(4)
        .filter(|pixel| pixel[..3].iter().any(|value| *value < 160))
        .count();
    (words(&out), ink)
}

#[test]
fn a_math_fence_prints_as_a_formula() {
    let (words, ink) = printed_between(concat!("```math", "\n", r"\sqrt{y}", "\n", "```", "\n\n"));
    assert!(!words.contains("sqrt"), "no code block: {words:?}");
    assert!(ink > 0, "the formula is on the page");
    let (_, display) = printed_between(concat!("$$", "\n", r"\sqrt{y}", "\n", "$$", "\n\n"));
    assert!(display > 0, "display math is on the page too");
    let (_, none) = printed_between("");
    assert_eq!(none, 0, "nothing between the paragraphs is blank");
}

#[test]
fn pdfs_at_once_keep_to_their_own_pages() {
    let (dir, work) = (
        tempfile::tempdir().expect("a dir"),
        tempfile::tempdir().expect("work"),
    );
    let jobs: Vec<_> = (0..4)
        .map(|n| {
            let (out, work) = (
                dir.path().join(format!("{n}.pdf")),
                work.path().to_path_buf(),
            );
            std::thread::spawn(move || {
                write(
                    Format::Pdf,
                    &format!("# Page{n}\n"),
                    None,
                    &target(&out, &work),
                )
                .expect("writes");
                out
            })
        })
        .collect();
    for (n, job) in jobs.into_iter().enumerate() {
        let out = job.join().expect("the job");
        assert!(words(&out).contains(&format!("Page{n}")), "job {n}");
    }
}
