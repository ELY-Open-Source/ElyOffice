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

    /// Whether an object is selected, laid out yet or not.
    pub fn object(&self) -> bool {
        self.object
    }

    /// Takes `batch` as if the worker sent it.
    #[cfg(any(test, feature = "test-support"))]
    pub fn told(&mut self, batch: crate::Events, cx: &mut gpui::Context<Self>) {
        self.apply_batch(batch, None, cx);
    }

    /// The selected object's frame in twips, once laid out.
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

    /// Whether input `seq` landed and its reports came in.
    pub fn reported(&self, seq: u64) -> bool {
        self.applied >= seq && self.heard.1.iter().all(|&(at, _)| at > seq)
    }

    /// Batches and landings arrive out of order; keep the latest.
    pub(super) fn seen_revision(&mut self, revision: u64) {
        self.doc.rev = self.doc.rev.max(revision);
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

    /// Whether the selection is still the find step's match.
    pub fn selects_found(&self) -> bool {
        self.found.1 && self.selection == self.found.0
    }

    /// The slide or sheet shown.
    pub fn part(&self) -> usize {
        self.part
    }

    /// The selection's rectangles in twips.
    pub fn selection(&self) -> &[Rect] {
        &self.selection
    }

    /// Whether a pointer drag is in progress.
    pub fn is_dragging(&self) -> bool {
        self.dragging
    }

    /// The last search's count and matches.
    pub fn search(&self) -> (u64, &[crate::Found]) {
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
    pub fn tabs(&self) -> (&[crate::TabStop], crate::Doc) {
        let mut doc = self.doc.clone();
        doc.rev = self.tabs.1;
        (&self.tabs.0, doc)
    }

    /// The handle apps focus to type into the document.
    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus
    }

    /// The tiles painted for the current state (test evidence).
    #[cfg(any(test, feature = "test-support"))]
    pub fn tile_count(&self) -> usize {
        self.tiles.values().filter(|tile| !tile.stale).count()
    }
}
