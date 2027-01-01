//! Page lists: aborted recording, charged memory, cold decodes.

use std::{collections::HashMap, path::Path};

use ely_pdf_engine::sample;

use crate::{
    Doc, LIST_BUDGET, MAX_LIST_BYTES, Worker,
    ffi::{Context, Mupdf, PageList},
};

unsafe extern "C" {
    fn ely_heap(out: *mut usize);
    fn ely_recordings() -> usize;
    fn fz_empty_store(ctx: *mut Context);
    fn fz_purge_glyph_cache(ctx: *mut Context);
}

const MIB: usize = 1024 * 1024;

/// The list recording gave, if any.
fn list_of(listed: std::io::Result<Option<PageList>>) -> Option<PageList> {
    listed.expect("records")
}

/// Live heap bytes and the peak since the last call.
fn heap() -> [usize; 2] {
    let mut out = [0; 2];
    unsafe { ely_heap(out.as_mut_ptr()) };
    out
}

/// A worker holding `bytes` as document 1.
fn worker(dir: &Path, bytes: &[u8]) -> Worker {
    let path = dir.join("doc.pdf");
    std::fs::write(&path, bytes).expect("written");
    let mupdf = Mupdf::new().expect("MuPDF");
    let open = mupdf.open(path.to_str().expect("utf-8")).expect("opens");
    let doc = Doc {
        open,
        password: String::new(),
        owner: true,
        pdf: true,
        warnings: String::new(),
        repair: None,
        found: false,
        copy: None,
        steps: Vec::new(),
        at: 0,
        lists: Vec::new(),
        list_bytes: 0,
        direct: Default::default(),
    };
    Worker {
        mupdf,
        docs: HashMap::from([(1, doc)]),
        next: 2,
        edits: 0,
    }
}

/// One page drawing a form of `rects` squares `calls` times.
fn forms(calls: usize, rects: usize) -> Vec<u8> {
    let form: String = (0..rects)
        .map(|n| format!("{} {} 4 4 re f\n", n % 100 * 6, n / 100 * 6))
        .collect();
    sample::one_page(
        "",
        " /Resources << /XObject << /F 5 0 R >> >>",
        &"/F Do\n".repeat(calls),
        &[format!(
            "<< /Type /XObject /Subtype /Form /BBox [0 0 612 792] /Length {} >>\nstream\n{form}\nendstream",
            form.len()
        )],
    )
}

/// One page filled with a 1-bit indexed image, banded.
fn indexed(w: usize, h: usize) -> Vec<u8> {
    let row = w.div_ceil(8);
    let mut data = Vec::new();
    for y in 0..h {
        let fill = if (y / 64) % 2 == 0 { 0x00 } else { 0xff };
        let mut left = row;
        while left > 0 {
            let run = left.min(128);
            data.extend_from_slice(&[(257 - run) as u8, fill]);
            left -= run;
        }
    }
    data.push(128);
    sample::image_page(
        &format!(
            "/Width {w} /Height {h} /ColorSpace [/Indexed /DeviceRGB 1 <102030e0d0c0>] /BitsPerComponent 1 /Filter /RunLengthDecode"
        ),
        &data,
    )
}

/// Draws `tile` of `page` through the worker's path.
fn draw(worker: &mut Worker, page: usize, scale: f32, tile: [i32; 4]) -> std::io::Result<Vec<u8>> {
    let packed = worker.drawn(1, page, (scale, 0), tile)?;
    let len = (tile[2] * tile[3] * 4) as usize;
    Ok(packed[packed.len() - len..].to_vec())
}

/// Closes document 1 and the lists it cached.
fn close(mut worker: Worker) {
    worker.forget(1).expect("closes");
}

fn dark(bgra: &[u8]) -> usize {
    bgra.chunks(4).filter(|p| p[0] < 128).count()
}

