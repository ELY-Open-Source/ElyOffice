//! Linking empties a slide; the scores take its place.

use std::io;

use ely_lok::{Doc, Worker, show};

/// Empties `parts` as read at `at`; false in masters.
pub(super) fn clear(
    worker: &mut Worker,
    (doc, at): (&Doc, &Doc),
    parts: &[usize],
) -> io::Result<bool> {
    // The master view may open after the read.
    if show::design(&worker.values(doc, show::DESIGN)?)?.master_view {
        return Ok(false);
    }
    let slides: Vec<String> = parts.iter().map(usize::to_string).collect();
    // Unnamed slides take their place's name; only positions read.
    worker.run(at, "slide.clear", &[&slides.join(";")])?;
    Ok(true)
}
