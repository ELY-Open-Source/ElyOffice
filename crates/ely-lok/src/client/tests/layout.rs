use super::input::{open, saved};
use super::*;

const SETTLE: std::time::Duration = std::time::Duration::from_secs(10);

/// The latest value of `uno` seen so far.
fn state<'a>(seen: &'a Events, uno: &str) -> Option<&'a str> {
    seen.states
        .iter()
        .rev()
        .find(|(name, _)| name == uno)
        .map(|(_, value)| value.as_str())
}

fn run(worker: &mut Worker, doc: &Doc, id: &str, values: &[&str]) {
    worker
        .run(doc, id, values)
        .unwrap_or_else(|error| panic!("{id}: {error}"));
}

/// Lets the kernel settle a selection, as a person does.
fn pause(worker: &mut Worker, doc: &Doc) {
    poll_until(
        worker,
        doc,
        &Events::default(),
        std::time::Duration::from_millis(500),
        |_| false,
    );
}

/// A solid PNG on disk, as a file URL.
pub(crate) fn png(dir: &std::path::Path, name: &str, rgba: [u8; 4]) -> String {
    let mut bytes = Vec::new();
    image::RgbaImage::from_pixel(300, 200, image::Rgba(rgba))
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .expect("the png encodes");
    let path = dir.join(name);
    std::fs::write(&path, bytes).expect("the png writes");
    crate::file_url(&path)
}

/// R31.83: a save puts the tools' change off.
#[test]
fn escape_from_a_picture_after_a_save_lets_the_next_in() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(crate::client::tests::reading::THREE);
    let picture = png(dir.path(), "blue.png", [0, 0, 255, 255]);
    let saved = crate::file_url(&dir.path().join("saved.fodt"));
    for turn in 0..6 {
        run(&mut worker, &doc, "image.insert", &[&picture]);
        doc.save_as(&mut worker, &saved, "fodt").expect("saves");
        worker.post_key(&doc, 0, 1281).expect("Escape posts");
        let flat = std::fs::read_to_string(dir.path().join("saved.fodt")).expect("reads");
        assert_eq!(flat.matches("<draw:image").count(), turn + 1);
    }
}

#[test]
fn page_setup_lands_and_reports() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    run(&mut worker, &doc, "page.margins_lr", &["1270", "2540"]);
    run(&mut worker, &doc, "page.margins_ul", &["2540", "1270"]);
    run(&mut worker, &doc, "page.columns", &["2"]);
    run(&mut worker, &doc, "page.size", &["21000", "29700"]);
    run(
        &mut worker,
        &doc,
        "page.orientation",
        &["29700", "21000", "true", "0", "4"],
    );
    let want = [
        (".uno:PageLRMargin", "1270,2540"),
        (".uno:PageULMargin", "2540,1270"),
        (".uno:PageColumnType", "2"),
        (".uno:AttributePage", "true,0,4"),
        (".uno:AttributePageSize", "29700 x 21001"),
    ];
    let seen = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        want.iter()
            .all(|(uno, value)| state(seen, uno) == Some(*value))
    });
    for (uno, value) in want {
        assert_eq!(state(&seen, uno), Some(value), "{uno}");
    }
    let text = saved(&dir, &mut worker, &doc, "page.fodt");
    for mark in [
        "fo:page-width=\"11.6929in\" fo:page-height=\"8.2681in\"",
        "style:print-orientation=\"landscape\"",
        "fo:margin-top=\"1in\" fo:margin-bottom=\"0.5in\" fo:margin-left=\"0.5in\" fo:margin-right=\"1in\"",
        "fo:column-count=\"2\"",
    ] {
        assert!(text.contains(mark), "{mark} lands");
    }
}

