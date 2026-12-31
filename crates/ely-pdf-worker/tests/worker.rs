//! The worker against generated PDFs.

use std::path::Path;

use ely_pdf_engine::{
    Doc, Worker,
    sample::{one_page, pdf},
};

fn worker() -> Worker {
    Worker::spawn_from(Path::new(env!("CARGO_BIN_EXE_ely-pdf-worker"))).expect("the worker")
}

fn opened(dir: &Path, bytes: &[u8]) -> (Worker, Doc) {
    let path = dir.join("doc.pdf");
    std::fs::write(&path, bytes).expect("writes");
    let mut worker = worker();
    let opened = worker.open(&path).expect("opens");
    assert!(!opened.locked);
    (worker, opened.doc)
}

#[test]
fn pages_measure_render_and_read_their_text() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let bytes = pdf(
        &[
            (612.0, 792.0, &["Ely Office contract", "Second line"]),
            (842.0, 595.0, &["Wide page"]),
        ],
        &[],
    );
    let (mut worker, doc) = opened(dir.path(), &bytes);
    assert_eq!(worker.pages(doc).expect("counts"), 2);
    assert_eq!(
        worker.bounds(doc, 0, 2).expect("bounds"),
        [[0.0, 0.0, 612.0, 792.0], [0.0, 0.0, 842.0, 595.0]]
    );
    // Page one's top left, twice its size: text is dark.
    let tile = worker
        .render(doc, 0, (2.0, 0), [0, 0, 600, 300])
        .expect("renders")
        .bgra;
    assert_eq!(tile.len(), 600 * 300 * 4);
    let dark = tile
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[0] < 128)
        .count();
    assert!(dark > 100, "text shows: {dark}");
    // A quarter turn makes the page tall side wide.
    assert!(worker.render(doc, 1, (1.0, 90), [0, 0, 595, 842]).is_ok());
    let text: String = worker
        .text(doc, 0)
        .expect("reads")
        .iter()
        .map(|c| c.c)
        .collect();
    assert!(
        text.contains("Ely Office contract") && text.contains("Second line"),
        "{text}"
    );
    let chars = worker.text(doc, 0).expect("reads");
    assert!(
        chars.windows(2).all(|w| w[0].line <= w[1].line),
        "reading order"
    );
    assert!(
        chars[0].rect[1] < chars.last().expect("chars").rect[1],
        "first line above"
    );
}

#[test]
fn search_finds_every_hit_and_bookmarks_nest() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let pages: &[(f32, f32, &[&str])] = &[
        (612.0, 792.0, &["alpha beta alpha"]),
        (612.0, 792.0, &["no match here"]),
        (612.0, 792.0, &["Alpha at last"]),
    ];
    let bytes = pdf(pages, &[("Intro", 0, &[("Detail", 1)]), ("End", 2, &[])]);
    let (mut worker, doc) = opened(dir.path(), &bytes);
    let hits: Vec<usize> = (0..3)
        .map(|page| worker.search(doc, page, "alpha").expect("searches").len())
        .collect();
    assert_eq!(hits, [2, 0, 1], "case is ignored");
    let quad = worker.search(doc, 0, "beta").expect("searches")[0][0];
    assert!(quad[0] > 72.0 && quad[1] > 0.0, "{quad:?}");
    let marks = worker.outline(doc).expect("outline");
    let flat: Vec<(&str, Option<usize>, usize)> = marks
        .iter()
        .map(|m| (m.title.as_str(), m.page, m.down.len()))
        .collect();
    assert_eq!(flat, [("Intro", Some(0), 1), ("End", Some(2), 0)]);
    assert_eq!(
        (marks[0].down[0].title.as_str(), marks[0].down[0].page),
        ("Detail", Some(1))
    );
    worker.close(doc).expect("closes");
    assert!(worker.pages(doc).is_err(), "a closed document is gone");
}

#[test]
fn a_broken_file_is_an_error_and_the_worker_lives_on() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let path = dir.path().join("junk.pdf");
    std::fs::write(&path, b"this is not a pdf at all").expect("writes");
    let mut worker = worker();
    let failed = worker.open(&path).expect_err("not a PDF");
    assert!(!failed.to_string().is_empty());
    assert!(worker.open(&dir.path().join("missing.pdf")).is_err());
    let good = dir.path().join("good.pdf");
    std::fs::write(&good, pdf(&[(612.0, 792.0, &["Still here"])], &[])).expect("writes");
    assert_eq!(
        worker.open(&good).map(|o| o.locked).ok(),
        Some(false),
        "the worker still works"
    );
}

