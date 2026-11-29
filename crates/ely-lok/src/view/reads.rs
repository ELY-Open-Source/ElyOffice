//! What the view knows, for apps to read.

use gpui::{FocusHandle, Pixels, Point};

use super::LokView;
use crate::Rect;

impl LokView {
    /// Whether the kernel was told Ely's scheme.
    pub fn lit(&self) -> bool {
        self.lit
    }

    /// The kernel's state for `uno`, as LOK reports it (LOK-05).
    pub fn state(&self, uno: &str) -> Option<&str> {
        self.states.get(uno)
    }

    /// The selected object's frame in twips, if any.
    pub fn graphic(&self) -> Option<Rect> {
        self.graphic
    }

    /// Bumps when comments or tracked changes change.
    pub fn review(&self) -> u64 {
        self.review
    }

    /// The cursor in twips, if the kernel shows one.
    pub fn cursor(&self) -> Option<Rect> {
        self.cursor
    }

    /// Whether the kernel shows a caret.
    pub fn caret(&self) -> bool {
        self.cursor_visible && self.cursor.is_some()
    }

    /// Counts cursor moves the kernel reported.
    pub fn moves(&self) -> u64 {
        self.moves
    }

    /// What a spreadsheet reports about its current cell.
    pub fn cell(&self) -> &crate::Cell {
        &self.cell
    }

    /// Document twips as a point inside the view.
    pub fn place(&self, at: (i32, i32)) -> gpui::Point<gpui::Pixels> {
        self.window_point(at) - self.origin
    }

    /// The view's size in pixels at the last paint.
    pub fn viewport(&self) -> (f32, f32) {
        self.viewport
    }

    /// Frozen columns and rows, in twips.
    pub fn frozen(&self) -> (i32, i32) {
        self.frozen
    }

    /// The view's top left in window coordinates.
    pub fn origin(&self) -> gpui::Point<gpui::Pixels> {
        self.origin
    }

    /// A view-local point as document twips.
    pub fn twips_at(&self, at: gpui::Point<gpui::Pixels>) -> (i32, i32) {
        self.doc_point(at + self.origin)
    }

    /// Each page's frame in twips.
    pub fn pages(&self) -> &[Rect] {
        &self.pages
    }

    /// The selection's rectangles in twips.
    pub fn selection(&self) -> &[Rect] {
        &self.selection
    }

    /// Whether an open find box's matches are what's selected.
    pub fn selects_found(&self) -> bool {
        self.finding && !self.selection.is_empty() && self.selection.iter().all(|rect| covered(*rect, &self.search.1))
    }

    /// The last search's count and matches.
    pub fn search(&self) -> (u64, &[Rect]) {
        (self.search.0, &self.search.1)
    }

    /// Replace All's last report: its bump and count.
    pub fn replaced(&self) -> (u64, u64) {
        self.replaced
    }

    /// Missing fonts, each with the families drawn instead.
    pub fn missing_fonts(&self) -> &[(String, Vec<String>)] {
        &self.fonts
    }

    /// Takes the kernel's last menu and the click that asked.
    pub fn take_menu(&mut self) -> Option<(String, Option<Point<Pixels>>)> {
        let menu = self.menu.take()?;
        Some((menu, self.right_at.take()))
    }

    /// The paragraph's tab stops in 1/100 mm, and their document.
    pub fn tabs(&self) -> (&[i32], crate::Doc) {
        let mut doc = self.doc.clone();
        doc.rev = self.tabs.1;
        (&self.tabs.0, doc)
    }

    /// The handle apps focus to type into the document.
    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus
    }

    /// Whether the clipboard `html` is this view's last copy.
    pub fn holds_copy(&self, html: &str) -> bool {
        super::clip::mark_of(html).is_some_and(|mark| self.copied.as_deref() == Some(mark))
    }
}

/// Whether the matches fill `rect`; Calc merges neighbouring cells.
fn covered((x, y, w, h): Rect, found: &[Rect]) -> bool {
    // Calc leaves a twip between neighbouring cells.
    let overlap = |&(fx, fy, fw, fh): &Rect| {
        let wide = (x + w).min(fx + fw + 1) - x.max(fx);
        let tall = (y + h).min(fy + fh + 1) - y.max(fy);
        i64::from(wide.max(0)) * i64::from(tall.max(0))
    };
    found.iter().map(overlap).sum::<i64>() >= i64::from(w) * i64::from(h)
}

#[cfg(test)]
mod tests {
    use super::covered;

    #[test]
    fn neighbouring_matches_cover_their_merged_selection() {
        // What Calc reports for hits in A1 and A2.
        let cells = [(0, 0, 1279, 255), (0, 256, 1279, 255)];
        assert!(covered((0, 0, 1279, 511), &cells));
        assert!(covered((0, 256, 1279, 255), &cells));
        assert!(!covered((0, 0, 1279, 767), &cells), "a row past the matches");
        assert!(!covered((0, 0, 1279, 255), &[]));
    }
}