#[test]
fn a_page_over_its_budget_aborts_recording_and_draws_directly() {
    let form: String = (0..100)
        .map(|n| format!("{} {} 4 4 re f\n", n % 10 * 6, n / 10 * 6))
        .collect();
    let bytes = sample::pages(
        &[
            (
                " /Resources << /XObject << /F 7 0 R >> >>".to_string(),
                "/F Do\n".repeat(4000),
            ),
            (String::new(), "0 0 300 300 re f".to_string()),
        ],
        &[format!(
            "<< /Type /XObject /Subtype /Form /BBox [0 0 612 792] /Length {} >>\nstream\n{form}\nendstream",
            form.len()
        )],
    );
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = worker(dir.path(), &bytes);
    let tile = [0, 0, 153, 198];
    let (start, recorded) = (heap(), unsafe { ely_recordings() });
    let drawn = draw(&mut worker, 0, 0.25, tile).expect("draws");
    let grew = heap()[1] - start[0];
    assert!(
        grew < MAX_LIST_BYTES + 4 * MIB,
        "recording stops near the cap: {} MiB",
        grew / MIB
    );
    let direct = worker
        .mupdf
        .render(&worker.docs[&1].open, 0, (0.25, 0), tile)
        .expect("draws directly");
    assert!(dark(&drawn) > 100, "squares show");
    assert!(drawn == direct, "the page draws as directly");
    assert!(worker.docs[&1].direct.contains(&0), "the page stays direct");
    draw(&mut worker, 0, 0.25, [0, 198, 153, 198]).expect("draws again");
    assert!(dark(&draw(&mut worker, 1, 0.25, tile).expect("draws")) > 100);
    assert!(
        worker.docs[&1].lists.iter().any(|(page, _)| *page == 1),
        "another page still records"
    );
    assert_eq!(
        unsafe { ely_recordings() } - recorded,
        2,
        "each page records once"
    );
    close(worker);
}

#[test]
fn a_list_is_charged_for_a_decoded_image_it_keeps_alive() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let side: usize = 2048;
    let decoded = side * side * 3;
    // Hex as the last filter: MuPDF keeps the raw pixels.
    let mut data = Vec::new();
    for _ in 0..(decoded * 2).div_ceil(128) {
        data.extend_from_slice(&[129, b'0']);
    }
    data.push(128);
    let bytes = sample::image_page(
        &format!(
            "/Width {side} /Height {side} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter [/RunLengthDecode /ASCIIHexDecode]"
        ),
        &data,
    );
    let worker = worker(dir.path(), &bytes);
    let open = &worker.docs[&1].open;
    // A direct draw leaves the image in MuPDF's store.
    worker
        .mupdf
        .render(open, 0, (0.25, 0), [0, 0, 64, 64])
        .expect("draws");
    let list = list_of(worker.mupdf.page_list(open, 0, (usize::MAX, usize::MAX))).expect("a list");
    let cost = list.cost;
    worker.mupdf.drop_list(list);
    assert!(
        cost >= decoded,
        "charged {cost} for a list keeping {decoded} decoded bytes"
    );
    close(worker);
}

#[test]
fn a_list_is_charged_at_least_what_dropping_it_frees() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let worker = worker(dir.path(), &forms(200, 100));
    let open = &worker.docs[&1].open;
    let list = list_of(worker.mupdf.page_list(open, 0, (usize::MAX, usize::MAX))).expect("a list");
    let (cost, held) = (list.cost, heap()[0]);
    worker.mupdf.drop_list(list);
    let freed = held - heap()[0];
    assert!(freed > MIB, "the list held {freed} bytes");
    assert!(cost >= freed, "charged {cost}, dropping freed {freed}");
    close(worker);
}

#[test]
fn a_cold_tile_of_a_huge_indexed_image_decodes_only_near_its_crop() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let (w, h) = (6000, 6000);
    let mut worker = worker(dir.path(), &indexed(w, h));
    let start = heap();
    let tile = draw(&mut worker, 0, 1.0, [0, 0, 256, 256]).expect("draws");
    let grew = heap()[1] - start[0];
    assert!(dark(&tile) > 100, "the dark band shows");
    assert!(
        grew < w * h,
        "a cold tile grew the heap {} MiB; the whole image is {} MiB",
        grew / MIB,
        w * h / MIB
    );
    close(worker);
}