#[test]
fn headers_footers_and_sections_land() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    run(&mut worker, &doc, "header.on", &["true"]);
    run(&mut worker, &doc, "footer.on", &["true"]);
    run(&mut worker, &doc, "header.layout", &["3"]);
    run(&mut worker, &doc, "field.page", &[]);
    run(&mut worker, &doc, "field.pages", &[]);
    let want = [
        (".uno:SwPageHeaderItem", "true"),
        (".uno:SwPageFooterItem", "true"),
        (".uno:SwPageHeaderLayout", "3"),
    ];
    let seen = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        want.iter()
            .all(|(uno, value)| state(seen, uno) == Some(*value))
    });
    for (uno, value) in want {
        assert_eq!(state(&seen, uno), Some(value), "{uno}");
    }
    run(&mut worker, &doc, "page.section", &["3", "Landscape"]);
    let section = poll_until(&mut worker, &doc, &seen, HANG, |seen| {
        state(seen, ".uno:PageStyleName") == Some("Landscape")
    });
    assert_eq!(state(&section, ".uno:PageStyleName"), Some("Landscape"));
    run(&mut worker, &doc, "header.on", &["false"]);
    let text = saved(&dir, &mut worker, &doc, "header.fodt");
    for mark in [
        "<style:header>",
        "<style:header-left>",
        "<style:header-first>",
        "<style:footer>",
        "style:master-page-name=\"Landscape\"",
        "<text:page-number",
        "<text:page-count",
    ] {
        assert!(text.contains(mark), "{mark} lands");
    }
    let landscape = text
        .split("<style:master-page style:name=\"Landscape\"")
        .nth(1)
        .and_then(|rest| rest.split("</office:master-styles>").next())
        .expect("the section's page style");
    assert!(
        !landscape.contains("<style:header>"),
        "the section's header is off"
    );
}

#[test]
fn tables_edit_and_land() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    worker.post_key(&doc, 0, 1029).expect("end");
    worker.post_key(&doc, 13, 1280).expect("enter");
    run(&mut worker, &doc, "table.insert", &["3", "2"]);
    let inside = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        state(seen, ".uno:DeleteTable") == Some("enabled")
    });
    assert_eq!(
        state(&inside, ".uno:DeleteTable"),
        Some("enabled"),
        "in a table"
    );
    run(&mut worker, &doc, "table.repeat_heading", &[]);
    for (id, values) in [
        ("table.row_below", vec![]),
        ("table.row_above", vec![]),
        ("table.delete_rows", vec![]),
        ("table.column_right", vec![]),
        ("table.column_left", vec![]),
        ("table.delete_columns", vec![]),
        ("table.shading", vec!["16776960"]),
        ("table.row_split", vec!["false"]),
        ("table.split", vec!["2", "false"]),
        ("table.select", vec![]),
        ("table.borders", vec!["0:18:0"; 6]),
        ("table.even_columns", vec![]),
        ("table.optimal_height", vec![]),
        ("table.even_rows", vec![]),
    ] {
        run(&mut worker, &doc, id, &values);
    }
    let repeated = poll_until(&mut worker, &doc, &inside, HANG, |seen| {
        state(seen, ".uno:HeadingRowsRepeat") == Some("true")
    });
    assert_eq!(state(&repeated, ".uno:HeadingRowsRepeat"), Some("true"));
    let text = saved(&dir, &mut worker, &doc, "table.fodt");
    for mark in [
        "<table:table-header-rows>",
        "fo:background-color=\"#ffff00\"",
        "fo:keep-together=\"always\"",
        "fo:border=\"0.5pt solid #000000\"",
        "table:number-columns-spanned=\"2\"",
    ] {
        assert!(text.contains(mark), "{mark} lands");
    }
    run(&mut worker, &doc, "table.borders", &["none"; 6]);
    run(&mut worker, &doc, "table.merge", &[]);
    run(&mut worker, &doc, "table.delete", &[]);
    let text = saved(&dir, &mut worker, &doc, "gone.fodt");
    assert!(!text.contains("<table:table "), "the table is gone");
}

