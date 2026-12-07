//! Frozen or split panes; split ones scroll apart (TABLE-02).

/// A split: first panes' pixel size and tile-twips scroll.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Split {
    pub size: (f32, f32),
    pub first: (i32, i32),
    /// Per axis, whether the first pane was last clicked.
    pub active: (bool, bool),
}

/// One axis: the panes' extents and starts, in twips.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Axis {
    pub frozen: i32,
    pub first: i32,
    pub second: i32,
    /// The view's length.
    pub view: i32,
    /// A point in both panes shows in the first.
    pub first_active: bool,
    /// A plain split: a span shows whole in one pane.
    pub split: bool,
}

impl Axis {
    /// Whether a document span intersects a visible pane.
    pub fn visible(self, start: i32, length: i32, view: i32) -> bool {
        if length < 0 || view <= 0 {
            return false;
        }
        let (start, end) = (
            i64::from(start),
            i64::from(start) + i64::from(length.max(1)),
        );
        let (frozen, first, second, view) = (
            i64::from(self.frozen),
            i64::from(self.first),
            i64::from(self.second),
            i64::from(view),
        );
        (frozen > 0 && start < first + frozen.min(view) && end > first)
            || (frozen < view && start < second + view - frozen && end > second)
    }

    /// Where document `doc` shows, in twips from the view's start.
    pub fn show(self, doc: i32) -> i32 {
        let held = doc >= self.first && doc < self.first + self.frozen;
        let seen = doc >= self.second && doc < self.second + self.view - self.frozen;
        if held && (self.first_active || !seen) {
            doc - self.first
        } else if doc >= self.second {
            doc - self.second + self.frozen
        } else {
            (doc - self.first).clamp(0, self.frozen)
        }
    }

    /// The document point under view twips `at`.
    pub fn doc(self, at: i32) -> i32 {
        if at < self.frozen {
            at + self.first
        } else {
            at - self.frozen + self.second
        }
    }

    /// Whether a document span shows whole in one pane.
    pub fn holds(self, start: i32, length: i32) -> bool {
        self.panes(self.view)
            .into_iter()
            .any(|(from, to, _)| start >= from && start + length <= to)
    }

    /// A span's view start and end; split, in one pane.
    pub fn span(self, start: i32, length: i32) -> (i32, i32) {
        let from = self.show(start);
        if !self.split {
            return (from, self.show(start + length));
        }
        let end = if from < self.frozen {
            self.frozen
        } else {
            self.view.max(from)
        };
        (from, (from + length).min(end))
    }

    /// Each pane: document start and end, and its view start.
    pub fn panes(self, length: i32) -> Vec<(i32, i32, i32)> {
        let mut panes = Vec::with_capacity(2);
        if self.frozen > 0 {
            panes.push((self.first, self.first + self.frozen, 0));
        }
        panes.push((
            self.second,
            self.second + (length - self.frozen).max(0),
            self.frozen,
        ));
        panes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_spans_do_not_become_edge_anchors() {
        let axis = Axis {
            frozen: 0,
            first: 0,
            second: 4000,
            view: 2000,
            first_active: false,
            split: false,
        };
        for (start, length, visible) in [
            (317, 0, false),
            (4000, 0, true),
            (6999, 0, true),
            (7000, 0, false),
            (3990, 20, true),
            (500, 100, false),
            (-10, 5, false),
            (-10, 20, false),
        ] {
            assert_eq!(
                axis.visible(start, length, 3000),
                visible,
                "{start}, {length}"
            );
        }
    }

    #[test]
    fn frozen_spans_stay_visible_but_the_hidden_band_does_not() {
        let axis = Axis {
            frozen: 300,
            first: 0,
            second: 1300,
            view: 2000,
            first_active: false,
            split: false,
        };
        for (start, length, visible) in [
            (100, 0, true),
            (400, 20, false),
            (1290, 20, true),
            (1300, 0, true),
            (299, 10, true),
            (3000, 0, false),
        ] {
            assert_eq!(
                axis.visible(start, length, 2000),
                visible,
                "{start}, {length}"
            );
        }
        let axis = Axis {
            frozen: 1000,
            first: 0,
            second: 1500,
            view: 2000,
            first_active: false,
            split: false,
        };
        assert!(axis.visible(200, 20, 500));
        assert!(!axis.visible(600, 20, 500));
        assert!(!axis.visible(1600, 20, 500));
        assert!(!axis.visible(0, 1, 0));
    }

    #[test]
    fn the_frozen_part_stays_and_the_rest_scrolls() {
        let axis = Axis {
            frozen: 300,
            first: 0,
            second: 1300,
            view: 2000,
            first_active: false,
            split: false,
        };
        assert_eq!(axis.show(100), 100, "frozen rows stay");
        assert_eq!(axis.show(1500), 500, "the rest moves by the scroll");
        assert_eq!(axis.show(800), 300, "the hidden band folds to the line");
        assert_eq!(axis.doc(100), 100);
        assert_eq!(axis.doc(500), 1500);
        assert_eq!(axis.panes(2000), [(0, 300, 0), (1300, 3000, 300)]);
    }

    #[test]
    fn without_a_freeze_one_pane_scrolls() {
        let axis = Axis {
            frozen: 0,
            first: 0,
            second: 400,
            view: 2000,
            first_active: false,
            split: false,
        };
        assert_eq!(axis.show(1000), 600);
        assert_eq!(axis.doc(600), 1000);
        assert_eq!(axis.panes(2000), [(400, 2400, 0)]);
    }

    #[test]
    fn a_split_first_pane_scrolls_apart() {
        let axis = Axis {
            frozen: 1000,
            first: 5000,
            second: 0,
            view: 3000,
            first_active: false,
            split: true,
        };
        assert_eq!(axis.panes(3000), vec![(5000, 6000, 0), (0, 2000, 1000)]);
        assert_eq!(
            (axis.doc(10), axis.doc(1500)),
            (5010, 500),
            "each pane maps its own"
        );
        assert_eq!(
            (axis.show(5500), axis.show(500)),
            (500, 1500),
            "each point shows in the pane that holds it"
        );
        assert!(
            axis.visible(5900, 50, 3000) && axis.visible(0, 50, 3000),
            "both panes show their spans"
        );
        let both = Axis {
            frozen: 1000,
            first: 0,
            second: 200,
            view: 3000,
            first_active: true,
            split: true,
        };
        assert_eq!(
            both.show(500),
            500,
            "a point in both shows in the active first pane"
        );
        assert_eq!(
            Axis {
                first_active: false,
                ..both
            }
            .show(500),
            1300,
            "else in the second"
        );
        assert_eq!(
            both.span(800, 400),
            (800, 1000),
            "a span ending past the line stays in its pane"
        );
        assert!(
            both.holds(0, 900) && !both.holds(2100, 400) && both.holds(1300, 400),
            "held whole in one pane or not"
        );
    }
}
