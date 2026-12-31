//! Recovery snapshots give way to waiting input (R15.56).

use std::{
    io::ErrorKind,
    path::Path,
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

use super::docx::modified;
use super::roundtrip::type_in;
use super::*;

/// A loopback port; word comes once a held check calls.
pub(crate) struct HeldCheck {
    pub(crate) port: u16,
    pub(crate) reached: mpsc::Receiver<std::io::Result<()>>,
    stop: Option<mpsc::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Drop for HeldCheck {
    /// Stops the listener's wait, then joins its thread.
    fn drop(&mut self) {
        self.stop.take();
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            eprintln!("the held check's thread panicked");
        }
    }
}

/// Listens on a loopback port for one held check.
pub(crate) fn held_check() -> HeldCheck {
    let listener =
        std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).expect("a loopback port");
    listener
        .set_nonblocking(true)
        .expect("a listener that never blocks");
    let port = listener.local_addr().expect("the port").port();
    let (told, reached) = mpsc::channel();
    let (stop, stopped) = mpsc::channel();
    let thread = std::thread::spawn(move || {
        if told.send(heard(&listener, &stopped)).is_err() {
            eprintln!("a held check spoke after its test ended");
        }
    });
    HeldCheck {
        port,
        reached,
        stop: Some(stop),
        thread: Some(thread),
    }
}

/// The held check's byte; a stop or HANG ends it.
fn heard(listener: &std::net::TcpListener, stopped: &mpsc::Receiver<()>) -> std::io::Result<()> {
    use std::io::Read as _;
    let deadline = std::time::Instant::now() + HANG;
    let mut from: Option<std::net::TcpStream> = None;
    loop {
        let error = match from.as_mut() {
            Some(stream) => match stream.read(&mut [0u8; 1]) {
                Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
                Ok(_) => return Ok(()),
                Err(error) => error,
            },
            None => match listener.accept() {
                Ok((stream, _)) => {
                    stream.set_nonblocking(true)?;
                    from = Some(stream);
                    continue;
                }
                Err(error) => error,
            },
        };
        if !matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) {
            return Err(error);
        }
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return Err(ErrorKind::TimedOut.into());
        }
        // The stop wakes it at once; else it looks again.
        match stopped.recv_timeout(left.min(Duration::from_millis(10))) {
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            _ => return Err(std::io::Error::other("the test ended first")),
        }
    }
}

/// A deck of `slides` slides, five text boxes each.
fn big_deck(slides: usize) -> String {
    let frame = |n: usize, y: usize| {
        format!(
            r#"<draw:frame svg:x="2cm" svg:y="{y}cm" svg:width="20cm" svg:height="2cm"><draw:text-box><text:p>Slide {n} line {y} makes the deck big.</text:p></draw:text-box></draw:frame>"#
        )
    };
    let page = |n| {
        format!(
            r#"<draw:page draw:name="S{n}">{}</draw:page>"#,
            (1..6).map(|y| frame(n, y * 3)).collect::<String>()
        )
    };
    let (head, rest) = super::show::DECK
        .split_once("<office:presentation>")
        .expect("the deck's body");
    let (_, tail) = rest
        .split_once("</office:presentation>")
        .expect("the body's end");
    format!(
        "{head}<office:presentation>{}</office:presentation>{tail}",
        (0..slides).map(page).collect::<String>()
    )
}

#[test]
fn a_noted_wait_stops_a_snapshot_before_it_starts() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let deck = dir.path().join("deck.fodp");
    write(&deck, &big_deck(2));
    let doc = worker
        .load(&crate::file_url(&deck))
        .expect("the deck loads");
    let point = |name: &str| dir.path().join(format!("{name}.pptx"));
    let waiter = worker.waiter();
    // The pipe keeps order: the note lands first.
    waiter.note(true);
    let stopped = doc.snapshot(&mut worker, &crate::file_url(&point("stopped")), "pptx");
    waiter.note(false);
    let error = stopped.expect_err("a noted wait stops the snapshot");
    assert_eq!(error.kind(), ErrorKind::Interrupted, "{error}");
    assert!(
        !point("stopped").exists(),
        "a stopped snapshot leaves no file"
    );
    doc.snapshot(&mut worker, &crate::file_url(&point("whole")), "pptx")
        .expect("the wait ended: a whole one");
    waiter.note(true);
    let saved = doc.save_as(&mut worker, &crate::file_url(&point("saved")), "pptx");
    waiter.note(false);
    saved.expect("a save never gives way");
}