/// GitHub #279: each is one undo step; picking is none.
#[test]
fn table_cells_are_picked_aligned_and_bordered_in_one_step_each() {
    use super::analysis::steps;
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    run(&mut worker, &doc, "table.insert", &["2", "2"]);
    let mut seen = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        state(seen, ".uno:CellVertTop") == Some("true")
    });
    let before = steps(&mut worker, &doc);
    for id in ["table.select_row", "table.select_column", "table.select"] {
        run(&mut worker, &doc, id, &[]);
        assert!(!crate::commands::edits(id), "{id} is no edit");
    }
    assert_eq!(steps(&mut worker, &doc), before, "a selection is no edit");
    for (at, (id, uno, mark)) in [
        ("table.vert_center", ".uno:CellVertCenter", "middle"),
        ("table.vert_bottom", ".uno:CellVertBottom", "bottom"),
    ]
    .into_iter()
    .enumerate()
    {
        run(&mut worker, &doc, id, &[]);
        assert_eq!(steps(&mut worker, &doc), before + at + 1, "{id}");
        seen = poll_until(&mut worker, &doc, &seen, HANG, |seen| {
            state(seen, uno) == Some("true")
        });
        assert_eq!(state(&seen, uno), Some("true"), "{uno} lights up");
        let text = saved(&dir, &mut worker, &doc, &format!("{mark}.fodt"));
        assert!(
            text.contains(&format!("style:vertical-align=\"{mark}\"")),
            "{mark}"
        );
    }
    let dashed = "2:53:16711680";
    run(
        &mut worker,
        &doc,
        "table.borders",
        &["none", "none", dashed, dashed, dashed, "none"],
    );
    assert_eq!(steps(&mut worker, &doc), before + 3, "all edges at once");
    let text = saved(&dir, &mut worker, &doc, "borders.fodt");
    assert!(
        text.contains("1.5pt dashed #ff0000"),
        "the line keeps its style and color"
    );
    assert!(
        text.contains("fo:border-left=\"none\""),
        "the sides are clear"
    );
}

/// Wide lines on the inner edges' far sides; uneven padding.
const WIDE_INSIDE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles>
 <style:style style:name="T.A1" style:family="table-cell"><style:table-cell-properties fo:padding="0.2in"
  fo:border-left="3pt solid #0000ff" fo:border-right="6pt solid #000000" fo:border-top="none" fo:border-bottom="none"/></style:style>
 <style:style style:name="T.A2" style:family="table-cell"><style:table-cell-properties fo:padding="0.1in"
  fo:border-left="none" fo:border-right="6pt solid #000000" fo:border-top="6pt solid #000000" fo:border-bottom="none"/></style:style>
 </office:automatic-styles>
 <office:body><office:text><table:table table:name="T"><table:table-column table:number-columns-repeated="2"/>
 <table:table-row><table:table-cell table:style-name="T.A1"><text:p>A1</text:p></table:table-cell><table:table-cell><text:p>B1</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell table:style-name="T.A2"><text:p>A2</text:p></table:table-cell><table:table-cell><text:p>B2</text:p></table:table-cell></table:table-row>
 </table:table><text:p/></office:text></office:body>
</office:document>"#;

#[test]
fn inner_borders_replace_both_sides_and_leave_the_rest() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(WIDE_INSIDE);
    worker.post_key(&doc, 0, 1028).expect("home");
    run(&mut worker, &doc, "table.select", &[]);
    let (keep, thin) = ("keep", "0:18:16711680");
    run(
        &mut worker,
        &doc,
        "table.borders",
        &[keep, keep, keep, keep, thin, thin],
    );
    let text = saved(&dir, &mut worker, &doc, "inner.fodt");
    assert!(!text.contains("6pt solid"), "no wide line is left inside");
    assert!(
        text.contains("0.5pt solid #ff0000"),
        "the new line is drawn"
    );
    for kept in [
        "3pt solid #0000ff",
        "fo:padding=\"0.2in\"",
        "fo:padding=\"0.1in\"",
    ] {
        assert!(text.contains(kept), "{kept} stays");
    }
}

/// Each page of a table is selected on its own.
#[test]
fn an_inner_border_clears_the_top_of_a_later_page() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (start, rest) = WIDE_INSIDE.split_once("<table:table-row>").expect("rows");
    let (_, end) = rest.split_once("</table:table>").expect("the table ends");
    let row = r#"<table:table-row><table:table-cell table:style-name="T.A2" table:number-columns-repeated="2"><text:p>x</text:p></table:table-cell></table:table-row>"#;
    let long = format!("{start}{}</table:table>{end}", row.repeat(90));
    let (dir, mut worker, doc) = open(&long);
    worker.post_key(&doc, 0, 1028).expect("home");
    run(&mut worker, &doc, "table.select", &[]);
    run(
        &mut worker,
        &doc,
        "table.borders",
        &["keep", "keep", "keep", "keep", "0:18:16711680", "keep"],
    );
    let text = saved(&dir, &mut worker, &doc, "long.fodt");
    let wide = |cell: &str| {
        let name = cell.split('"').next().expect("a style");
        let at = text
            .find(&format!("<style:style style:name=\"{name}\""))
            .expect("its style");
        let style = &text[at..at + text[at..].find("</style:style>").expect("it ends")];
        style.contains("fo:border-top=\"6pt")
    };
    let cells: Vec<_> = text
        .split("<table:table-cell table:style-name=\"")
        .skip(1)
        .collect();
    assert_eq!(cells.len(), 180, "every cell is styled");
    let kept: Vec<_> = (0..180).filter(|&at| wide(cells[at])).collect();
    assert_eq!(kept, [0, 1], "only the table's own top stays wide");
}

