//! A staggered text's units, cut out of its one picture.

use std::sync::Arc;

use ely_lok::show::Cell;

use super::timeline::{Look, Place, Run, Target, share, shows, staggered, unit_look};

/// One unit: where its letters lie, and what it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Unit {
    cell: Cell,
    /// x, y, width, height, as shares of the slide.
    own: Place,
    /// left, top, right, bottom, as shares of the slide.
    area: Place,
}

/// A part of an object's picture with one look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub look: Look,
    /// What it scales about.
    pub own: Place,
    pub area: Place,
}

/// The whole slide, as an area.
pub const ALL: Place = (0.0, 0.0, 1.0, 1.0);

/// Cuts halfway between neighbours, outward to the slide's edges.
fn cut(cells: &[Cell], slide: (f32, f32)) -> Option<Vec<Unit>> {
    // An empty paragraph takes its turn, but shows nothing.
    let mut units: Vec<Unit> = (cells.iter())
        .filter(|cell| shows(cell))
        .map(|cell| Unit {
            cell: *cell,
            own: share(*cell, slide),
            area: ALL,
        })
        .collect();
    let mut rows: Vec<&mut [Unit]> = units
        .chunk_by_mut(|a, b| (a.cell.4, a.cell.5) == (b.cell.4, b.cell.5))
        .collect();
    let mut top = 0.0;
    for at in 0..rows.len() {
        let end = |row: &[Unit]| row.iter().map(|u| u.own.1 + u.own.3).fold(0.0, f32::max);
        let start = |row: &[Unit]| row.iter().map(|u| u.own.1).fold(1.0, f32::min);
        let bottom = match rows.get(at + 1) {
            // Columns go back up: no rows to cut.
            Some(next) if start(next) <= start(rows[at]) => return None,
            Some(next) => (end(rows[at]) + start(next)) / 2.0,
            None => 1.0,
        };
        if bottom <= top {
            return None;
        }
        let row = &mut *rows[at];
        let mut left = 0.0;
        for i in 0..row.len() {
            let own = row[i].own;
            let right = match row.get(i + 1) {
                Some(next) if next.own.0 <= own.0 => return None,
                Some(next) => (own.0 + own.2 + next.own.0) / 2.0,
                None => 1.0,
            };
            row[i].area = (left, top, right, bottom);
            left = right;
        }
        top = bottom;
    }
    Some(units)
}

/// How a staggered object looks at `t`, if any.
pub fn pieces(runs: &[Run], target: &Target, slide: (f32, f32), t: f64) -> Option<Vec<Piece>> {
    let cells: &Arc<[Cell]> = staggered(runs, target.hash, t)?;
    let mut pieces: Vec<Piece> = Vec::new();
    for unit in cut(cells, slide)? {
        let look = unit_look(runs, target, t, (&unit.cell, slide));
        if !look.visible {
            continue;
        }
        let area = unit.area;
        // Units at rest side by side are one picture.
        if let Some(last) = pieces.last_mut()
            && (last.look, look) == (Look::SHOWN, Look::SHOWN)
            && (last.area.1, last.area.2) == (area.1, area.0)
        {
            last.area.2 = area.2;
            continue;
        }
        pieces.push(Piece {
            look,
            own: unit.own,
            area,
        });
    }
    Some(pieces)
}

#[cfg(test)]
mod tests {
    use super::super::timeline::{centre, length, object_look, previewed, schedule, tests::near};
    use super::*;
    use ely_lok::show::Effect;

    const SLIDE: (f32, f32) = (1000.0, 1000.0);

    /// Two rows: three letters, then one.
    fn cells() -> Arc<[Cell]> {
        Arc::new([
            (100, 100, 100, 100, 0, 0),
            (200, 100, 100, 100, 0, 0),
            (320, 100, 80, 100, 0, 0),
            (100, 220, 100, 100, 0, 1),
        ])
    }

