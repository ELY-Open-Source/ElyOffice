//! The format panel's log of a chosen number kind (#191).

use std::time::Instant;

use gpui::EntityId;

/// A chosen number kind, judged by the next issued read.
pub(super) struct Chosen {
    pub(super) kind: &'static str,
    pub(super) at: Instant,
    pub(super) view: EntityId,
    pub(super) cell: (u64, String),
    pub(super) issued: bool,
    /// Which choice this is; a read judges only its own.
    pub(super) serial: u64,
}

impl Chosen {
    /// Field logs place a stall: kernel, queue or panel.
    pub(super) fn judge(self, shown: &str, cell: &(u64, String)) {
        let ms = self.at.elapsed().as_millis();
        if *cell == self.cell {
            log::info!(
                "table: number kind {} chosen, {shown} shown {ms} ms after",
                self.kind
            );
        } else {
            log::info!(
                "table: number kind {} chosen; the read {ms} ms after is another cell's",
                self.kind
            );
        }
    }
}

/// The choice a read was issued for, if still waiting.
pub(super) fn own(slot: &mut Option<Chosen>, judges: Option<u64>) -> Option<Chosen> {
    slot.take_if(|chosen| Some(chosen.serial) == judges)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chosen(kind: &'static str, serial: u64) -> Chosen {
        let view = EntityId::from(1u64);
        Chosen {
            kind,
            at: Instant::now(),
            view,
            cell: (0, "A1".into()),
            issued: true,
            serial,
        }
    }

    #[test]
    fn a_late_read_leaves_the_next_choice_waiting() {
        // Currency's read is out when date is chosen.
        let mut slot = Some(chosen("date", 2));
        assert!(
            own(&mut slot, Some(1)).is_none(),
            "currency's read judges nothing"
        );
        assert_eq!(
            own(&mut slot, Some(2)).map(|chosen| chosen.kind),
            Some("date")
        );
        assert!(slot.is_none());
    }
}