#[test]
fn a_list_keeping_an_older_icc_profile_is_never_cached() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let icc = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/pdf/srgb.icc"),
    )
    .expect("the sRGB profile");
    let hex: String = icc.iter().map(|b| format!("{b:02x}")).collect();
    let bytes = sample::one_page(
        "",
        " /Resources << /ColorSpace << /C0 [/ICCBased 5 0 R] >> >>",
        "/C0 cs 0.8 0.2 0.1 sc 0 0 612 792 re f",
        &[format!(
            "<< /N 3 /Filter /ASCIIHexDecode /Length {} >>\nstream\n{hex}>\nendstream",
            hex.len() + 1
        )],
    );
    let worker = worker(dir.path(), &bytes);
    let open = &worker.docs[&1].open;
    // A direct draw leaves the profile in MuPDF's store.
    worker
        .mupdf
        .render(open, 0, (0.25, 0), [0, 0, 64, 64])
        .expect("draws");
    let list = list_of(worker.mupdf.page_list(open, 0, (usize::MAX, usize::MAX))).expect("a list");
    let cost = list.cost;
    worker.mupdf.drop_list(list);
    assert_eq!(cost, usize::MAX, "an older profile cannot be measured");
    close(worker);
}

#[test]
fn a_list_keeping_a_soft_mask_transfer_function_is_never_cached() {
    let mask = "0.5 g 0 0 612 792 re f";
    let bytes = sample::one_page(
        "",
        " /Resources << /ExtGState << /G0 5 0 R >> >>",
        "/G0 gs 1 0 0 rg 0 0 612 792 re f",
        &[
            "<< /Type /ExtGState /SMask << /Type /Mask /S /Luminosity /G 6 0 R /TR 7 0 R >> >>"
                .to_string(),
            format!(
                "<< /Type /XObject /Subtype /Form /BBox [0 0 612 792] /Group << /S /Transparency /CS /DeviceGray >> /Length {} >>\nstream\n{mask}\nendstream",
                mask.len()
            ),
            "<< /FunctionType 2 /Domain [0 1] /C0 [0] /C1 [1] /N 1 >>".to_string(),
        ],
    );
    let dir = tempfile::tempdir().expect("a temp dir");
    let worker = worker(dir.path(), &bytes);
    let open = &worker.docs[&1].open;
    // A direct draw leaves the function in MuPDF's store.
    worker
        .mupdf
        .render(open, 0, (0.25, 0), [0, 0, 64, 64])
        .expect("draws");
    let list = list_of(worker.mupdf.page_list(open, 0, (usize::MAX, usize::MAX))).expect("a list");
    let cost = list.cost;
    worker.mupdf.drop_list(list);
    assert_eq!(cost, usize::MAX, "a transfer function cannot be measured");
    close(worker);
}

/// A page drawing a form `calls` times; resources packed.
fn packed(padding: usize, flate: bool, calls: usize) -> Vec<u8> {
    let first = "<< /XObject << /F 5 0 R >> >>";
    packed_with("7 0 R", &"/F Do\n".repeat(calls), first, padding, flate)
}