    fn effect(preset: &str, repeat: Option<f64>) -> Effect {
        Effect {
            preset: preset.into(),
            label: String::new(),
            class: preset.split('-').nth(1).expect("a class").into(),
            target: Some(0),
            hash: "one".into(),
            start: "after".into(),
            duration: 1.0,
            delay: 0.0,
            direction: String::new(),
            repeat,
            interval: 0.5,
            by: 2,
            units: 4,
            cells: cells(),
        }
    }

    fn at(list: &[Effect], visible: bool, t: f64) -> Option<Vec<Piece>> {
        pieces(&schedule(list), &target(visible), SLIDE, t)
    }

    fn target(visible: bool) -> Target<'static> {
        let at = (0.1, 0.1, 0.3, 0.22);
        Target {
            hash: "one",
            visible,
            own: at,
            shape: at,
        }
    }

    #[test]
    fn units_share_the_whole_picture_between_them() {
        let areas: Vec<Place> = (cut(&cells(), SLIDE).expect("two rows").iter())
            .map(|unit| unit.area)
            .collect();
        let want = [
            (0.0, 0.0, 0.2, 0.21),
            (0.2, 0.0, 0.31, 0.21),
            (0.31, 0.0, 1.0, 0.21),
            (0.0, 0.21, 1.0, 1.0),
        ];
        assert_eq!(areas.len(), want.len());
        for (area, want) in areas.into_iter().zip(want) {
            assert!(near(area, want), "{area:?} is not {want:?}");
        }
        let columns = [(100, 500, 100, 100, 0, 0), (600, 100, 100, 100, 0, 1)];
        assert_eq!(cut(&columns, SLIDE), None, "a second column");
        let back = [(600, 100, 100, 100, 0, 0), (100, 100, 100, 100, 0, 0)];
        assert_eq!(cut(&back, SLIDE), None, "right to left");
    }

    #[test]
    fn letters_come_one_after_another() {
        let list = [effect("ooo-entrance-fade-in", Some(1.0))];
        assert_eq!(at(&list, false, 0.4), Some(Vec::new()), "none yet");
        let seen = at(&list, false, 1.25).expect("under way");
        let fades: Vec<f32> = seen.iter().map(|piece| piece.look.opacity).collect();
        assert_eq!(fades.len(), 2, "the third starts at 1.5");
        assert!(fades[0] > fades[1] && fades[1] > 0.0, "{fades:?}");
        // The first two rest: one picture, up to the third.
        let seen = at(&list, false, 2.1).expect("under way");
        assert_eq!(seen[0].look, Look::SHOWN);
        assert!(near(seen[0].area, (0.0, 0.0, 0.31, 0.21)), "{seen:?}");
        assert_eq!(seen.len(), 3);
        assert_eq!(at(&list, false, 3.0), None, "whole again");
    }

    /// Letters blink while the words they make fade out.
    #[test]
    fn letters_and_words_each_keep_their_own_time() {
        let words = Effect {
            start: "with".into(),
            interval: 1.0,
            by: 1,
            units: 2,
            cells: Arc::new([(100, 100, 300, 100, 0, 0), (100, 220, 100, 100, 0, 1)]),
            ..effect("ooo-exit-fade-out", Some(1.0))
        };
        let letters = effect("ooo-emphasis-flash-bulb", Some(1.0));
        let with = |one: Effect| Effect {
            start: "with".into(),
            ..one
        };
        for list in [
            [letters.clone(), words.clone()],
            [with(words), with(letters)],
        ] {
            let faded = |t| -> Vec<bool> {
                (at(&list, true, t).expect("under way").iter())
                    .map(|piece| piece.look.opacity < 1.0)
                    .collect()
            };
            assert_eq!(faded(0.9), [false, false], "no word goes yet");
            assert_eq!(faded(1.5), [true, true, true, false], "the first word");
            assert_eq!(faded(2.5), [true], "it is gone, the second goes");
        }
    }

    /// The whole grows about its own middle, letters with it.
    #[test]
    fn a_whole_that_grows_or_wipes_takes_its_letters_along() {
        let whole = |preset: &str| Effect {
            start: "with".into(),
            duration: 2.0,
            interval: 0.0,
            units: 0,
            cells: Arc::default(),
            direction: "from-left".into(),
            ..effect(preset, Some(1.0))
        };
        let letters = effect("ooo-emphasis-flash-bulb", Some(1.0));
        let grown = [letters.clone(), whole("ooo-emphasis-grow-and-shrink")];
        let seen = at(&grown, true, 1.0).expect("under way");
        assert_eq!(seen.len(), 4, "{seen:?}");
        for piece in seen {
            let ((x, y), shift) = (centre(piece.own), piece.look.shift);
            // The box's middle is 0.25, 0.21; half as far again.
            let want = ((x - 0.25) * 0.5, (y - 0.21) * 0.5);
            assert!((piece.look.scale - 1.5).abs() < 1e-5, "{piece:?}");
            assert!((shift.0 - want.0).abs() < 1e-5, "{piece:?}");
            assert!((shift.1 - want.1).abs() < 1e-5, "{piece:?}");
        }
        let wiped = [letters, whole("ooo-exit-wipe")];
        for piece in at(&wiped, true, 1.0).expect("under way") {
            assert!(near(piece.look.clip, (0.25, 0.0, 1.0, 1.0)), "{piece:?}");
        }
    }

    /// Twice the whole, or each word and the whole.
    #[test]
    fn letters_keep_their_distance_under_two_that_grow() {
        let grow = Effect {
            start: "with".into(),
            duration: 2.0,
            interval: 0.0,
            by: 0,
            units: 0,
            cells: Arc::default(),
            ..effect("ooo-emphasis-grow-and-shrink", Some(1.0))
        };
        let words = Effect {
            by: 1,
            cells: Arc::new([(100, 100, 300, 100, 0, 0), (100, 220, 100, 100, 0, 1)]),
            ..grow.clone()
        };
        let letters = effect("ooo-emphasis-flash-bulb", Some(1.0));
        let middle = (0.25, 0.21);
        for (other, middles) in [
            (grow.clone(), [middle; 4]),
            (
                words,
                [(0.25, 0.15), (0.25, 0.15), (0.25, 0.15), (0.15, 0.27)],
            ),
        ] {
            let seen = at(&[letters.clone(), grow.clone(), other], true, 1.0).expect("under way");
            assert_eq!(seen.len(), 4, "{seen:?}");
            let grown = |at: f32, about: f32| about + (at - about) * 1.5;
            for (piece, inner) in seen.into_iter().zip(middles) {
                let ((x, y), shift) = (centre(piece.own), piece.look.shift);
                let want = (
                    grown(grown(x, inner.0), middle.0) - x,
                    grown(grown(y, inner.1), middle.1) - y,
                );
                assert!((piece.look.scale - 2.25).abs() < 1e-5, "{piece:?}");
                assert!((shift.0 - want.0).abs() < 1e-5, "{piece:?}, not {want:?}");
                assert!((shift.1 - want.1).abs() < 1e-5, "{piece:?}, not {want:?}");
            }
        }
    }

    /// Two empty paragraphs, then two letters a wide tab apart.
    #[test]
    fn letters_are_finer_than_more_paragraphs() {
        let paragraphs = Effect {
            by: 0,
            units: 3,
            cells: Arc::new([
                (0, 0, 0, 0, 0, 0),
                (0, 0, 0, 0, 1, 0),
                (100, 340, 800, 100, 2, 0),
            ]),
            ..effect("ooo-emphasis-flash-bulb", Some(1.0))
        };
        let letters = Effect {
            start: "with".into(),
            duration: 0.4,
            interval: 1.0,
            units: 2,
            cells: Arc::new([(100, 340, 100, 100, 2, 0), (800, 340, 100, 100, 2, 0)]),
            ..effect("ooo-exit-fade-out", Some(1.0))
        };
        let left = |list: &[Effect], t| at(list, true, t).expect("under way").len();
        let both = [paragraphs, letters];
        assert_eq!([0.9, 1.5, 2.3].map(|t| left(&both, t)), [1, 1, 1]);
        let seen = at(&both, true, 0.9).expect("under way");
        assert_eq!(seen[0].look, Look::SHOWN, "neither goes yet");
        assert!(at(&both, true, 1.5).expect("under way")[0].own.0 > 0.7);
    }

    #[test]
    fn a_preview_plays_one_round_of_what_never_stops() {
        let blink = Effect {
            interval: 0.0,
            by: 0,
            units: 0,
            cells: Arc::default(),
            ..effect("ooo-emphasis-blink", None)
        };
        let next = Effect {
            hash: "two".into(),
            duration: 5.0,
            ..blink.clone()
        };
        let list = [blink, next];
        assert!(schedule(&list)[0].under_way(3.2), "a show goes on");
        let runs = previewed(&list);
        assert!(runs[0].under_way(0.2) && !runs[0].under_way(3.2));
        assert_eq!(length(&runs), 6.0);
    }

    #[test]
    fn overlapping_rows_keep_their_own_turns() {
        let list = [Effect {
            units: 2,
            // The second is indented, beside the first's middle.
            cells: Arc::new([(100, 100, 100, 125, 0, 0), (120, 160, 100, 125, 1, 0)]),
            ..effect("ooo-entrance-appear", Some(1.0))
        }];
        let count = |t| at(&list, false, t).expect("under way").len();
        assert_eq!([0.25, 0.75, 1.25].map(count), [0, 1, 2]);
        let first = at(&list, false, 0.75).expect("under way")[0].area;
        assert!(near(first, (0.0, 0.0, 1.0, 0.1925)), "{first:?}");
    }

    /// A line apart plays the box's letters, then leaves.
    #[test]
    fn a_line_apart_comes_letter_by_letter_with_its_box() {
        let letters = effect("ooo-entrance-appear", Some(1.0));
        let away = Effect {
            hash: "one_0".into(),
            start: "click".into(),
            interval: 0.0,
            units: 0,
            cells: Arc::default(),
            ..effect("ooo-exit-fade-out", Some(1.0))
        };
        let line = Target {
            hash: "one_0",
            ..target(false)
        };
        let count = |list: &[Effect], t| pieces(&schedule(list), &line, SLIDE, t).map(|p| p.len());
        let list = [letters, away];
        assert_eq!(
            [0.25, 0.75, 2.25].map(|t| count(&list, t)),
            [Some(0), Some(1), Some(2)]
        );
        let left = |t| object_look(&schedule(&list), &line, t);
        assert_eq!(count(&list, 3.5), None, "whole by then");
        assert!((left(3.5).opacity - 0.5).abs() < 0.01);
        assert!(!left(4.5).visible);
    }

    /// A word taller than its line still moves inside.
    #[test]
    fn a_paragraph_that_grows_carries_words_that_fly() {
        let words = Effect {
            direction: "from-left".into(),
            by: 1,
            units: 1,
            cells: Arc::new([(340, 400, 220, 100, 0, 0)]),
            ..effect("ooo-entrance-fly-in", Some(1.0))
        };
        let grow = Effect {
            start: "with".into(),
            duration: 2.0,
            interval: 0.0,
            units: 0,
            cells: Arc::default(),
            ..effect("ooo-emphasis-grow-and-shrink", Some(1.0))
        };
        let ink = (0.34, 0.47, 0.32, 0.05);
        let line = Target {
            own: ink,
            shape: ink,
            ..target(false)
        };
        let seen = pieces(&schedule(&[words, grow]), &line, SLIDE, 1.0).expect("under way");
        let x = centre(seen[0].own).0 + seen[0].look.shift.0;
        assert!((x - 0.005).abs() < 1e-4, "{x}: {seen:?}");
    }

    /// Units that take no time, as the help tells it.
    #[test]
    fn the_last_unit_without_time_waits_for_the_last_round() {
        let list = |preset: &str, repeat| {
            [Effect {
                duration: 0.0,
                interval: 1.0,
                units: 2,
                cells: Arc::new([(100, 100, 100, 100, 0, 0), (200, 100, 100, 100, 0, 0)]),
                ..effect(preset, repeat)
            }]
        };
        let shown = |runs: &[Run], there, t| {
            let target = target(there);
            let Some(seen) = pieces(runs, &target, SLIDE, t) else {
                return [object_look(runs, &target, t).visible; 2];
            };
            [0.15, 0.25].map(|x| seen.iter().any(|p| (p.area.0..p.area.2).contains(&x)))
        };
        let (none, first, second, both) =
            ([false, false], [true, false], [false, true], [true, true]);
        for (preset, there, before, half, after) in [
            ("ooo-entrance-appear", false, none, first, both),
            ("ooo-exit-disappear", true, both, second, none),
        ] {
            let twice = schedule(&list(preset, Some(2.0)));
            assert_eq!(
                [0.5, 1.5, 2.5, 3.5, 4.5].map(|t| shown(&twice, there, t)),
                [before, half, before, half, after],
                "{preset} twice"
            );
            let endless = schedule(&list(preset, None));
            assert_eq!(
                [1.5, 2.5, 300.5, 301.5].map(|t| shown(&endless, there, t)),
                [half, before, before, half],
                "{preset} without end"
            );
            let once = previewed(&list(preset, None));
            assert_eq!(
                [0.5, 1.5, 2.5].map(|t| shown(&once, there, t)),
                [before, half, after],
                "{preset} in a preview"
            );
        }
    }

    #[test]
    fn an_empty_paragraph_takes_its_turn() {
        let list = [Effect {
            interval: 1.0,
            units: 3,
            cells: Arc::new([
                (100, 100, 100, 100, 0, 0),
                (0, 0, 0, 0, 1, 0),
                (100, 340, 100, 100, 2, 0),
            ]),
            ..effect("ooo-entrance-appear", Some(1.0))
        }];
        let count = |t| at(&list, false, t).expect("under way").len();
        assert_eq!([0.5, 1.5, 2.5, 3.5].map(count), [0, 1, 1, 2]);
    }

    #[test]
    fn letters_leave_one_after_another() {
        let list = [effect("ooo-exit-fade-out", Some(1.0))];
        assert_eq!(
            at(&list, true, 0.4).expect("under way").len(),
            2,
            "two rows"
        );
        let seen = at(&list, true, 1.75).expect("under way");
        assert_eq!(seen.len(), 3, "the first is gone: {seen:?}");
    }

    #[test]
    fn what_follows_waits_for_every_letter_and_repeat() {
        let next = Effect {
            hash: "two".into(),
            interval: 0.0,
            units: 0,
            cells: Arc::default(),
            ..effect("ooo-entrance-fade-in", Some(1.0))
        };
        for (repeat, starts) in [(Some(1.0), 3.0), (Some(2.0), 6.0), (None, 3.0)] {
            let list = [effect("ooo-entrance-fade-in", repeat), next.clone()];
            let runs = schedule(&list);
            assert_eq!(runs[1].begin, starts, "{repeat:?}");
            assert_eq!(length(&runs), starts + 1.0, "{repeat:?}");
        }
        // Not cut, it still takes as long.
        let one = Effect {
            cells: Arc::default(),
            ..effect("ooo-entrance-fade-in", Some(1.0))
        };
        assert_eq!(schedule(&[one, next])[1].begin, 3.0);
    }

    #[test]
    fn a_repeat_starts_over_and_an_endless_one_goes_on() {
        let twice = [effect("ooo-entrance-fade-in", Some(2.0))];
        assert_eq!(at(&twice, false, 3.4), Some(Vec::new()), "gone again");
        assert_eq!(at(&twice, false, 6.0), None);
        let endless = [effect("ooo-entrance-fade-in", None)];
        assert_eq!(at(&endless, false, 300.4), Some(Vec::new()));
        assert!(at(&endless, false, 301.25).expect("goes on").len() == 2);
    }
}
