//! Each edit, timed to the screen that shows it (PERF-02).
use std::{collections::VecDeque, time::Instant};

/// The generation showing an edit; None: no tile changed.
pub(super) type Picture = Result<Option<u64>, &'static str>;

/// Revision, generation, dropped invalidations, events heard.
pub(super) type State = (u64, u64, bool, u64);

/// An edit's picture from the states read around it.
pub(super) fn picture(before: Option<State>, after: Option<State>, failed: bool) -> Picture {
    match (before, after) {
        _ if failed => Err("it failed"),
        // A blind kernel drops its invalidations; the repaint shows it.
        (Some((_, before, blind, _)), Some((_, after, ..))) => {
            Ok((after > before || blind).then_some(after))
        }
        _ => Err("its state is unread"),
    }
}

/// One edit on its way to the screen.
struct Edit {
    seq: u64,
    kind: &'static str,
    at: Instant,
    /// The generation that shows it, once it ran.
    shows: Option<u64>,
}

#[derive(Default)]
pub(super) struct EditClock {
    /// Edits not yet on screen, oldest first.
    edits: VecDeque<Edit>,
    /// Whether the view draws; a hidden view's edits never show.
    shown: bool,
    /// Background work held while an edit waits.
    ahead: Option<super::off::Ahead>,
    /// Since when the first screen is awaited.
    first: Option<Instant>,
    /// A tile reached the screen; logged once (PERF-03).
    drew: bool,
}

impl EditClock {
    /// A clock that holds `ahead`'s background work for its edits.
    pub(super) fn ahead_of(ahead: super::off::Ahead) -> Self {
        let mut clock = EditClock {
            ahead: Some(ahead),
            ..EditClock::default()
        };
        clock.await_first();
        clock
    }

    /// Background reads wait for the first screen.
    fn await_first(&mut self) {
        if !self.drew && self.first.is_none() {
            log::debug!("lok: background work waits for the first screen");
            self.first = Some(Instant::now());
            self.hold();
        }
    }

    /// Each edit, and the first screen, holds from its start.
    fn hold(&mut self) {
        let since = self.edits.back().map(|edit| edit.at).max(self.first);
        if let Some(ahead) = &mut self.ahead {
            ahead.hold(since);
        }
    }

    /// Edit `seq` of `kind` was queued.
    pub(super) fn sent(&mut self, seq: u64, kind: &'static str) {
        if !self.shown {
            log::debug!("lok: edit {seq} {kind} never drawn: the view is hidden");
            return;
        }
        self.edits.push_back(Edit {
            seq,
            kind,
            at: Instant::now(),
            shows: None,
        });
        self.hold();
    }

    /// Edit `seq` ran in the kernel with `picture`.
    pub(super) fn landed(&mut self, seq: u64, picture: Picture) {
        let Some(at) = self.edits.iter().position(|edit| edit.seq == seq) else {
            return;
        };
        match picture {
            Ok(Some(generation)) => self.edits[at].shows = Some(generation),
            Ok(None) => self.never(at, "it changed no tile"),
            Err(why) => self.never(at, why),
        }
        self.hold();
    }

    /// A frame showing `shows` was drawn; failed tiles show nothing.
    pub(super) fn painted(&mut self, shows: Option<u64>, failed: bool) {
        match shows {
            _ if failed => log::debug!("lok: a frame failed to draw; its edits wait"),
            Some(generation) => self.drawn(generation),
            None => {}
        }
        self.hold();
    }

    /// A whole screen at `generation` reached the window.
    fn drawn(&mut self, generation: u64) {
        self.edits.retain(|edit| {
            let shown = edit.shows.is_some_and(|shows| shows <= generation);
            if shown {
                log::debug!(
                    "lok: edit {} {} to tile {} ms",
                    edit.seq,
                    edit.kind,
                    edit.at.elapsed().as_millis()
                );
            }
            !shown
        });
    }

    /// The view draws from now on.
    pub(super) fn showing(&mut self) {
        self.shown = true;
        self.await_first();
    }

    /// The first screen reached the window.
    pub(super) fn first_drawn(&mut self) {
        self.drew = true;
        self.first = None;
        self.hold();
    }

    pub(super) fn drew(&self) -> bool {
        self.drew
    }

    /// The view stopped drawing; its edits never show.
    pub(super) fn hidden(&mut self) {
        self.shown = false;
        self.first = None;
        while !self.edits.is_empty() {
            self.never(0, "the view was hidden");
        }
        self.hold();
    }

    /// Whether an edit waits for its screen.
    pub(super) fn waiting(&self) -> bool {
        !self.edits.is_empty()
    }