/// A page of `content`; object 7 is `first`, packed.
fn packed_with(
    resources: &str,
    content: &str,
    first: &str,
    padding: usize,
    flate: bool,
) -> Vec<u8> {
    let square = "0 0 300 300 re f";
    let plain = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources {resources} >>"
        ),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
        format!(
            "<< /Type /XObject /Subtype /Form /BBox [0 0 612 792] /Length {} >>\nstream\n{square}\nendstream",
            square.len()
        ),
    ];
    let packed: Vec<String> = std::iter::once(first.to_string())
        .chain((0..padding).map(|n| format!("<< /K {n} >>")))
        .collect();
    let (mut head, mut body) = (String::new(), String::new());
    for (i, obj) in packed.iter().enumerate() {
        head.push_str(&format!("{} {} ", 7 + i, body.len()));
        body.push_str(obj);
        body.push('\n');
    }
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (n, obj) in plain.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{obj}\nendobj\n", n + 1).as_bytes());
    }
    offsets.push(out.len());
    let raw = format!("{head}\n{body}").into_bytes();
    let (stream, filter) = match flate {
        true => (sample::zlib(&raw), " /Filter /FlateDecode"),
        false => (raw, ""),
    };
    out.extend_from_slice(
        format!(
            "6 0 obj\n<< /Type /ObjStm /N {} /First {}{filter} /Length {} >>\nstream\n",
            packed.len(),
            head.len() + 1,
            stream.len()
        )
        .as_bytes(),
    );
    out.extend_from_slice(&stream);
    out.extend_from_slice(b"\nendstream\nendobj\n");
    let xref_at = out.len();
    let size = 7 + packed.len() + 1;
    let mut rows = vec![0u8, 0, 0, 0, 0, 0xff, 0xff];
    for offset in offsets {
        rows.push(1);
        rows.extend_from_slice(&(offset as u32).to_be_bytes());
        rows.extend_from_slice(&[0, 0]);
    }
    for i in 0..packed.len() {
        rows.push(2);
        rows.extend_from_slice(&6u32.to_be_bytes());
        rows.extend_from_slice(&(i as u16).to_be_bytes());
    }
    rows.push(1);
    rows.extend_from_slice(&(xref_at as u32).to_be_bytes());
    rows.extend_from_slice(&[0, 0]);
    out.extend_from_slice(
        format!(
            "{} 0 obj\n<< /Type /XRef /Size {size} /W [1 4 2] /Root 1 0 R /Length {} >>\nstream\n",
            size - 1,
            rows.len()
        )
        .as_bytes(),
    );
    out.extend_from_slice(&rows);
    out.extend_from_slice(format!("\nendstream\nendobj\nstartxref\n{xref_at}\n%%EOF\n").as_bytes());
    out
}

/// Records page 0 within `budget`; the document still reads.
fn stays_readable(bytes: &[u8], budget: usize) {
    let tile = [0, 0, 153, 198];
    let (one, two) = (
        tempfile::tempdir().expect("a temp dir"),
        tempfile::tempdir().expect("a temp dir"),
    );
    let fresh = worker(one.path(), bytes);
    let expected = fresh
        .mupdf
        .render(&fresh.docs[&1].open, 0, (0.25, 0), tile)
        .expect("draws");
    assert!(dark(&expected) > 100, "the square shows");
    close(fresh);
    let worker = worker(two.path(), bytes);
    let open = &worker.docs[&1].open;
    let listed = list_of(worker.mupdf.page_list(open, 0, (budget, LIST_BUDGET)));
    assert!(listed.is_none(), "the page passes its budget");
    let drawn = worker
        .mupdf
        .render(open, 0, (0.25, 0), tile)
        .expect("draws after recording");
    assert!(drawn == expected, "the document reads as before");
    let list = list_of(
        worker
            .mupdf
            .page_list(open, 0, (MAX_LIST_BYTES, LIST_BUDGET)),
    )
    .expect("a list");
    worker.mupdf.drop_list(list);
    close(worker);
}

#[test]
fn a_huge_object_stream_read_while_recording_stays_readable() {
    stays_readable(&packed(50_000, false, 4000), 256 * 1024);
}

#[test]
fn what_a_page_reads_after_its_last_drawing_counts() {
    // The font is chosen last and draws no letter.
    let bytes = packed_with(
        "<< /XObject << /F 5 0 R >> /Font << /F0 7 0 R >> >>",
        "/F Do\nBT /F0 12 Tf ET",
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
        50_000,
        false,
    );
    stays_readable(&bytes, 256 * 1024);
}

#[test]
fn a_flate_object_stream_read_while_recording_stays_readable() {
    stays_readable(&packed(10, true, 4000), 64 * 1024);
}

