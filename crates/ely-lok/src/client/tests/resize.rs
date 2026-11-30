//! A slide size: changed, the same, or refused (0191).

use super::analysis::{skip, steps};
use super::sheet::open_sheet;
use super::show::open_deck;

#[test]
fn a_size_change_a_same_size_and_a_refusal_land_apart() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_deck();
    worker.run(&doc, "slide.size", &["25400", "19050", "true"]).expect("resizes");
    let before = steps(&mut worker, &doc);
    let same = worker.run(&doc, "slide.width", &["25400", "true"]).expect_err("no change");
    assert!(crate::is_nothing(&same), "the same width changes nothing: {same}");
    assert_eq!(steps(&mut worker, &doc), before, "no undo step");
    worker.run(&doc, "slide.height", &["15750", "true"]).expect("a new height");
    assert_eq!(steps(&mut worker, &doc), before + 1, "one undo step");
    assert!(worker.run(&doc, "slide.width", &["999", "true"]).is_err(), "under 1 cm");
    let (_sheet_dir, mut sheets, book) = open_sheet();
    let refused = sheets.run(&book, "slide.width", &["30000", "true"]).expect_err("no slides");
    assert!(!crate::is_nothing(&refused), "a refusal stays an error: {refused}");
}
