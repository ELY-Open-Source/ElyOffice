//! #211: a long docx lays out every page.

use std::path::{Path, PathBuf};
use std::time::Instant;

use super::*;

/// A docx of so many paragraphs, and its page count.
pub(super) fn long_docx(install: &Path, dir: &Path, paragraphs: usize) -> (PathBuf, usize) {
    let line = "Ely lays out the first pages now, the rest while idle. ".repeat(6);
    let body: String = (0..paragraphs)
        .map(|n| format!("<text:p>{n} {line}</text:p>"))
        .collect();
    let source = dir.join("long.fodt");
    write(&source, &FODT.replace("<text:p>Hello 世界</text:p>", &body));
    let mut worker = Worker::spawn(install, &dir.join("maker")).expect("the maker");
    let doc = worker.load(&crate::file_url(&source)).expect("loads");
    let docx = dir.join("long.docx");
    doc.save_as(&mut worker, &crate::file_url(&docx), "docx")
        .expect("saves");
    let full = doc.pages(&mut worker).expect("pages once saved").len();
    worker.shutdown().expect("the maker stops");
    (docx, full)
}

/// Pages at load, then the count the idle layout reaches.
fn laid(worker: &mut Worker, docx: &Path, full: usize) -> (usize, usize) {
    let doc = worker.load(&crate::file_url(docx)).expect("the docx loads");
    let early = doc.pages(worker).expect("pages at load").len();
    let deadline = Instant::now() + HANG;
    let (mut seen, mut late) = (Events::default(), early);
    while late < full && Instant::now() < deadline {
        let batch = worker.poll_events(&doc, seen.seq, 250).expect("polls");
        if batch.resized != seen.resized {
            late = doc.pages(worker).expect("pages on resize").len();
        }
        seen = batch;
    }
    worker.close_doc(doc).expect("closes");
    (early, late)
}

type Before = fn(&mut Worker, &Path);

fn nothing(_: &mut Worker, _: &Path) {}

fn same_before(worker: &mut Worker, dir: &Path) {
    let doc = worker
        .load(&crate::file_url(&dir.join("long.docx")))
        .expect("loads");
    worker.close_doc(doc).expect("closes");
}

fn other_open(worker: &mut Worker, dir: &Path) {
    let path = dir.join("open.fodt");
    write(&path, FODT);
    // Left open: the worker keeps it.
    worker.load(&crate::file_url(&path)).expect("loads");
}

fn other_closed(worker: &mut Worker, dir: &Path) {
    let path = dir.join("other.fodt");
    write(&path, FODT);
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    worker.close_doc(doc).expect("closes");
}

fn area_shown(worker: &mut Worker, dir: &Path) {
    let path = dir.join("shown.fodt");
    write(&path, FODT);
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    doc.visible_area(worker, (0, 0, 12240, 15840), (256, 3840))
        .expect("the area is told");
    worker.close_doc(doc).expect("closes");
}

fn pdf_exported(worker: &mut Worker, dir: &Path) {
    let path = dir.join("print.fodt");
    write(&path, FODT);
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    let pdf = crate::client::doc::Pdf {
        pages: None,
        comments: false,
        changes: false,
        handouts: 0,
        range: None,
    };
    doc.export_pdf(worker, &crate::file_url(&dir.join("print.pdf")), &pdf)
        .expect("exports");
    worker.close_doc(doc).expect("closes");
}

fn csv_refused(worker: &mut Worker, dir: &Path) {
    let path = dir.join("rows.csv");
    write(&path, "a,b\n1,2\n");
    worker
        .load(&crate::file_url(&path))
        .expect_err("no options");
}

fn dialog_closed(worker: &mut Worker, dir: &Path) {
    let path = dir.join("keys.fodt");
    write(&path, FODT);
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    let base = poll_until(worker, &doc, &Events::default(), HANG, |e| e.seq > 0);
    worker.post_key(&doc, 0, 8971).expect("Ctrl+F12 posts");
    let seen = poll_until(worker, &doc, &base, HANG, |e| e.dismissed > base.dismissed);
    assert!(seen.dismissed > base.dismissed, "the dialog ends");
    worker.close_doc(doc).expect("closes");
}

#[test]
fn a_long_docx_lays_out_every_page_after_any_start() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let (docx, full) = long_docx(&install, dir.path(), 125);
    assert!(full > 2, "the docx spans {full} pages");
    let befores: [(&str, Before); 8] = [
        ("nothing", nothing),
        ("the same docx closed", same_before),
        ("another open", other_open),
        ("another closed", other_closed),
        ("an area shown", area_shown),
        ("a pdf exported", pdf_exported),
        ("a csv refused", csv_refused),
        ("a dialog closed", dialog_closed),
    ];
    let mut seen = Vec::new();
    for (n, (name, before)) in befores.iter().enumerate() {
        let profile = dir.path().join(format!("p{n}"));
        let mut worker = Worker::spawn(&install, &profile).expect("the worker");
        before(&mut worker, dir.path());
        let pages = laid(&mut worker, &docx, full);
        worker.shutdown().expect("stops");
        // R28.66: a short run keeps its worker's last lines.
        let said = if pages.1 == full {
            Vec::new()
        } else {
            Vec::from(worker.stderr.said().lines)
        };
        seen.push((*name, pages, said));
    }
    // The idle layout may finish before the first read.
    assert!(
        seen.iter().all(|run| run.1.1 == full),
        "{full} pages: {seen:?}"
    );
}