#[test]
fn resources_in_a_small_object_stream_still_record() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let worker = worker(dir.path(), &packed(10, false, 1));
    let list = list_of(worker.mupdf.page_list(
        &worker.docs[&1].open,
        0,
        (MAX_LIST_BYTES, LIST_BUDGET),
    ));
    assert!(list.is_some(), "a modern small file still records");
    if let Some(list) = list {
        worker.mupdf.drop_list(list);
    }
    close(worker);
}

#[test]
fn a_pattern_past_the_budget_records_no_further() {
    let squares: String = (0..200_000)
        .map(|n| format!("{} {} 4 4 re f\n", n % 100 * 6, n / 100 % 130 * 6))
        .collect();
    let bytes = sample::one_page(
        "",
        " /Resources << /Pattern << /P0 5 0 R >> >>",
        "/Pattern cs /P0 scn 0 0 612 792 re f",
        &[format!(
            "<< /Type /Pattern /PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 612 792] /XStep 612 /YStep 792 /Length {} >>\nstream\n{squares}\nendstream",
            squares.len()
        )],
    );
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = worker(dir.path(), &bytes);
    let start = heap();
    let listed = list_of(
        worker
            .mupdf
            .page_list(&worker.docs[&1].open, 0, (MIB, LIST_BUDGET)),
    );
    let grew = heap()[1] - start[0];
    assert!(listed.is_none(), "the page passes its budget");
    assert!(
        grew < 4 * MIB,
        "recording stops near the budget: {} MiB",
        grew / MIB
    );
    let tile = [0, 0, 153, 198];
    assert!(dark(&draw(&mut worker, 0, 0.25, tile).expect("draws")) > 100);
    close(worker);
}

#[test]
fn a_new_separation_keeping_an_older_tint_function_is_never_cached() {
    let page = |name: &str| {
        (
            format!(
                " /Resources << /ColorSpace << /S0 [/Separation /{name} /DeviceRGB 7 0 R] >> >>"
            ),
            "/S0 cs 1 sc 0 0 612 792 re f".to_string(),
        )
    };
    let bytes = sample::pages(
        &[page("Spot"), page("Other")],
        &["<< /FunctionType 2 /Domain [0 1] /C0 [1 1 1] /C1 [0 0 1] /N 1 >>".to_string()],
    );
    let dir = tempfile::tempdir().expect("a temp dir");
    let worker = worker(dir.path(), &bytes);
    let open = &worker.docs[&1].open;
    // A direct draw leaves the function in MuPDF's store.
    worker
        .mupdf
        .render(open, 0, (0.25, 0), [0, 0, 64, 64])
        .expect("draws");
    let list = list_of(worker.mupdf.page_list(open, 1, (usize::MAX, usize::MAX))).expect("a list");
    let cost = list.cost;
    worker.mupdf.drop_list(list);
    assert_eq!(cost, usize::MAX, "a tint colorspace cannot be measured");
    close(worker);
}

#[test]
fn a_list_is_charged_for_a_warm_font_s_width_table() {
    let glyphs = 60_000;
    // Not named Identity, so codes map to glyphs directly.
    let cmap = "/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CMapName /Wide-H def /CMapType 1 def 1 begincodespacerange <0000> <FFFF> endcodespacerange 1 begincidrange <0000> <FFFF> 0 endcidrange endcmap CMapName currentdict /CMap defineresource pop end end";
    let bytes = sample::one_page(
        "",
        " /Resources << /Font << /F0 5 0 R >> >>",
        "BT /F0 24 Tf 72 700 Td <00410042> Tj ET",
        &[
            "<< /Type /Font /Subtype /Type0 /BaseFont /Wide /Encoding 8 0 R /DescendantFonts [6 0 R] >>".to_string(),
            format!(
                "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /Wide /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor 7 0 R /W [0 {glyphs} 500] /CIDToGIDMap /Identity >>"
            ),
            "<< /Type /FontDescriptor /FontName /Wide /Flags 32 /FontBBox [0 -200 1000 800] /ItalicAngle 0 /Ascent 800 /Descent -200 /CapHeight 700 /StemV 80 >>".to_string(),
            format!(
                "<< /Type /CMap /CMapName /Wide-H /Length {} >>\nstream\n{cmap}\nendstream",
                cmap.len()
            ),
        ],
    );
    let dir = tempfile::tempdir().expect("a temp dir");
    let worker = worker(dir.path(), &bytes);
    let open = &worker.docs[&1].open;
    // A direct draw leaves the font in MuPDF's store.
    worker
        .mupdf
        .render(open, 0, (0.25, 0), [0, 0, 64, 64])
        .expect("draws");
    let list = list_of(worker.mupdf.page_list(open, 0, (usize::MAX, usize::MAX))).expect("a list");
    let cost = list.cost;
    worker.mupdf.drop_list(list);
    let table = (glyphs + 1) * 2;
    assert!(
        cost >= table,
        "charged {cost} for a {table}-byte width table"
    );
    close(worker);
}

