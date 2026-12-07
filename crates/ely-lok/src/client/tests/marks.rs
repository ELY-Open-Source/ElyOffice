//! The number format read names the marked ranges (0190).

use super::sheet::{SHEETS, open_book};
use super::*;
use crate::sheet;

/// Goes to `range` and reads its marks.
fn marks(worker: &mut Worker, doc: &Doc, range: &str) -> String {
    worker.run(doc, "cell.goto", &[range]).expect("the range");
    sheet::marks(&worker.values(doc, sheet::NUMBER).expect("the read")).expect("marks")
}

#[test]
fn the_marks_tell_ranges_apart_at_one_cursor() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (_dir, mut worker, doc) = open_book(SHEETS);
    // Each range below starts at A1, where the cursor lands.
    let one = marks(&mut worker, &doc, "A1");
    let two = marks(&mut worker, &doc, "A1:A2");
    let three = marks(&mut worker, &doc, "A1:A3");
    assert_ne!(two, one, "a range is not its cursor");
    assert_ne!(three, two, "a longer range differs");
    assert_eq!(
        marks(&mut worker, &doc, "A1:A3"),
        three,
        "the same range reads the same"
    );
}