    fn never(&mut self, at: usize, why: &str) {
        if let Some(edit) = self.edits.remove(at) {
            log::debug!("lok: edit {} {} never drawn: {why}", edit.seq, edit.kind);
        }
    }

    #[cfg(test)]
    fn pending(&self) -> Vec<u64> {
        self.edits.iter().map(|edit| edit.seq).collect()
    }

    /// The generation each waiting edit shows at.
    #[cfg(test)]
    pub(super) fn awaited(&self) -> Vec<Option<u64>> {
        self.edits.iter().map(|edit| edit.shows).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{EditClock, picture};

    fn shown() -> EditClock {
        let mut clock = EditClock::default();
        clock.showing();
        clock
    }

    #[test]
    fn the_first_screen_holds_until_drawn_or_hidden() {
        let mut clock = shown();
        assert!(clock.first.is_some(), "showing awaits the first screen");
        clock.hidden();
        assert!(clock.first.is_none(), "a hidden view holds nothing");
        clock.showing();
        clock.first_drawn();
        clock.showing();
        assert!(
            clock.first.is_none() && clock.drew(),
            "later screens hold nothing"
        );
    }

    #[test]
    fn a_frame_with_a_failed_tile_times_no_edit() {
        let mut clock = shown();
        clock.sent(1, "text");
        clock.landed(
            1,
            picture(Some((1, 1, false, 0)), Some((2, 2, false, 0)), false),
        );
        clock.painted(Some(2), true);
        assert_eq!(clock.pending(), [1], "a failed frame shows nothing");
        clock.painted(Some(2), false);
        assert!(clock.pending().is_empty(), "the whole frame shows it");
    }

    #[test]
    fn a_recovery_point_between_edit_and_tile_still_pairs_them() {
        let mut clock = shown();
        clock.sent(1, "text");
        clock.landed(
            1,
            picture(Some((7, 2, false, 0)), Some((8, 3, false, 0)), false),
        );
        // The point's repaint stales the screen; older wholes show.
        clock.drawn(2);
        assert_eq!(clock.pending(), [1], "a screen from before the edit");
        clock.drawn(4);
        assert!(
            clock.pending().is_empty(),
            "the screen after the point shows it"
        );
        // A key that changed nothing is not timed by it.
        clock.sent(2, "key");
        clock.landed(
            2,
            picture(Some((8, 4, false, 0)), Some((9, 4, false, 0)), false),
        );
        clock.drawn(5);
        assert!(clock.pending().is_empty());
    }

    #[test]
    fn a_key_the_kernel_was_blind_to_shows_on_the_repaint() {
        let mut clock = shown();
        // An EMPTY invalidation left nothing painted to invalidate.
        clock.sent(1, "text");
        clock.landed(
            1,
            picture(Some((3, 6, true, 0)), Some((4, 6, false, 0)), false),
        );
        assert_eq!(
            clock.pending(),
            [1],
            "it waits, not dropped as changing nothing"
        );
        clock.drawn(5);
        assert_eq!(clock.pending(), [1], "a screen from before the EMPTY");
        clock.drawn(6);
        assert!(clock.pending().is_empty(), "the repainted screen shows it");
    }

    #[test]
    fn a_deck_still_opening_does_not_stop_the_keys_being_timed() {
        let mut clock = shown();
        // Tab picks a box; it changes no tile.
        clock.sent(1, "key");
        clock.landed(1, Ok(None));
        clock.sent(2, "text");
        clock.landed(2, Ok(Some(10)));
        // Another deck's import repaints this slide meanwhile.
        clock.drawn(9);
        clock.sent(3, "text");
        clock.landed(3, Ok(Some(21)));
        assert_eq!(clock.pending(), [2, 3]);
        clock.drawn(19);
        assert_eq!(clock.pending(), [3], "each key has its own screen");
        clock.drawn(21);
        assert!(clock.pending().is_empty());
    }

    #[test]
    fn a_hidden_view_never_draws_its_edits() {
        let mut clock = shown();
        clock.sent(1, "text");
        clock.landed(1, Ok(Some(3)));
        clock.sent(2, "text");
        clock.hidden();
        assert!(clock.pending().is_empty(), "left behind, not timed later");
        clock.landed(2, Ok(Some(4)));
        clock.sent(3, "text");
        clock.showing();
        clock.drawn(9);
        assert!(!clock.waiting(), "edits made while hidden are not timed");
    }

    #[test]
    fn failed_and_unread_edits_never_draw() {
        let mut clock = shown();
        clock.sent(1, "text");
        clock.landed(
            1,
            picture(Some((1, 1, false, 0)), Some((2, 2, false, 0)), true),
        );
        clock.sent(2, "text");
        clock.landed(2, picture(None, Some((2, 2, false, 0)), false));
        assert!(!clock.waiting());
    }
}