/// A Type 1 font of `subrs` Subrs, `len` bytes each.
fn type1(subrs: usize, len: usize) -> Vec<u8> {
    let mut private = format!(
        "dup /Private 8 dict dup begin\n/RD{{string currentfile exch readstring pop}}executeonly def\n/ND{{noaccess def}}executeonly def\n/NP{{noaccess put}}executeonly def\n/lenIV -1 def\n/Subrs {subrs} array\n"
    )
    .into_bytes();
    for n in 0..subrs {
        private.extend_from_slice(format!("dup {n} {len} RD ").as_bytes());
        private.extend(std::iter::repeat_n(11, len));
        private.extend_from_slice(b" NP\n");
    }
    private.extend_from_slice(b"ND\n2 index /CharStrings 2 dict dup begin\n");
    for name in [".notdef", "A"] {
        // 0 500 hsbw endchar
        private.extend_from_slice(format!("/{name} 5 RD ").as_bytes());
        private.extend_from_slice(&[139, 248, 136, 13, 14]);
        private.extend_from_slice(b" ND\n");
    }
    private.extend_from_slice(b"end\nend\nmark currentfile closefile\n");
    let mut font = b"%!PS-AdobeFont-1.0: Big 001.000\n10 dict begin\n/FontName /Big def\n/FontType 1 def\n/FontMatrix [0.001 0 0 0.001 0 0] readonly def\n/FontBBox {0 0 1000 1000} readonly def\n/PaintType 0 def\n/Encoding StandardEncoding def\ncurrentdict end\ncurrentfile eexec\n".to_vec();
    // eexec encryption after four lead bytes.
    let mut r: u16 = 55665;
    for plain in [0; 4].into_iter().chain(private) {
        let cipher = plain ^ (r >> 8) as u8;
        r = (u16::from(cipher).wrapping_add(r))
            .wrapping_mul(52845)
            .wrapping_add(22719);
        font.push(cipher);
    }
    font
}

/// Pages of `contents`; /F0 is `font`, /X draws squares.
fn lettered(font: &[u8], contents: &[&str]) -> Vec<u8> {
    let squares = "0 0 4 4 re f\n".repeat(100);
    let mut stream = format!("<< /Length {} >>\nstream\n", font.len()).into_bytes();
    stream.extend_from_slice(font);
    stream.extend_from_slice(b"\nendstream");
    let kids: String = (0..contents.len())
        .map(|n| format!("{} 0 R ", 7 + n * 2))
        .collect();
    let mut objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", contents.len()).into_bytes(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Big /FirstChar 65 /LastChar 65 /Widths [500] /FontDescriptor 4 0 R >>".to_vec(),
        b"<< /Type /FontDescriptor /FontName /Big /Flags 32 /FontBBox [0 0 1000 1000] /ItalicAngle 0 /Ascent 800 /Descent -200 /CapHeight 700 /StemV 80 /FontFile 5 0 R >>".to_vec(),
        stream,
        format!(
            "<< /Type /XObject /Subtype /Form /BBox [0 0 612 792] /Length {} >>\nstream\n{squares}\nendstream",
            squares.len()
        )
        .into_bytes(),
    ];
    for (n, content) in contents.iter().enumerate() {
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents {} 0 R /Resources << /Font << /F0 3 0 R >> /XObject << /X 6 0 R >> >> >>",
                8 + n * 2
            )
            .into_bytes(),
        );
        objects.push(
            format!(
                "<< /Length {} >>\nstream\n{content}\nendstream",
                content.len()
            )
            .into_bytes(),
        );
    }
    sample::file(&objects)
}