/// The kernel holds inside the export until the key's note.
#[test]
fn a_waiting_key_stops_a_snapshot() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn_dev(&install, &dir.path().join("profile")).expect("the worker");
    let deck = dir.path().join("deck.fodp");
    write(&deck, super::show::DECK);
    let doc = worker
        .load(&crate::file_url(&deck))
        .expect("the deck loads");
    let point = dir.path().join("point.pptx");
    let check = held_check();
    let port = check.port;
    let waiter = worker.waiter();
    let shared = Arc::new(Mutex::new(worker));
    let (taken, held) = mpsc::channel();
    let snapshot = {
        let (shared, doc) = (Arc::clone(&shared), doc.clone());
        let url = crate::file_url(&point);
        std::thread::spawn(move || {
            let mut worker = shared.lock().expect("the worker lock");
            taken.send(()).expect("the test waits");
            // Check 1 precedes the export; check 2 is inside it.
            doc.snapshot_held(&mut worker, &url, "pptx", 2, port)
        })
    };
    held.recv().expect("the snapshot holds the worker");
    check
        .reached
        .recv_timeout(HANG)
        .expect("the export never reached its held check")
        .expect("the held check told its port");
    // Only a wait noted now stops it; else it finishes.
    waiter
        .hold(&shared)
        .post_key(&doc, 'x' as u32, 0)
        .expect("the key");
    let stopped = snapshot.join().expect("the snapshot thread");
    let error = stopped.expect_err("the key stopped the snapshot");
    assert_eq!(error.kind(), ErrorKind::Interrupted, "{error}");
    assert!(!point.exists(), "a stopped snapshot leaves no file");
}

/// The open document as flat XML, less its metadata.
fn flat(worker: &mut Worker, doc: &Doc, path: &Path) -> String {
    doc.save_as(
        worker,
        &crate::file_url(path),
        path.extension()
            .and_then(|ext| ext.to_str())
            .expect("a format"),
    )
    .expect("the flat copy saves");
    let text = std::fs::read_to_string(path).expect("the flat copy reads");
    // Each copy of an edited document dates itself anew.
    let (head, rest) = text.split_once("<office:meta>").expect("metadata");
    let (_, tail) = rest
        .split_once("</office:meta>")
        .expect("the metadata's end");
    unviewed(&format!("{head}{tail}"))
}