#[test]
fn a_thousand_pages_show_the_first_in_time() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let lines: &[&str] = &["A long report, page after page."];
    let pages: Vec<(f32, f32, &[&str])> = (0..1000).map(|_| (612.0, 792.0, lines)).collect();
    let bytes = pdf(&pages, &[]);
    let started = std::time::Instant::now();
    let (mut worker, doc) = opened(dir.path(), &bytes);
    assert_eq!(worker.pages(doc).expect("counts"), 1000);
    // What the viewer asks before its first frame.
    worker.bounds(doc, 0, 100).expect("the first sizes");
    worker
        .render(doc, 0, (2.0, 0), [0, 0, 512, 512])
        .expect("the first tile");
    let took = started.elapsed();
    assert!(
        took < std::time::Duration::from_secs(3),
        "PERF-05: {took:?}"
    );
}

#[test]
fn every_hit_counts_once_however_many_or_however_split() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let busy = ["alpha "; 12].concat();
    let many: Vec<&str> = (0..50).map(|_| busy.as_str()).collect();
    let pages: &[(f32, f32, &[&str])] =
        &[(1000.0, 1400.0, &many), (612.0, 792.0, &["hello", "world"])];
    let (mut worker, doc) = opened(dir.path(), &pdf(pages, &[]));
    assert_eq!(
        worker.search(doc, 0, "alpha").expect("searches").len(),
        600,
        "no cap on hits"
    );
    let split = worker.search(doc, 1, "hello world").expect("searches");
    assert_eq!(split.len(), 1, "one phrase over two lines");
    assert_eq!(split[0].len(), 2, "with a quad on each line");
}

#[cfg(unix)]
#[test]
fn a_worker_from_other_sources_is_refused() {
    // Answers HELLO with someone else's stamp.
    let stale = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/pdf/stale-worker");
    let refused = Worker::spawn_from(&stale).err().expect("refused");
    assert!(refused.to_string().contains("other sources"), "{refused}");
}

#[cfg(unix)]
#[test]
fn a_reply_to_another_request_is_refused() {
    // Answers HELLO under the next request's id.
    let crossed =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/pdf/crossed-worker");
    let refused = Worker::spawn_from(&crossed).err().expect("refused");
    assert!(refused.to_string().contains("not 1"), "{refused}");
}

