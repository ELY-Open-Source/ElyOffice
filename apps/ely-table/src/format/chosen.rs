//! The format panel's log of a chosen number kind (#191).

use std::time::Instant;

use gpui::EntityId;

/// A chosen number kind, judged by the first read issued after it.
pub(super) struct Chosen {
    pub(super) kind: &'static str,
    pub(super) at: Instant,
    pub(super) view: EntityId,
    pub(super) cell: (u64, String),
    pub(super) issued: bool,
}

impl Chosen {
    /// Field logs place a stall: kernel, queue or panel.
    pub(super) fn judge(self, shown: &str, cell: &(u64, String)) {
        let ms = self.at.elapsed().as_millis();
        if *cell == self.cell {
            log::info!("table: number kind {} chosen, {shown} shown {ms} ms after", self.kind);
        } else {
            log::info!("table: number kind {} chosen; the read {ms} ms after is another cell's", self.kind);
        }
    }
}