#[test]
fn images_insert_scale_wrap_crop_and_stack() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    let (blue, red, green) = (
        png(dir.path(), "blue.png", [0, 0, 255, 255]),
        png(dir.path(), "red.png", [255, 0, 0, 255]),
        png(dir.path(), "green.png", [0, 255, 0, 255]),
    );
    click(&mut worker, &doc, 150, 150);
    run(&mut worker, &doc, "image.insert", &[&blue]);
    run(&mut worker, &doc, "image.insert", &[&red]);
    pause(&mut worker, &doc);
    run(&mut worker, &doc, "image.size", &["2835", "1890"]);
    run(&mut worker, &doc, "image.anchor_paragraph", &[]);
    run(&mut worker, &doc, "image.wrap_through", &[]);
    let want = [
        (".uno:SetAnchorToPara", "true"),
        (".uno:WrapThrough", "true"),
    ];
    let framed = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        want.iter()
            .all(|(uno, value)| state(seen, uno) == Some(*value))
    });
    for (uno, value) in want {
        assert_eq!(state(&framed, uno), Some(value), "{uno}");
    }
    let (x, y, w, h) = framed.graphic.expect("the image is selected");
    worker.post_key(&doc, 0, 1281).expect("escape");
    let cleared = poll_until(&mut worker, &doc, &framed, HANG, |seen| {
        seen.graphic.is_none()
    });
    click(&mut worker, &doc, x + w / 2, y + h / 2);
    let picked = poll_until(&mut worker, &doc, &cleared, HANG, |seen| {
        seen.graphic.is_some()
    });
    assert!(picked.graphic.is_some(), "the click selects the image");
    pause(&mut worker, &doc);
    run(&mut worker, &doc, "image.crop", &[]);
    pause(&mut worker, &doc);
    worker
        .drag_graphic(&doc, (x + w, y + h), (x + w - w / 3, y + h - h / 3))
        .expect("the handle drags");
    let text = saved(&dir, &mut worker, &doc, "image.fodt");
    assert_eq!(
        text.matches("<draw:frame").count(),
        1,
        "the insert replaced it"
    );
    assert!(text.contains("style:wrap=\"run-through\""), "wrap lands");
    assert!(
        text.contains("text:anchor-type=\"paragraph\""),
        "anchor lands"
    );
    assert!(
        !text.contains("fo:clip=\"rect(0in, 0in, 0in, 0in)\""),
        "the drag crops"
    );
    worker.post_key(&doc, 0, 1281).expect("escape");
    click(&mut worker, &doc, 150, 150);
    poll_until(&mut worker, &doc, &framed, SETTLE, |_| false);
    run(&mut worker, &doc, "image.insert", &[&green]);
    pause(&mut worker, &doc);
    run(&mut worker, &doc, "image.wrap_through", &[]);
    run(&mut worker, &doc, "image.back", &[]);
    let text = saved(&dir, &mut worker, &doc, "stack.fodt");
    let frames: Vec<&str> = text.split("<draw:frame").skip(1).collect();
    assert_eq!(frames.len(), 2, "two images");
    let back = frames
        .iter()
        .find(|frame| frame.contains("draw:z-index=\"0\""))
        .expect("one at the back");
    assert!(back.contains("Image2"), "the new image went back");
}