/// A noisy RGB PNG, stored uncompressed: large on disk.
#[cfg(unix)]
fn big_png(path: &Path, side: u32) {
    let crc = |bytes: &[u8]| {
        let mut crc = 0xffff_ffffu32;
        for byte in bytes {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    0xedb8_8320 ^ (crc >> 1)
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    };
    let chunk = |kind: &[u8], data: &[u8]| {
        let body = [kind, data].concat();
        [
            &(data.len() as u32).to_be_bytes()[..],
            &body,
            &crc(&body).to_be_bytes(),
        ]
        .concat()
    };
    let mut raw = Vec::new();
    let mut seed = 7u32;
    for _ in 0..side {
        // Each row: filter byte none, then its noise.
        let noise = (0..side * 3).map(|_| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 16) as u8
        });
        raw.extend(std::iter::once(0).chain(noise));
    }
    // zlib with stored blocks; Adler-32 at the end.
    let mut zlib = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65_535).collect();
    for (n, block) in blocks.iter().enumerate() {
        zlib.push(u8::from(n + 1 == blocks.len()));
        let len = block.len() as u16;
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.extend_from_slice(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for byte in &raw {
        a = (a + u32::from(*byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    zlib.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let header = [
        &side.to_be_bytes()[..],
        &side.to_be_bytes(),
        &[8, 2, 0, 0, 0],
    ]
    .concat();
    let png = [
        &b"\x89PNG\r\n\x1a\n"[..],
        &chunk(b"IHDR", &header),
        &chunk(b"IDAT", &zlib),
        &chunk(b"IEND", &[]),
    ]
    .concat();
    std::fs::write(path, png).expect("writes");
}

#[cfg(unix)]
#[test]
fn a_failed_open_keeps_no_memory() {
    // An image MuPDF opens, then refuses to journal.
    let dir = tempfile::tempdir().expect("a temp dir");
    let png = dir.path().join("big.png");
    big_png(&png, 1200);
    let mut worker = Worker::spawn().expect("a worker");
    let rss = |pid: u32| -> u64 {
        let out = std::process::Command::new("ps")
            .args(["-o", "rss=", "-p", &pid.to_string()])
            .output()
            .expect("ps");
        String::from_utf8_lossy(&out.stdout)
            .trim()
            .parse()
            .expect("kilobytes")
    };
    // MuPDF's 256 MB store fills first; then nothing grows.
    for _ in 0..70 {
        let refused = worker.open(&png).expect_err("neither a PDF nor an EPUB");
        assert_eq!(refused.to_string(), "pdf.error.not_pdf");
    }
    let before = rss(worker.pid());
    for _ in 0..50 {
        assert!(worker.open(&png).is_err(), "neither a PDF nor an EPUB");
    }
    let grown = rss(worker.pid()).saturating_sub(before);
    assert!(
        grown < 40_000,
        "50 more failed opens of a 4 MB image kept {grown} KiB"
    );
}

#[test]
fn a_document_belongs_to_its_worker() {
    let first = tempfile::tempdir().expect("a temp dir");
    let (old_worker, old) = opened(first.path(), &pdf(&[(300.0, 500.0, &["A"])], &[]));
    drop(old_worker);
    let second = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = opened(second.path(), &pdf(&[(300.0, 500.0, &["B"])], &[]));
    // An old worker's handle never reaches this one's documents.
    assert!(
        worker.close(old).is_err(),
        "another worker's document closed"
    );
    assert!(
        worker.pages(old).is_err(),
        "another worker's document answered"
    );
    assert_eq!(worker.pages(doc).expect("its own document"), 1);
}

#[test]
fn an_edit_made_for_an_older_state_is_refused() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let pages: &[(f32, f32, &[&str])] = &[
        (300.0, 500.0, &["A"]),
        (300.0, 500.0, &["B"]),
        (300.0, 500.0, &["C"]),
    ];
    let (mut worker, before) = opened(dir.path(), &pdf(pages, &[]));
    let mark = worker.delete_pages(before, &[0]).expect("deletes A");
    let after = before.at(&mark).expect("the new state");
    // Page 1 was B, now C; the old aim fails.
    let stale = worker
        .rotate_pages(before, &[1], 90)
        .expect_err("an older state");
    assert!(ely_pdf_engine::is_stale(&stale), "{stale}");
    assert!(
        worker.bounds(before, 0, 1).is_err(),
        "a read for an older state"
    );
    assert_eq!(
        worker.bounds(after, 1, 1).expect("C")[0],
        [0.0, 0.0, 300.0, 500.0],
        "C stayed upright"
    );
    worker.rotate_pages(after, &[1], 90).expect("rotates C");
    // Whole-document requests take any state.
    assert_eq!(worker.pages(before).expect("pages"), 2);
}

#[test]
fn cached_display_lists_match_whole_page_and_refresh_after_edits() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let pages: &[(f32, f32, &[&str])] = &[(612.0, 792.0, &["Top line of text", "Second line"])];
    let (mut worker, doc) = opened(dir.path(), &pdf(pages, &[]));
    let (scale, w, h) = (2.0f32, 1224i32, 1584i32);
    let whole = worker
        .render(doc, 0, (scale, 0), [0, 0, w, h])
        .expect("whole page")
        .bgra;
    for ty in (0..h).step_by(512) {
        for tx in (0..w).step_by(512) {
            let (tw, th) = (512.min(w - tx), 512.min(h - ty));
            let tile = worker
                .render(doc, 0, (scale, 0), [tx, ty, tw, th])
                .expect("tile")
                .bgra;
            for row in 0..th {
                let a = ((ty + row) as usize * w as usize + tx as usize) * 4;
                let b = row as usize * tw as usize * 4;
                assert_eq!(
                    &tile[b..b + tw as usize * 4],
                    &whole[a..a + tw as usize * 4],
                    "tile ({tx},{ty}) row {row}"
                );
            }
        }
    }
    let mark = worker.rotate_pages(doc, &[0], 90).expect("rotates");
    let turned = doc.at(&mark).expect("turned state");
    let after = worker
        .render(turned, 0, (scale, 0), [0, 0, 512, 512])
        .expect("rotated tile")
        .bgra;
    let first = worker.render(doc, 0, (scale, 0), [0, 0, 512, 512]);
    assert!(first.is_err(), "old state refused");
    let orig_tile: Vec<u8> = (0..512usize)
        .flat_map(|row| &whole[row * w as usize * 4..row * w as usize * 4 + 512 * 4])
        .copied()
        .collect();
    assert_ne!(after, orig_tile, "display list cache cleared on edit");
    let undone_mark = worker.undo(turned, false).expect("undoes");
    let undone = doc.at(&undone_mark).expect("undone state");
    let back = worker
        .render(undone, 0, (scale, 0), [0, 0, 512, 512])
        .expect("undone tile")
        .bgra;
    assert_eq!(back, orig_tile, "display list cache cleared on undo");
}

#[test]
fn a_hairline_stays_dark_when_zoomed_out() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let page = one_page("", "", "0 0 0 RG 0.1 w 10 400 m 600 400 l S", &[]);
    let (mut worker, doc) = opened(dir.path(), &page);
    let (w, h) = (153, 198);
    let tile = worker
        .render(doc, 0, (0.25, 0), [0, 0, w, h])
        .expect("renders")
        .bgra;
    let darkest = tile.chunks(4).map(|px| px[1]).min().expect("pixels");
    assert!(darkest <= 128, "a 0.1 pt line is drawn at {darkest}");
}

#[test]
fn a_widened_hairline_by_a_tile_edge_draws_in_both_tiles() {
    let dir = tempfile::tempdir().expect("a temp dir");
    // At 0.25 it sits at 49.95; widened, it crosses 50.
    let page = one_page("", "", "0 0 0 RG 0.1 w 199.8 0 m 199.8 792 l S", &[]);
    let (mut worker, doc) = opened(dir.path(), &page);
    let (w, h) = (153, 198);
    let whole = worker
        .render(doc, 0, (0.25, 0), [0, 0, w, h])
        .expect("whole page")
        .bgra;
    let right = worker
        .render(doc, 0, (0.25, 0), [50, 0, w - 50, h])
        .expect("right tile")
        .bgra;
    for row in 0..h as usize {
        let a = (row * w as usize + 50) * 4;
        let b = row * (w as usize - 50) * 4;
        assert_eq!(right[b..b + 4], whole[a..a + 4], "row {row} of column 50");
    }
    assert!(
        whole[50 * 4 + 1] < 255,
        "the widened line reaches column 50"
    );
}

/// Builds a two-page PDF with a full-page Flate RGB image.
fn image_pdf(w: usize, h: usize) -> Vec<u8> {
    let mut raw = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        for x in 0..w {
            raw.push(((x + y) & 0xff) as u8);
            raw.push(((x * 3 + y) & 0xff) as u8);
            raw.push(((y * 5) & 0xff) as u8);
        }
    }
    let comp = ely_pdf_engine::sample::zlib(&raw);
    let mut objs: Vec<Vec<u8>> = vec![Vec::new(), Vec::new()];
    let mut page_ids = Vec::new();
    for _ in 0..2 {
        let img_id = objs.len() + 1;
        let mut img = format!(
            "<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
            comp.len()
        )
        .into_bytes();
        img.extend_from_slice(&comp);
        img.extend_from_slice(b"\nendstream");
        objs.push(img);
        let cont = b"q 612 0 0 792 0 0 cm /Im0 Do Q\n";
        let cont_id = objs.len() + 1;
        let mut cobj = format!("<< /Length {} >>\nstream\n", cont.len()).into_bytes();
        cobj.extend_from_slice(cont);
        cobj.extend_from_slice(b"\nendstream");
        objs.push(cobj);
        let page_id = objs.len() + 1;
        objs.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /XObject << /Im0 {img_id} 0 R >> >> /Contents {cont_id} 0 R >>"
            )
            .into_bytes(),
        );
        page_ids.push(page_id);
    }
    objs[0] = b"<< /Type /Catalog /Pages 2 0 R >>".to_vec();
    let kids: Vec<String> = page_ids.iter().map(|id| format!("{id} 0 R")).collect();
    objs[1] = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        kids.join(" "),
        page_ids.len()
    )
    .into_bytes();
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = vec![0usize];
    for (i, body) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for off in &offsets[1..] {
        out.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objs.len() + 1
        )
        .as_bytes(),
    );
    out
}