const LETTER: &str = "BT /F0 24 Tf 72 700 Td (A) Tj ET";

/// Draws each page; those that went without a list.
fn listless(bytes: &[u8], pages: usize) -> Vec<usize> {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = worker(dir.path(), bytes);
    let tile = [0, 0, 153, 198];
    for page in 0..pages {
        draw(&mut worker, page, 0.25, tile).expect("draws");
        let doc = &worker.docs[&1];
        let kept: usize = doc.lists.iter().map(|(_, list)| list.cost).sum();
        assert!(kept <= LIST_BUDGET, "lists keep {} MiB", kept / MIB);
    }
    let direct = &worker.docs[&1].direct;
    let out = (0..pages).filter(|page| direct.contains(page)).collect();
    close(worker);
    out
}

#[test]
fn a_big_font_every_page_shares_leaves_their_lists() {
    // About 20 MiB: the font file, and FreeType's copy.
    let bytes = lettered(&type1(4096, 2305), &[LETTER; 4]);
    assert_eq!(listless(&bytes, 4), [0usize; 0], "text pages draw directly");
}

#[test]
fn a_font_past_the_whole_budget_still_draws_directly() {
    let bytes = lettered(&type1(8192, 2305), &[LETTER; 2]);
    assert_eq!(listless(&bytes, 2), [0, 1]);
}

#[test]
fn a_big_font_hides_no_heavy_page() {
    let heavy = format!("{LETTER}\n{}", "/X Do\n".repeat(4000));
    let bytes = lettered(&type1(512, 2305), &[LETTER, &heavy, LETTER]);
    assert_eq!(listless(&bytes, 3), [1]);
    // One page, both budgets: too big without fonts, or not.
    let drawn = format!("{LETTER}\n{}", "/X Do\n".repeat(2500));
    let dir = tempfile::tempdir().expect("a temp dir");
    let worker = worker(dir.path(), &lettered(&type1(512, 2305), &[LETTER, &drawn]));
    let open = &worker.docs[&1].open;
    worker.mupdf.text(open, 0).expect("warms the font");
    let list = |own| list_of(worker.mupdf.page_list(open, 1, (own, LIST_BUDGET)));
    assert!(list(8 * MIB).is_none(), "the drawing alone is too big");
    let whole = list(LIST_BUDGET).expect("the whole budget holds it");
    worker.mupdf.drop_list(whole);
    close(worker);
}

#[test]
fn a_list_is_charged_for_a_warm_font_s_freetype_face() {
    let font = type1(2048, 2305);
    let bytes = lettered(&font, &[LETTER]);
    let dir = tempfile::tempdir().expect("a temp dir");
    let worker = worker(dir.path(), &bytes);
    let open = &worker.docs[&1].open;
    // Reading the text leaves the font and its face loaded.
    worker.mupdf.text(open, 0).expect("reads");
    let list = list_of(worker.mupdf.page_list(open, 0, (usize::MAX, usize::MAX))).expect("a list");
    unsafe {
        fz_empty_store(worker.mupdf.ctx);
        fz_purge_glyph_cache(worker.mupdf.ctx);
    }
    let (cost, held) = (list.cost, heap()[0]);
    worker.mupdf.drop_list(list);
    let freed = held - heap()[0];
    let subrs = 2048 * 2305;
    assert!(
        freed > font.len() + subrs,
        "dropping the list freed {freed}"
    );
    assert!(cost >= freed, "charged {cost}, dropping freed {freed}");
    close(worker);
}