#[test]
fn the_remaining_layout_rows_reach_the_kernel() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    let (blue, green) = (
        png(dir.path(), "blue.png", [0, 0, 255, 255]),
        png(dir.path(), "green.png", [0, 255, 0, 255]),
    );
    click(&mut worker, &doc, 150, 150);
    run(&mut worker, &doc, "page.break", &[]);
    run(&mut worker, &doc, "image.insert", &[&blue]);
    pause(&mut worker, &doc);
    for id in [
        "image.anchor_page",
        "image.anchor_char",
        "image.wrap_off",
        "image.wrap_on",
        "image.wrap_ideal",
        "image.wrap_left",
        "image.wrap_right",
    ] {
        run(&mut worker, &doc, id, &[]);
    }
    worker.post_key(&doc, 0, 1281).expect("escape");
    click(&mut worker, &doc, 150, 150);
    pause(&mut worker, &doc);
    run(&mut worker, &doc, "image.insert", &[&green]);
    pause(&mut worker, &doc);
    run(&mut worker, &doc, "image.wrap_through", &[]);
    for id in [
        "image.backward",
        "image.forward",
        "image.back",
        "image.front",
    ] {
        run(&mut worker, &doc, id, &[]);
    }
    run(&mut worker, &doc, "image.anchor_as_char", &[]);
    let text = saved(&dir, &mut worker, &doc, "rest.fodt");
    assert!(
        text.contains("fo:break-before=\"page\""),
        "the page break lands"
    );
    assert_eq!(text.matches("<draw:frame").count(), 2, "both images stay");
    assert!(
        text.contains("text:anchor-type=\"as-char\""),
        "as-char lands"
    );
}

#[test]
fn turning_the_page_undoes_in_one_step() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    run(
        &mut worker,
        &doc,
        "page.orientation",
        &["27940", "21590", "true", "0", "4"],
    );
    let text = saved(&dir, &mut worker, &doc, "turned.fodt");
    assert!(text.contains("fo:page-width=\"11in\" fo:page-height=\"8.5in\""));
    assert!(text.contains("style:print-orientation=\"landscape\""));
    run(&mut worker, &doc, "edit.undo", &[]);
    let text = saved(&dir, &mut worker, &doc, "back.fodt");
    assert!(
        text.contains("fo:page-width=\"8.5in\" fo:page-height=\"11in\""),
        "size back"
    );
    assert!(
        text.contains("style:print-orientation=\"portrait\""),
        "flag back"
    );
}

#[test]
fn a_section_keeps_its_own_page_style() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    worker.post_key(&doc, 0, 1029).expect("end");
    run(&mut worker, &doc, "style.new", &["Section 2", "8"]);
    run(&mut worker, &doc, "page.section", &["3", "Section 2"]);
    run(&mut worker, &doc, "page.columns", &["2"]);
    run(&mut worker, &doc, "footer.on", &["true"]);
    run(&mut worker, &doc, "footer.layout", &["2"]);
    let seen = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        state(seen, ".uno:SwPageFooterLayout") == Some("2")
    });
    assert_eq!(state(&seen, ".uno:PageStyleName"), Some("Section 2"));
    let text = saved(&dir, &mut worker, &doc, "section.fodt");
    assert_eq!(
        text.matches("fo:column-count=\"2\"").count(),
        1,
        "one section has columns"
    );
    let section = text
        .split("style:display-name=\"Section 2\"")
        .nth(1)
        .and_then(|rest| rest.split("</style:master-page>").next())
        .expect("the section's master page");
    assert!(
        section.contains("<style:footer-left>"),
        "its footer differs on even pages"
    );
    let standard = text
        .split("<style:master-page style:name=\"Standard\"")
        .nth(1)
        .and_then(|rest| rest.split("<style:master-page").next())
        .expect("the first section's master page");
    assert!(
        !standard.contains("<style:footer"),
        "the first section keeps no footer"
    );
}

#[test]
fn a_selected_picture_copies_and_cuts() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    let blue = png(dir.path(), "blue.png", [0, 0, 255, 255]);
    click(&mut worker, &doc, 150, 150);
    run(&mut worker, &doc, "image.insert", &[&blue]);
    pause(&mut worker, &doc);
    let flavors = worker.copy(&doc).expect("copies");
    assert!(
        flavors
            .iter()
            .any(|(mime, data)| mime == "image/png" && !data.is_empty()),
        "the picture goes out"
    );
    worker.cut(&doc).expect("cuts");
    let text = saved(&dir, &mut worker, &doc, "cut.fodt");
    assert_eq!(text.matches("<draw:frame").count(), 0, "the cut takes it");
    let again = worker.cut(&doc).expect_err("nothing is left to cut");
    assert!(
        again.to_string().contains("the cut removed nothing"),
        "{again}"
    );
}