#[test]
fn tiled_image_page_matches_whole_render_and_reuses_decoded_image() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let pdf = image_pdf(4000, 5000);
    let (scale, w, h) = (2.0f32, 1224i32, 1584i32);
    let (mut worker, doc) = opened(dir.path(), &pdf);
    let whole = worker
        .render(doc, 1, (scale, 0), [0, 0, w, h])
        .expect("whole image page")
        .bgra;
    let (mut cold, mut warm) = (std::time::Duration::MAX, std::time::Duration::MAX);
    // Load slows some rounds; decoding for each tile slows all.
    for _ in 0..5 {
        // A new worker has decoded nothing.
        let dir = tempfile::tempdir().expect("a temp dir");
        let (mut worker, doc) = opened(dir.path(), &pdf);
        let mut slowest = std::time::Duration::ZERO;
        for ty in (0..h).step_by(512) {
            for tx in (0..w).step_by(512) {
                let (tw, th) = (512.min(w - tx), 512.min(h - ty));
                let started = std::time::Instant::now();
                let tile = worker
                    .render(doc, 0, (scale, 0), [tx, ty, tw, th])
                    .expect("image tile")
                    .bgra;
                let took = started.elapsed();
                if tx == 0 && ty == 0 {
                    cold = cold.min(took);
                } else if ty >= 1024 {
                    slowest = slowest.max(took);
                }
                for row in 0..th {
                    let a = ((ty + row) as usize * w as usize + tx as usize) * 4;
                    let b = row as usize * tw as usize * 4;
                    assert_eq!(
                        &tile[b..b + tw as usize * 4],
                        &whole[a..a + tw as usize * 4],
                        "image tile ({tx},{ty}) row {row}"
                    );
                }
            }
        }
        warm = warm.min(slowest);
    }
    assert!(
        warm * 3 < cold,
        "bottom tiles should reuse the decode (first={cold:?}, tail={warm:?})"
    );
}

