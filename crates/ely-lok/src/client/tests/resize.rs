//! Slide sizes: changed, same, refused (0191), read exactly (0203).

use super::analysis::{skip, steps};
use super::sheet::open_sheet;
use super::show::open_deck;
use super::*;

#[test]
fn a_size_change_a_same_size_and_a_refusal_land_apart() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_deck();
    worker
        .run(&doc, "slide.size", &["25400", "19050", "true"])
        .expect("resizes");
    let before = steps(&mut worker, &doc);
    let same = worker
        .run(&doc, "slide.width", &["25400", "true"])
        .expect_err("no change");
    assert!(
        crate::is_nothing(&same),
        "the same width changes nothing: {same}"
    );
    assert_eq!(steps(&mut worker, &doc), before, "no undo step");
    worker
        .run(&doc, "slide.height", &["15750", "true"])
        .expect("a new height");
    assert_eq!(steps(&mut worker, &doc), before + 1, "one undo step");
    assert!(
        worker.run(&doc, "slide.width", &["999", "true"]).is_err(),
        "under 1 cm"
    );
    let (_sheet_dir, mut sheets, book) = open_sheet();
    let refused = sheets
        .run(&book, "slide.width", &["30000", "true"])
        .expect_err("no slides");
    assert!(
        !crate::is_nothing(&refused),
        "a refusal stays an error: {refused}"
    );
}

/// Two slides on masters of different heights.
const MIXED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
 xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.presentation">
 <office:styles/>
 <office:automatic-styles>
  <style:page-layout style:name="PMTall"><style:page-layout-properties fo:page-width="25.4cm" fo:page-height="19.05cm" fo:margin-left="2cm" fo:margin-right="2cm" fo:margin-top="1cm" fo:margin-bottom="1cm" style:print-orientation="landscape"/></style:page-layout>
  <style:page-layout style:name="PMShort"><style:page-layout-properties fo:page-width="25.4cm" fo:page-height="15.75cm" fo:margin-left="2cm" fo:margin-right="2cm" fo:margin-top="1cm" fo:margin-bottom="1cm" style:print-orientation="landscape"/></style:page-layout>
 </office:automatic-styles>
 <office:master-styles>
  <style:master-page style:name="Tall" style:page-layout-name="PMTall"/>
  <style:master-page style:name="Short" style:page-layout-name="PMShort"/>
 </office:master-styles>
 <office:body><office:presentation>
  <draw:page draw:name="One" draw:master-page-name="Tall"/>
  <draw:page draw:name="Two" draw:master-page-name="Short"/>
 </office:presentation></office:body>
</office:document>"#;

/// Each slide's height, read on it.
fn heights(worker: &mut Worker, doc: &Doc) -> Vec<i64> {
    let heights = (0..2)
        .map(|part| {
            doc.show_sheet(worker, part).expect("shows the slide");
            doc.size(worker).expect("the size").1
        })
        .collect();
    doc.show_sheet(worker, 0).expect("back to the first");
    heights
}

#[test]
fn a_width_keeps_each_slides_own_height() {
    if skip() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install().expect("LOK"), &dir.path().join("p")).expect("up");
    let path = dir.path().join("mixed.fodp");
    std::fs::write(&path, MIXED).expect("writes");
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    let before = heights(&mut worker, &doc);
    assert_ne!(before[0], before[1], "the slides differ in height");
    let steps_before = steps(&mut worker, &doc);
    worker
        .run(&doc, "slide.width", &["30000", "true"])
        .expect("a new width");
    assert_eq!(
        heights(&mut worker, &doc),
        before,
        "each slide kept its height"
    );
    assert_eq!(steps(&mut worker, &doc), steps_before + 1, "one undo step");
    // Redo writes what the step recorded, margins too.
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    worker.run(&doc, "edit.redo", &[]).expect("redoes");
    assert_eq!(
        heights(&mut worker, &doc),
        before,
        "each slide kept its height again"
    );
    let out = dir.path().join("kept.fodp");
    doc.save_as(&mut worker, &crate::file_url(&out), "fodp")
        .expect("saves");
    let text = std::fs::read_to_string(&out).expect("reads");
    assert_eq!(
        text.matches("fo:margin-left=\"2cm\"").count(),
        2,
        "both layouts keep their margins"
    );
    assert!(!text.contains("margin-left=\"-"), "no margin went negative");
    let again = worker
        .run(&doc, "slide.width", &["30000", "true"])
        .expect_err("every slide has it");
    assert!(crate::is_nothing(&again), "{again}");
}

#[test]
fn a_batch_runs_past_a_command_with_nothing_to_change() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_deck();
    worker
        .run(&doc, "slide.size", &["25400", "19050", "true"])
        .expect("resizes");
    let before = steps(&mut worker, &doc);
    let batch: [(&str, &[&str]); 3] = [
        ("slide.width", &["30000", "true"]),
        ("slide.width", &["30000", "true"]),
        ("slide.height", &["15750", "true"]),
    ];
    worker
        .run_all(&doc, &batch)
        .expect("the batch changed something");
    assert_eq!(steps(&mut worker, &doc), before + 2, "both changes ran");
    let only: [(&str, &[&str]); 2] = [
        ("edit.select_all", &[]),
        ("slide.height", &["15750", "true"]),
    ];
    let nothing = worker
        .run_all(&doc, &only)
        .expect_err("selecting changes nothing");
    assert!(crate::is_nothing(&nothing), "{nothing}");
}

#[test]
fn the_design_reads_the_page_size_as_stored() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_deck();
    worker
        .run(&doc, "slide.size", &["25404", "19050", "true"])
        .expect("resizes");
    let json = worker.values(&doc, crate::show::DESIGN).expect("reads");
    let (w, h) = crate::show::design(&json).expect("parses").size;
    assert_eq!((w, h), (25404, 19050), "the page in 1/100 mm");
    // ElyShow's design panel shows centimetres to two places (R27.53).
    assert_eq!(format!("{:.2}", w as f64 / 1000.0), "25.40");
}