#[test]
fn page_of_count_in_the_footer_survives_a_docx_round_trip() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    pause(&mut worker, &doc);
    run(&mut worker, &doc, "page.break", &[]);
    // ElyDoc's Insert > Page X of Y.
    run(&mut worker, &doc, "footer.page_of_count", &[]);
    let docx = dir.path().join("pages.docx");
    doc.save_as(&mut worker, &crate::file_url(&docx), "docx")
        .expect("saves docx");
    let again = worker
        .load(&crate::file_url(&docx))
        .expect("the docx loads");
    let text = saved(&dir, &mut worker, &again, "again.fodt");
    let footer = &text[text.find("<style:footer>").expect("a footer")..];
    let footer = &footer[..footer.find("</style:footer>").expect("it closes")];
    let words = footer.replace("<text:s/>", " ");
    let page = words.find("</text:page-number>").expect("the page field");
    assert!(
        words[page..].starts_with("</text:page-number> / <text:page-count>2<"),
        "3 / 12 form: {footer}"
    );
}

#[test]
fn document_fields_and_column_break_work_and_survive_docx() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    pause(&mut worker, &doc);
    run(&mut worker, &doc, "field.date", &[]);
    run(&mut worker, &doc, "field.date_var", &[]);
    run(&mut worker, &doc, "field.time", &[]);
    run(&mut worker, &doc, "field.time_var", &[]);
    run(&mut worker, &doc, "field.title", &[]);
    run(&mut worker, &doc, "field.author", &[]);
    run(&mut worker, &doc, "field.subject", &[]);
    // Fresh fields may have nothing to update.
    if let Err(error) = worker.run(&doc, "field.update_all", &[]) {
        assert!(crate::is_nothing(&error), "{error}");
    }
    run(&mut worker, &doc, "page.columns", &["2"]);
    run(&mut worker, &doc, "break.column", &[]);
    let text = saved(&dir, &mut worker, &doc, "fields.fodt");
    assert!(text.contains("<text:date"), "date field: {text}");
    assert!(text.contains("<text:time"), "time field: {text}");
    assert!(text.contains("<text:title"), "title field: {text}");
    assert!(text.contains("<text:subject"), "subject field: {text}");
    assert!(
        text.contains("<text:author-name") || text.contains("<text:initial-creator"),
        "author field: {text}"
    );
    assert!(
        text.contains("fo:break-before=\"column\""),
        "column break: {text}"
    );
    let docx = dir.path().join("fields.docx");
    doc.save_as(&mut worker, &crate::file_url(&docx), "docx")
        .expect("saves docx");
    let again = worker
        .load(&crate::file_url(&docx))
        .expect("the docx loads");
    let round = saved(&dir, &mut worker, &again, "round.fodt");
    assert!(round.contains("<text:date"), "date survives docx");
    assert!(round.contains("<text:time"), "time survives docx");
    assert!(
        round.contains("fo:break-before=\"column\""),
        "column break survives docx"
    );
}

#[test]
fn move_paragraph_and_document_jumps_work_in_writer() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    assert!(crate::commands::edits("paragraph.move_up"));
    assert!(crate::commands::edits("paragraph.move_down"));
    for jump in [
        "note.next",
        "note.previous",
        "note.anchor",
        "table.next",
        "table.previous",
        "bookmark.next",
        "bookmark.previous",
    ] {
        assert!(!crate::commands::edits(jump), "{jump} does not edit");
    }
    let body = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text"><office:body><office:text><text:p>First</text:p><text:p>Second</text:p><text:p>Third</text:p></office:text></office:body></office:document>"#;
    let (dir, mut worker, doc) = open(body);
    click(&mut worker, &doc, 150, 150);
    pause(&mut worker, &doc);
    run(&mut worker, &doc, "paragraph.move_down", &[]);
    let after_down = saved(&dir, &mut worker, &doc, "down.fodt");
    let first_pos = after_down.find(">First<").expect("first");
    let second_pos = after_down.find(">Second<").expect("second");
    assert!(second_pos < first_pos, "First moved below Second");
    run(&mut worker, &doc, "paragraph.move_up", &[]);
    let after_up = saved(&dir, &mut worker, &doc, "up.fodt");
    let first_pos = after_up.find(">First<").expect("first");
    let second_pos = after_up.find(">Second<").expect("second");
    assert!(first_pos < second_pos, "First moved back above Second");
    let jump_doc = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:body><office:text>
  <text:p>Intro paragraph</text:p>
  <text:p><text:bookmark text:name="MarkOne"/>Alpha<text:note text:id="ftn1" text:note-class="footnote"><text:note-citation>1</text:note-citation><text:note-body><text:p>Note one</text:p></text:note-body></text:note></text:p>
  <table:table table:name="Table1"><table:table-column/><table:table-row><table:table-cell><text:p>Cell1</text:p></table:table-cell></table:table-row></table:table>
  <text:p>Middle paragraph</text:p>
  <table:table table:name="Table2"><table:table-column/><table:table-row><table:table-cell><text:p>Cell2</text:p></table:table-cell></table:table-row></table:table>
  <text:p><text:bookmark text:name="MarkTwo"/>Gamma<text:note text:id="ftn2" text:note-class="footnote"><text:note-citation>2</text:note-citation><text:note-body><text:p>Note two</text:p></text:note-body></text:note></text:p>
 </office:text></office:body>