/// Builds a PDF with an indexed-color image above 32 MP.
fn indexed_image_pdf(w: usize, h: usize) -> Vec<u8> {
    let row_bytes = w.div_ceil(8);
    let mut comp = Vec::new();
    for y in 0..h {
        let fill = if (y / 64) % 2 == 0 { 0x00u8 } else { 0xffu8 };
        let mut left = row_bytes;
        while left > 0 {
            let run = left.min(128);
            comp.push((257 - run) as u8);
            comp.push(fill);
            left -= run;
        }
    }
    comp.push(128);
    let mut img = format!(
        "<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace [/Indexed /DeviceRGB 1 <102030e0d0c0>] /BitsPerComponent 1 /Filter /RunLengthDecode /Length {} >>\nstream\n",
        comp.len()
    )
    .into_bytes();
    img.extend_from_slice(&comp);
    img.extend_from_slice(b"\nendstream");
    let cont = b"q 612 0 0 792 0 0 cm /Im0 Do Q\n";
    let mut cobj = format!("<< /Length {} >>\nstream\n", cont.len()).into_bytes();
    cobj.extend_from_slice(cont);
    cobj.extend_from_slice(b"\nendstream");
    let objs: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [5 0 R] /Count 1 >>".to_vec(),
        img,
        cobj,
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /XObject << /Im0 3 0 R >> >> /Contents 4 0 R >>".to_vec(),
    ];
    let mut pdf = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in objs.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for off in offsets {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objs.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

#[test]
fn indexed_image_above_decode_cap_renders_tiles_accurately() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = opened(dir.path(), &indexed_image_pdf(6000, 6000));
    let (scale, w, h) = (0.5f32, 306i32, 396i32);
    let whole = worker
        .render(doc, 0, (scale, 0), [0, 0, w, h])
        .expect("whole indexed page")
        .bgra;
    for (tx, ty, tw, th) in [(0, 0, 153, 198), (153, 198, 153, 198)] {
        let tile = worker
            .render(doc, 0, (scale, 0), [tx, ty, tw, th])
            .expect("indexed tile")
            .bgra;
        for row in 0..th {
            let a = ((ty + row) as usize * w as usize + tx as usize) * 4;
            let b = row as usize * tw as usize * 4;
            assert_eq!(
                &tile[b..b + tw as usize * 4],
                &whole[a..a + tw as usize * 4],
                "indexed tile ({tx},{ty}) row {row}"
            );
        }
    }
}