/// `text` less the view's geometry, which macOS exports move.
fn unviewed(text: &str) -> String {
    const VIEW: [&str; 12] = [
        "ViewAreaTop",
        "ViewAreaLeft",
        "ViewAreaWidth",
        "ViewAreaHeight",
        "VisibleTop",
        "VisibleLeft",
        "VisibleRight",
        "VisibleBottom",
        "VisibleAreaTop",
        "VisibleAreaLeft",
        "VisibleAreaWidth",
        "VisibleAreaHeight",
    ];
    let names = VIEW.map(|name| format!(r#"config:name="{name}""#));
    text.lines()
        .filter(|line| !names.iter().any(|name| line.contains(name.as_str())))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A point as flat XML, less what loads differ in.
fn reread(worker: &mut Worker, point: &Path, path: &Path) -> String {
    let back = worker
        .load(&crate::file_url(point))
        .expect("the point opens");
    let text = flat(worker, &back, path);
    worker.close_doc(back).expect("closes");
    comparable(&text)
}

/// `text` less what two loads of one point differ in.
fn comparable(text: &str) -> String {
    // WindowState, rsids, change ids, layout's page breaks, Calc's style order.
    let drawn = ["WindowState", "Rsid", "RsidRoot"].map(|name| format!(r#"config:name="{name}""#));
    let kept = |line: &&str| !drawn.iter().any(|name| line.contains(name.as_str()));
    let unbroken = |line: &str| unnumbered(&line.replace("<text:soft-page-break/>", ""));
    let mut lines: Vec<String> = layouts_named(&unviewed(text))
        .lines()
        .filter(kept)
        .map(unbroken)
        .collect();
    lines.sort_unstable();
    lines.join("\n")
}

/// `text` with each page layout's name its properties.
fn layouts_named(text: &str) -> String {
    const OPEN: &str = r#"<style:page-layout style:name=""#;
    let (mut named, mut rest) = (Vec::new(), text);
    while let Some(at) = rest.find(OPEN) {
        let block = &rest[at..];
        let end = block
            .find("</style:page-layout>")
            .expect("a page layout's end");
        let name =
            &block[OPEN.len()..OPEN.len() + block[OPEN.len()..].find('"').expect("a name's end")];
        let body = block[..end].replacen(&format!(r#"style:name="{name}""#), "", 1);
        named.push((
            format!("\"{name}\""),
            format!(
                "\"{}\"",
                body.split_whitespace().collect::<Vec<_>>().join(" ")
            ),
        ));
        rest = &block[end..];
    }
    named.iter().fold(text.to_string(), |text, (name, body)| {
        text.replace(name, body)
    })
}

/// `line` less Writer's change ids.
fn unnumbered(line: &str) -> String {
    let (mut out, mut rest) = (String::new(), line);
    while let Some(at) = rest.find("\"ct") {
        out.push_str(&rest[..at + 3]);
        rest = rest[at + 3..].trim_start_matches(|c: char| c.is_ascii_digit());
    }
    out + rest
}

/// Two page layouts and two master pages using them.
const LAYOUTS: &str = r#"<style:page-layout style:name="pm1">
<style:page-layout-properties fo:page-width="8.5in" style:first-page-number="continue"/>
</style:page-layout>
<style:page-layout style:name="pm2">
<style:page-layout-properties fo:page-width="8.5in" style:first-page-number="1"/>
</style:page-layout>
<style:master-page style:name="A" style:page-layout-name="pm1"/>
<style:master-page style:name="B" style:page-layout-name="pm2"/>"#;

#[test]
fn layout_page_breaks_are_not_content() {
    let text = "<text:p>Paragraph 47</text:p>
<text:p>Paragraph 48</text:p>";
    let broken = text.replace(
        "<text:p>Paragraph 47",
        "<text:p><text:soft-page-break/>Paragraph 47",
    );
    assert_eq!(comparable(&broken), comparable(text));
    assert_ne!(
        comparable(&text.replace("47", "46")),
        comparable(text),
        "text still counts"
    );
}

#[test]
fn page_layouts_compare_by_what_they_are() {
    let swapped = LAYOUTS
        .replace(r#""pm1""#, r#""x""#)
        .replace(r#""pm2""#, r#""pm1""#)
        .replace(r#""x""#, r#""pm2""#);
    assert_eq!(
        comparable(&swapped),
        comparable(LAYOUTS),
        "renumbered layouts are the same"
    );
    let moved = LAYOUTS.replace(
        r#""B" style:page-layout-name="pm2""#,
        r#""B" style:page-layout-name="pm1""#,
    );
    assert_ne!(
        comparable(&moved),
        comparable(LAYOUTS),
        "a page on another layout differs"
    );
    let changed = LAYOUTS.replace(r#"first-page-number="1""#, r#"first-page-number="2""#);
    assert_ne!(
        comparable(&changed),
        comparable(LAYOUTS),
        "a changed layout differs"
    );
}

/// Equal texts, or the first lines that differ.
fn same(left: &str, right: &str, what: &str) {
    let differ = left.lines().zip(right.lines()).position(|(a, b)| a != b);
    let near = |text: &str, at: usize| text.lines().skip(at).take(3).collect::<Vec<_>>().join("\n");
    match differ {
        Some(at) => panic!(
            "{what}: line {at}\n{}\n---\n{}",
            near(left, at),
            near(right, at)
        ),
        None => assert_eq!(
            left.lines().count(),
            right.lines().count(),
            "{what}: lengths"
        ),
    }
}

/// The edited `file`: stopped at input check `from`, then whole.
pub(super) fn stopped_then_whole(
    file: &Path,
    (format, flat_format): (&str, &str),
    from: u64,
    edit: impl FnOnce(&mut Worker, &Doc),
) -> (String, String) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn_dev(&install().expect("LOK"), &dir.path().join("profile"))
        .expect("the worker");
    let doc = worker.load(&crate::file_url(file)).expect("the file loads");
    let at = |name: &str, ext: &str| dir.path().join(format!("{name}.{ext}"));
    edit(&mut worker, &doc);
    let seen = poll_until(&mut worker, &doc, &Events::default(), HANG, modified);
    assert!(modified(&seen), "the edit marks it modified");
    doc.snapshot(&mut worker, &crate::file_url(&at("first", format)), format)
        .expect("a whole snapshot");
    let before = flat(&mut worker, &doc, &at("before", flat_format));
    // Check 1 precedes the export; `from` is inside it.
    let stopped = doc.snapshot_probed(
        &mut worker,
        &crate::file_url(&at("stopped", format)),
        format,
        from,
    );
    let error = stopped.expect_err("the export reached the probed check");
    assert_eq!(error.kind(), ErrorKind::Interrupted, "{error}");
    assert!(
        !at("stopped", format).exists(),
        "a stopped snapshot leaves no file"
    );
    same(
        &flat(&mut worker, &doc, &at("after", flat_format)),
        &before,
        "the stopped snapshot changed the document",
    );
    let later = poll_until(&mut worker, &doc, &seen, Duration::from_secs(1), |_| false);
    let unmarked = later
        .states
        .iter()
        .any(|(name, state)| name == ".uno:ModifiedStatus" && state == "false");
    assert!(!unmarked, "the stopped snapshot marked it saved");
    doc.snapshot(&mut worker, &crate::file_url(&at("again", format)), format)
        .expect("the next snapshot");
    let first = reread(
        &mut worker,
        &at("first", format),
        &at("first-read", flat_format),
    );
    let again = reread(
        &mut worker,
        &at("again", format),
        &at("again-read", flat_format),
    );
    same(&again, &first, "the next snapshot is whole");
    (before, again)
}

/// Sections with their own header parts; two tracked changes.
fn big_text(sections: usize) -> String {
    let info = "<office:change-info><dc:creator>A</dc:creator><dc:date>2026-01-01T00:00:00</dc:date></office:change-info>";
    let masters: String = (0..sections)
        .map(|n| format!(r#"<style:master-page style:name="M{n}" style:page-layout-name="L"><style:header><text:p>Header {n}</text:p></style:header></style:master-page>"#))
        .collect();
    let styles: String = (0..sections).map(|n| format!(r#"<style:style style:name="P{n}" style:family="paragraph" style:master-page-name="M{n}"/>"#)).collect();
    let section = |n: usize| {
        let body: String = (0..300)
            .map(|p| format!("<text:p>Paragraph {p} of section {n} keeps it long.</text:p>"))
            .collect();
        format!(r#"<text:p text:style-name="P{n}">Section {n}</text:p>{body}"#)
    };
    let body: String = (0..sections).map(section).collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:page-layout style:name="L"/>{styles}</office:automatic-styles>
 <office:master-styles>{masters}</office:master-styles>
 <office:body><office:text><text:tracked-changes text:track-changes="false">
 <text:changed-region text:id="ct1"><text:insertion>{info}</text:insertion></text:changed-region>
 <text:changed-region text:id="ct2"><text:deletion>{info}<text:p>gone</text:p></text:deletion></text:changed-region>
 </text:tracked-changes><text:p>Kept <text:change-start text:change-id="ct1"/>new<text:change-end text:change-id="ct1"/> and <text:change text:change-id="ct2"/>cut.</text:p>{body}</office:text></office:body>
</office:document>"#
    )
}

/// `sheets` sheets, one part each; the first is `name`.
fn big_book(name: &str, sheets: usize) -> String {
    let cell =
        |n: usize| format!(r#"<table:table-cell office:value-type="float" office:value="{n}"/>"#);
    let row = |r: usize| {
        format!(
            "<table:table-row>{}</table:table-row>",
            (0..10).map(|c| cell(r * 10 + c)).collect::<String>()
        )
    };
    let rows: String = (0..400).map(row).collect();
    let sheet = |n: usize| {
        let named = if n == 0 {
            name.to_string()
        } else {
            format!("S{n}")
        };
        format!(r#"<table:table table:name="{named}">{rows}</table:table>"#)
    };
    let sheets: String = (0..sheets).map(sheet).collect();
    let (head, rest) = super::input::FODS
        .split_once("<office:spreadsheet>")
        .expect("the book's body");
    let (_, tail) = rest
        .split_once("</office:spreadsheet>")
        .expect("the body's end");
    format!("{head}<office:spreadsheet>{sheets}</office:spreadsheet>{tail}")
}

#[test]
fn a_stopped_writer_snapshot_keeps_the_document_and_its_changes() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let text = dir.path().join("long.fodt");
    write(&text, &big_text(200));
    let (before, again) =
        stopped_then_whole(&text, ("docx", "fodt"), WRITER_CHECK, |worker, doc| {
            type_in(worker, doc, "Typed ")
        });
    let changes = |text: &str| text.matches("<text:changed-region").count();
    assert_eq!(changes(&before), 2, "the insertion and the deletion");
    assert_eq!(
        changes(&again),
        changes(&before),
        "the point keeps every change"
    );
    assert!(again.contains("Typed"), "the point holds the edit");
}

/// A text stopped mid-layout, then edited, saved and read.
fn stopped_mid_layout(format: &str) {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let text = dir.path().join("long.fodt");
    write(&text, &big_text(60));
    let mut worker = Worker::spawn_dev(&install, &dir.path().join("profile")).expect("the worker");
    let doc = worker.load(&crate::file_url(&text)).expect("loads");
    let point = dir.path().join(format!("point.{format}"));
    let url = crate::file_url(&point);
    // Check 1 precedes the export; its layout asks next.
    let error = doc
        .snapshot_probed(&mut worker, &url, format, 2)
        .expect_err("the second check stops it");
    assert_eq!(error.kind(), ErrorKind::Interrupted, "{error}");
    assert!(!point.exists(), "a stopped snapshot leaves no file");
    let partly = doc.pages(&mut worker).expect("the pages").len();
    // A locked view would show no cursor for typing.
    let still = poll_until(
        &mut worker,
        &doc,
        &Events::default(),
        Duration::ZERO,
        |_| true,
    );
    type_in(&mut worker, &doc, "Typed ");
    let seen = poll_until(&mut worker, &doc, &still, HANG, |now| {
        modified(now) && now.cursor.is_some() && now.cursor != still.cursor
    });
    assert!(modified(&seen), "the edit marks it modified");
    assert!(seen.cursor.is_some(), "the cursor shows");
    assert_ne!(seen.cursor, still.cursor, "the cursor follows the text");
    doc.snapshot(&mut worker, &url, format)
        .expect("the next snapshot");
    let whole = doc.pages(&mut worker).expect("the pages").len();
    assert!(whole > 300, "{whole} pages are too few to tell");
    assert!(partly * 2 < whole, "{partly} of {whole} pages came first");
    let read = reread(&mut worker, &point, &dir.path().join("read.fodt"));
    assert!(read.contains("Typed"), "the point holds the edit");
    assert!(
        read.contains("Paragraph 299 of section 59"),
        "the point holds the end"
    );
}

#[test]
fn a_docx_snapshot_gives_way_while_it_lays_the_document_out() {
    stopped_mid_layout("docx");
}

#[test]
fn a_doc_snapshot_gives_way_while_it_lays_the_document_out() {
    stopped_mid_layout("doc");
}

#[test]
fn an_rtf_snapshot_gives_way_while_it_lays_the_document_out() {
    stopped_mid_layout("rtf");
}

/// About half of each export's input checks (1469, 1706, 409).
const WRITER_CHECK: u64 = 700;
const CALC_CHECK: u64 = 850;
const IMPRESS_CHECK: u64 = 200;

/// Over Excel's 31 characters: the export shortens it.
const LONG: &str = "A sheet name of forty characters, really";

#[test]
fn a_stopped_calc_snapshot_keeps_long_sheet_names() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let book = dir.path().join("long.fods");
    write(&book, &big_book(LONG, 100));
    let (before, again) = stopped_then_whole(&book, ("xlsx", "fods"), CALC_CHECK, |worker, doc| {
        type_in(worker, doc, "7\n")
    });
    assert!(
        before.contains(LONG),
        "the name stays whole in the document"
    );
    assert!(again.contains(&LONG[..31]), "the point holds the sheet");
}

#[test]
fn a_stopped_impress_snapshot_keeps_the_deck() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let deck = dir.path().join("deck.fodp");
    write(&deck, &big_deck(400));
    let (before, again) =
        stopped_then_whole(&deck, ("pptx", "fodp"), IMPRESS_CHECK, |worker, doc| {
            worker.run(doc, "slide.hide", &[]).expect("hides a slide");
        });
    assert!(before.contains("Slide 399 line 15"), "the deck is whole");
    assert!(
        again.contains("Slide 399 line 15"),
        "the point holds every slide"
    );
}

#[test]
fn a_worker_without_dev_refuses_the_stop_probe() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let deck = dir.path().join("deck.fodp");
    write(&deck, &big_deck(2));
    let doc = worker
        .load(&crate::file_url(&deck))
        .expect("the deck loads");
    let point = dir.path().join("probed.pptx");
    let refused = doc.snapshot_probed(&mut worker, &crate::file_url(&point), "pptx", 1);
    let error = refused.expect_err("only a dev worker takes the probe");
    assert!(error.to_string().contains("dev-only"), "{error}");
    assert!(!point.exists(), "a refused probe writes nothing");
}

/// Stops `file`'s export at each input check in turn.
fn every_stop_keeps(file: &Path, (format, flat_format): (&str, &str)) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn_dev(&install().expect("LOK"), &dir.path().join("profile"))
        .expect("the worker");
    let doc = worker.load(&crate::file_url(file)).expect("the file loads");
    let at = |name: &str, ext: &str| dir.path().join(format!("{name}.{ext}"));
    // Any export first makes the note styles it names.
    doc.snapshot(&mut worker, &crate::file_url(&at("first", format)), format)
        .expect("a whole snapshot");
    let before = flat(&mut worker, &doc, &at("before", flat_format));
    // Check 1 precedes the export; past the last: whole.
    for from in 2..5000 {
        let stopped = doc.snapshot_probed(
            &mut worker,
            &crate::file_url(&at("stopped", format)),
            format,
            from,
        );
        same(
            &flat(&mut worker, &doc, &at("after", flat_format)),
            &before,
            &format!("a stop at check {from}"),
        );
        match stopped {
            Ok(()) => {
                return eprintln!("{format}: {} checks, each stop kept the document", from - 1);
            }
            Err(error) => assert_eq!(
                error.kind(),
                ErrorKind::Interrupted,
                "check {from}: {error}"
            ),
        }
        assert!(
            !at("stopped", format).exists(),
            "a stop at check {from} left a file"
        );
    }
    panic!("the {format} export never ended its checks");
}

#[test]
fn every_stop_of_a_writer_export_keeps_the_document() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let text = dir.path().join("small.fodt");
    write(&text, &big_text(2));
    every_stop_keeps(&text, ("docx", "fodt"));
}

#[test]
fn every_stop_of_a_calc_export_keeps_the_document() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let book = dir.path().join("small.fods");
    write(&book, &big_book(LONG, 3));
    every_stop_keeps(&book, ("xlsx", "fods"));
}

#[test]
fn every_stop_of_an_impress_export_keeps_the_deck() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let deck = dir.path().join("small.fodp");
    write(&deck, &big_deck(3));
    every_stop_keeps(&deck, ("pptx", "fodp"));
}

/// Tables, footnotes and framed text, `blocks` times over.
fn rich_text(blocks: usize) -> String {
    let cell = |text: &str| format!("<table:table-cell><text:p>{text}</text:p></table:table-cell>");
    let row = |n: usize| {
        format!(
            "<table:table-row>{}{}</table:table-row>",
            cell(&format!("left {n}")),
            cell("right")
        )
    };
    let block = |n: usize| {
        format!(
            r#"<table:table table:name="T{n}"><table:table-column table:number-columns-repeated="2"/>{}{}</table:table>
<text:p>Noted {n}<text:note text:note-class="footnote"><text:note-citation>{n}</text:note-citation><text:note-body><text:p>Aside {n}</text:p></text:note-body></text:note>, page <text:page-number text:select-page="current"/>.</text:p>
<text:p><draw:frame draw:name="F{n}" text:anchor-type="as-char" svg:width="4cm" svg:height="1cm"><draw:text-box><text:p>Framed {n}</text:p></draw:text-box></draw:frame></text:p>"#,
            row(n),
            row(n + 1)
        )
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
 xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:body><office:text>{}</office:text></office:body>
</office:document>"#,
        (0..blocks).map(block).collect::<String>()
    )
}

/// Patch 0106: a stop lands inside a part.
#[test]
fn every_stop_inside_a_rich_writer_part_keeps_the_document() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let text = dir.path().join("rich.fodt");
    write(&text, &rich_text(60));
    every_stop_keeps(&text, ("docx", "fodt"));
}

/// The export's input checks: probes past the last end whole.
fn checks(worker: &mut Worker, doc: &Doc, point: &str, format: &str) -> u64 {
    let (mut stops, mut whole) = (1u64, 1u64 << 20);
    while stops + 1 < whole {
        let from = (stops + whole) / 2;
        match doc.snapshot_probed(worker, point, format, from) {
            Ok(()) => whole = from,
            Err(error) => {
                assert_eq!(
                    error.kind(),
                    ErrorKind::Interrupted,
                    "check {from}: {error}"
                );
                stops = from;
            }
        }
    }
    stops
}

#[test]
fn a_long_part_checks_for_input_inside() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    const PARAGRAPHS: usize = 6000;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn_dev(&install, &dir.path().join("profile")).expect("the worker");
    let text = dir.path().join("long.fodt");
    let body: String = (0..PARAGRAPHS)
        .map(|n| format!("<text:p>Paragraph {n} keeps the one part long.</text:p>"))
        .collect();
    write(&text, &FODT.replace("<text:p>", &format!("{body}<text:p>")));
    let doc = worker
        .load(&crate::file_url(&text))
        .expect("the text loads");
    let seen = checks(
        &mut worker,
        &doc,
        &crate::file_url(&dir.path().join("point.docx")),
        "docx",
    );
    // Three elements a paragraph at least; a check each 512.
    let inside = (PARAGRAPHS * 3 / 512) as u64;
    assert!(
        seen >= inside,
        "{seen} checks: the body alone owes {inside}"
    );
}