</office:document>"#;
    let (_jdir, mut jw, jdoc) = open(jump_doc);
    click(&mut jw, &jdoc, 150, 150);
    let y = |ev: &Events| ev.cursor.expect("cursor").1;
    let jump = |w: &mut Worker, prev: &Events, cmd: &str| {
        run(w, &jdoc, cmd, &[]);
        poll_until(w, &jdoc, prev, HANG, |seen| {
            seen.cursor.is_some() && seen.cursor != prev.cursor
        })
    };
    let start = poll_until(&mut jw, &jdoc, &Events::default(), HANG, |seen| {
        seen.cursor.is_some()
    });
    let tbl1 = jump(&mut jw, &start, "table.next");
    assert!(y(&tbl1) > y(&start), "jumped into first table");
    let tbl2 = jump(&mut jw, &tbl1, "table.next");
    assert!(y(&tbl2) > y(&tbl1), "jumped into second table");
    let back_tbl1 = jump(&mut jw, &tbl2, "table.previous");
    assert_eq!(y(&back_tbl1), y(&tbl1), "jumped back to first table");
    let note2 = jump(&mut jw, &back_tbl1, "note.next");
    assert!(y(&note2) > y(&tbl2), "jumped to second footnote anchor");
    let in_note2 = jump(&mut jw, &note2, "note.anchor");
    assert!(y(&in_note2) > y(&note2), "jumped into footnote body");
    let back_anchor = jump(&mut jw, &in_note2, "note.anchor");
    assert_eq!(y(&back_anchor), y(&note2), "jumped back to footnote anchor");
    let note1 = jump(&mut jw, &back_anchor, "note.previous");
    assert!(y(&note1) < y(&tbl1), "jumped to first footnote anchor");
    let again_note2 = jump(&mut jw, &note1, "note.next");
    assert_eq!(
        y(&again_note2),
        y(&note2),
        "jumped to second footnote again"
    );
    let mark2 = jump(&mut jw, &again_note2, "bookmark.previous");
    let mark1 = jump(&mut jw, &mark2, "bookmark.previous");
    assert!(y(&mark1) < y(&mark2), "jumped to earlier bookmark");
    let back_mark2 = jump(&mut jw, &mark1, "bookmark.next");
    assert_eq!(
        y(&back_mark2),
        y(&mark2),
        "jumped forward to second bookmark"
    );
}

/// GitHub #291: listed, applied in one step and undone.
#[test]
fn a_table_style_is_listed_and_applied_in_one_step() {
    use super::analysis::steps;
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    let json = worker.values(&doc, ".uno:StyleApply").expect("styles");
    let listed = crate::commands::styles(&json, "32").expect("table styles");
    assert!(listed.iter().any(|name| name == "Box List Blue"));
    click(&mut worker, &doc, 150, 150);
    run(&mut worker, &doc, "table.insert", &["2", "2"]);
    let before = steps(&mut worker, &doc);
    let blue = "table:template-name=\"Box List Blue\"";
    run(
        &mut worker,
        &doc,
        "format.style",
        &["Box List Blue", "TableStyles"],
    );
    assert_eq!(steps(&mut worker, &doc), before + 1, "one step");
    assert!(saved(&dir, &mut worker, &doc, "blue.fodt").contains(blue));
    run(&mut worker, &doc, "edit.undo", &[]);
    assert!(!saved(&dir, &mut worker, &doc, "undone.fodt").contains(blue));
}

/// Nor does a new row, which puts the style on again.
#[test]
fn a_table_style_leaves_what_the_cells_say() {
    use super::jumps::text;
    const SAID: [&str; 8] = [
        "$18",
        "12%",
        "007",
        "3/4",
        "12:30",
        "2027-01-02",
        "1,234.50",
        "TRUE",
    ];
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let lines = SAID.map(|said| format!("<text:p>kept;{said}</text:p>"));
    let (dir, mut worker, doc) = open(&text(&lines.concat()));
    let json = worker.values(&doc, ".uno:StyleApply").expect("styles");
    let listed = crate::commands::styles(&json, "32").expect("table styles");
    let mut lost = Vec::new();
    let mut look = |worker: &mut Worker, step: &str| {
        pause(worker, &doc);
        let flat = saved(&dir, worker, &doc, "now.fodt");
        let gone = SAID
            .iter()
            .filter(|said| !flat.contains(&format!(">{said}<")));
        lost.extend(gone.map(|said| format!("{step}: {said}")));
    };
    run(&mut worker, &doc, "edit.select_all", &[]);
    run(&mut worker, &doc, "table.from_text", &[";", "true"]);
    look(&mut worker, "made");
    for name in &listed {
        run(&mut worker, &doc, "format.style", &[name, "TableStyles"]);
        look(&mut worker, name);
        run(&mut worker, &doc, "table.row_below", &[]);
        look(&mut worker, &format!("{name}, a row more"));
        run(&mut worker, &doc, "edit.undo", &[]);
        run(&mut worker, &doc, "edit.undo", &[]);
    }
    assert!(lost.is_empty(), "{} lost: {lost:#?}", lost.len());
}

/// GitHub #290: text and tables convert, split and fit.
#[test]
fn a_table_converts_fits_and_splits_in_one_step_each() {
    use super::analysis::steps;
    use super::jumps::text;
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(&text(&format!(
        "<text:p>A,B</text:p><text:p>{},2</text:p>",
        "wide".repeat(16)
    )));
    run(&mut worker, &doc, "edit.select_all", &[]);
    let mut before = steps(&mut worker, &doc);
    for (id, values, tables, holds) in [
        ("table.from_text", &[",", "true"][..], 1, "table:table-cell"),
        ("table.optimal_width", &[], 1, "table:table-cell"),
        ("table.to_text", &["\t"], 0, "<text:tab/>"),
    ] {
        run(&mut worker, &doc, id, values);
        pause(&mut worker, &doc);
        let after = steps(&mut worker, &doc);
        assert_eq!(after, before + 1, "{id} is one step");
        before = after;
        let flat = saved(&dir, &mut worker, &doc, "now.fodt");
        assert_eq!(flat.matches("<table:table ").count(), tables, "{id}");
        assert!(flat.contains(holds), "{id}: {holds}");
    }
    let flat = saved(&dir, &mut worker, &doc, "text.fodt");
    assert!(flat.contains("wide"), "the words stay");
    run(&mut worker, &doc, "table.insert", &["2", "3"]);
    pause(&mut worker, &doc);
    worker.post_key(&doc, 0, 1024).expect("down a row");
    pause(&mut worker, &doc);
    let before = steps(&mut worker, &doc);
    run(&mut worker, &doc, "table.split_table", &["3"]);
    assert_eq!(steps(&mut worker, &doc), before + 1, "a split is one step");
    let flat = saved(&dir, &mut worker, &doc, "split.fodt");
    assert_eq!(flat.matches("<table:table ").count(), 2, "two tables");
}

/// One undo step opens it; the next jump adds none.
#[test]
fn a_jump_opens_a_header_or_footer_and_goes_in() {
    use super::analysis::steps;
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    for (jump, tag) in [("header.go", "style:header"), ("footer.go", "style:footer")] {
        let (dir, mut worker, doc) = open(FODT);
        let before = steps(&mut worker, &doc);
        for _ in 0..2 {
            run(&mut worker, &doc, jump, &[]);
            assert_eq!(steps(&mut worker, &doc), before + 1, "{jump}");
        }
        for ch in "Within".chars() {
            worker.post_key(&doc, ch as u32, 0).expect("type");
        }
        let flat = saved(&dir, &mut worker, &doc, "part.fodt");
        let (_, rest) = flat.split_once(&format!("<{tag}>")).expect("it opens");
        let (part, _) = rest.split_once(&format!("</{tag}>")).expect("it closes");
        assert!(part.contains("Within"), "{jump}: {part}");
    }
}
