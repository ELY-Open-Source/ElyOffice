//! A staggered text's units, cut out of its one picture.

use ely_lok::show::Cell;

use super::timeline::{Look, Place, Run, Target, object_look, share, shows, staggered, unit_look};

/// One unit: where its letters lie, and what it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Unit {
    /// Its place in the list.
    turn: usize,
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
    let mut units: Vec<Unit> = (cells.iter().enumerate())
        .filter(|(_, cell)| shows(cell))
        .map(|(turn, cell)| Unit {
            turn,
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
        // Whole numbers: shares of the slide would round.
        let end = |row: &[Unit]| row.iter().map(|u| u.cell.1 + u.cell.3).max();
        let start = |row: &[Unit]| row.iter().map(|u| u.cell.1).min();
        let bottom = match rows.get(at + 1) {
            // Touching rows have no cut between them.
            Some(next) if start(next) <= end(rows[at]) => return None,
            Some(next) => {
                let (end, start) = (end(rows[at])?, start(next)?);
                (end + start) as f32 / 2.0 / slide.1
            }
            None => 1.0,
        };
        let row = &mut *rows[at];
        let mut left = 0.0;
        for i in 0..row.len() {
            let own = row[i].own;
            let right = match row.get(i + 1) {
                Some(next) if next.cell.0 <= row[i].cell.0 => return None,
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
    let run = staggered(runs, target.hash, t)?;
    let units: Vec<(Unit, Look)> = (cut(&run.cells, slide)?.into_iter())
        .map(|unit| {
            let look = unit_look(runs, target, t, (run, unit.turn, unit.own));
            (unit, look)
        })
        .collect();
    // Played out it cuts on only where units differ.
    if !run.under_way(t) {
        let whole = object_look(runs, target, t).visible;
        if units.iter().all(|(_, look)| look.visible == whole) {
            return None;
        }
    }
    let mut pieces: Vec<Piece> = Vec::new();
    for (unit, look) in units {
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
    use super::super::timeline::{
        centre, length, previewed, schedule, seconds, starts_shown, tests::near,
    };
    use super::*;
    use std::sync::Arc;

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
            path: String::new(),
            repeat,
            interval: 0.5,
            background: false,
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
        // Letters, words, paragraphs.
        for by in [2, 1, 0] {
            let list = [Effect {
                by,
                ..effect("ooo-entrance-fade-in", Some(1.0))
            }];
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
    }

    /// Of two that stagger, the finer one cuts.
    #[test]
    fn words_go_whole_while_letters_have_their_turns() {
        let words = Effect {
            start: "with".into(),
            duration: 1.25,
            interval: 1.0,
            by: 1,
            units: 2,
            cells: Arc::new([(100, 100, 300, 100, 0, 0), (100, 220, 100, 100, 0, 1)]),
            ..effect("ooo-exit-fade-out", Some(1.0))
        };
        let letters = Effect {
            start: "with".into(),
            ..effect("ooo-entrance-appear", Some(1.0))
        };
        for list in [
            [letters.clone(), words.clone()],
            [words.clone(), letters.clone()],
        ] {
            let fades = |t| -> Vec<bool> {
                (at(&list, false, t).expect("under way").iter())
                    .map(|piece| piece.look.opacity < 1.0)
                    .collect()
            };
            assert_eq!(
                fades(0.75),
                [false],
                "one letter is there, no word goes yet"
            );
            assert_eq!(fades(1.75), [true; 3], "all words go at once");
            assert_eq!(fades(2.5), [false; 0], "and are gone");
            assert_eq!(length(&schedule(&list)), 3.25, "still the words' full time");
        }
    }

    /// What letters walked stays as the whole still grows.
    #[test]
    fn letters_do_not_jump_as_their_path_ends() {
        let grow = Effect {
            duration: 6.0,
            interval: 0.0,
            units: 0,
            cells: Arc::default(),
            ..effect("ooo-emphasis-grow-and-shrink", Some(1.0))
        };
        let path = Effect {
            start: "with".into(),
            path: "M 0 0 L 0.25 0".into(),
            ..effect("ooo-motionpath-right", Some(1.0))
        };
        // Letters that take their turns once the path is over.
        let next = Effect {
            start: "with".into(),
            delay: 3.0,
            ..effect("ooo-emphasis-blast", Some(1.0))
        };
        let middles: Vec<f32> = (cut(&cells(), SLIDE).expect("two rows").iter())
            .map(|unit| centre(unit.own).0)
            .collect();
        for list in [vec![grow.clone(), path.clone()], vec![grow, path, next]] {
            let places = |t| -> Vec<f32> {
                if let Some(seen) = at(&list, true, t) {
                    return (seen.iter())
                        .map(|piece| centre(piece.own).0 + piece.look.shift.0)
                        .collect();
                }
                let look = object_look(&schedule(&list), &target(true), t);
                let about = centre(target(true).own).0;
                (middles.iter())
                    .map(|x| about + (x - about) * look.scale.0 + look.shift.0)
                    .collect()
            };
            let mut before = places(0.1);
            for t in (11..590).map(|step| f64::from(step) / 100.0) {
                let now = places(t);
                assert_eq!(now.len(), middles.len());
                for (a, b) in before.iter().zip(&now) {
                    assert!((a - b).abs() < 0.01, "{before:?} to {now:?} at {t}");
                }
                before = now;
            }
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
        let letters = effect("ooo-emphasis-blast", Some(1.0));
        let grown = [letters.clone(), whole("ooo-emphasis-grow-and-shrink")];
        let seen = at(&grown, true, 1.0).expect("under way");
        assert_eq!(seen.len(), 4, "{seen:?}");
        for piece in seen {
            let ((x, y), shift) = (centre(piece.own), piece.look.shift);
            // The box's middle is 0.25, 0.21; half as far again.
            let want = ((x - 0.25) * 0.5, (y - 0.21) * 0.5);
            assert!((piece.look.scale.0 - 1.5).abs() < 1e-5, "{piece:?}");
            assert!((shift.0 - want.0).abs() < 1e-5, "{piece:?}");
            assert!((shift.1 - want.1).abs() < 1e-5, "{piece:?}");
        }
        let wiped = [letters, whole("ooo-exit-wipe")];
        for piece in at(&wiped, true, 1.0).expect("under way") {
            assert!(near(piece.look.clip, (0.25, 0.0, 1.0, 1.0)), "{piece:?}");
        }
    }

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
        let letters = effect("ooo-emphasis-blast", Some(1.0));
        let seen = at(&[letters, grow.clone(), grow], true, 1.0).expect("under way");
        assert_eq!(seen.len(), 4, "{seen:?}");
        for piece in seen {
            let ((x, y), shift) = (centre(piece.own), piece.look.shift);
            let want = ((x - 0.25) * 1.25, (y - 0.21) * 1.25);
            assert!((piece.look.scale.0 - 2.25).abs() < 1e-5, "{piece:?}");
            assert!((shift.0 - want.0).abs() < 1e-5, "{piece:?}, not {want:?}");
            assert!((shift.1 - want.1).abs() < 1e-5, "{piece:?}, not {want:?}");
        }
    }

    /// The box's edge stays while its line flies.
    #[test]
    fn a_wipe_of_the_box_does_not_fly_with_its_line() {
        let wipe = Effect {
            interval: 0.0,
            units: 0,
            cells: Arc::default(),
            direction: "from-left".into(),
            ..effect("ooo-entrance-wipe", Some(1.0))
        };
        let fly = Effect {
            hash: "one_0".into(),
            start: "with".into(),
            ..Effect {
                preset: "ooo-entrance-fly-in".into(),
                ..wipe.clone()
            }
        };
        let line = Target {
            hash: "one_0",
            visible: false,
            own: (0.6, 0.5, 0.2, 0.1),
            shape: (0.2, 0.4, 0.6, 0.2),
        };
        let look = object_look(&schedule(&[wipe, fly]), &line, 0.5);
        assert!((look.shift.0 + 0.4).abs() < 1e-5, "{look:?}");
        // 0.5 on the slide is 0.9 on the picture.
        assert!(near(look.clip, (0.0, 0.0, 0.9, 1.0)), "{look:?}");
    }

    /// The box's background comes; the line was there all along.
    #[test]
    fn a_background_leaves_the_lines_alone() {
        let back = |background| {
            [Effect {
                background,
                interval: 0.0,
                units: 0,
                cells: Arc::default(),
                ..effect("ooo-entrance-fade-in", Some(1.0))
            }]
        };
        let line = Target {
            hash: "one_0",
            ..target(true)
        };
        let half = |list: &[Effect], of: &Target| object_look(&schedule(list), of, 0.5).opacity;
        for (background, there, seen) in [(true, true, 1.0), (false, false, 0.5)] {
            let list = back(background);
            assert_eq!(starts_shown(&list, "one_0", true), there);
            assert_eq!(half(&list, &line), seen);
            assert_eq!(half(&list, &target(false)), 0.5, "the box itself");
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
            ..effect("ooo-emphasis-blast", Some(1.0))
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
    fn rows_are_cut_only_where_no_ink_is() {
        let rows = |second: i64| {
            [Effect {
                units: 2,
                // The second is indented.
                cells: Arc::new([(100, 100, 100, 60, 0, 0), (120, second, 100, 60, 1, 0)]),
                ..effect("ooo-entrance-appear", Some(1.0))
            }]
        };
        let near_by = rows(170);
        let count = |t| at(&near_by, false, t).expect("under way").len();
        assert_eq!([0.25, 0.75, 1.25].map(count), [0, 1, 2]);
        let first = at(&near_by, false, 0.75).expect("under way")[0].area;
        assert!(near(first, (0.0, 0.0, 1.0, 0.165)), "{first:?}");
        assert_eq!(at(&rows(150), false, 0.75), None, "they overlap: whole");
        for (first, height) in [(1000, 1000), (4001, 1003), (7333, 1111)] {
            let cuts = |gap: i64| {
                let below = first + height + gap;
                let cells = [
                    (100, first, 100, height, 0, 0),
                    (100, below, 100, 900, 1, 0),
                ];
                cut(&cells, (28000.0, 15750.0)).is_some()
            };
            assert_eq!([-1, 0, 1].map(cuts), [false, false, true], "{first}");
        }
    }

    /// Played whole, a stagger goes when its first unit would.
    #[test]
    fn what_plays_whole_starts_with_its_first_unit() {
        let whole = |preset, repeat| Effect {
            interval: 1.0,
            duration: 0.25,
            units: 2,
            cells: Arc::default(),
            ..effect(preset, repeat)
        };
        let seen = |list: &[Effect], there, t| object_look(&schedule(list), &target(there), t);
        let out = [whole("ooo-exit-fade-out", Some(2.0))];
        assert_eq!(seen(&out, true, 0.75), Look::SHOWN, "not yet");
        assert!((seen(&out, true, 1.125).opacity - 0.5).abs() < 0.01);
        assert!(!seen(&out, true, 1.5).visible, "gone in a quarter second");
        assert_eq!(seen(&out, true, 3.0), Look::SHOWN, "the second round");
        assert_eq!(length(&schedule(&out)), 4.5);
        let come = [whole("ooo-entrance-fade-in", Some(1.0))];
        assert!(!seen(&come, false, 0.75).visible);
        assert!((seen(&come, false, 1.125).opacity - 0.5).abs() < 0.01);
        assert_eq!(seen(&come, false, 1.5), Look::SHOWN);
        // Text without a unit does not wait.
        let empty = Effect {
            units: 0,
            ..come[0].clone()
        };
        assert!((seen(&[empty], false, 0.125).opacity - 0.5).abs() < 0.01);
    }

    /// Of two effects, each unit's own last turn counts.
    #[test]
    fn a_unit_is_there_from_its_own_moment_on() {
        #[derive(Clone, Copy, Debug, PartialEq)]
        enum Plays {
            Plain,
            Whole,
            Cut,
        }
        let make = |class: &str, plays, delay| Effect {
            start: "with".into(),
            duration: 0.25,
            delay,
            interval: if plays == Plays::Plain { 0.0 } else { 1.0 },
            units: if plays == Plays::Plain { 0 } else { 4 },
            cells: if plays == Plays::Cut {
                cells()
            } else {
                Arc::default()
            },
            ..effect(class, Some(1.0))
        };
        let (come, go) = ("ooo-entrance-fade-in", "ooo-exit-fade-out");
        let ways = [Plays::Plain, Plays::Whole, Plays::Cut];
        let spots = [(0.15, 0.15), (0.25, 0.15), (0.36, 0.15), (0.15, 0.27)];
        let mut looked = 0;
        for classes in [[come, go], [go, come], [come, come], [go, go]] {
            for (a, b) in ways.iter().flat_map(|a| ways.map(|b| (*a, b))) {
                for delays in (0..12).flat_map(|n| {
                    let late = 0.1 + 0.45 * f64::from(n);
                    [[0.0, late], [late, 0.0]]
                }) {
                    let plays = [a, b];
                    let list = [0, 1].map(|i| make(classes[i], plays[i], delays[i]));
                    let (runs, there) = (schedule(&list), classes[0] == go);
                    let cuts = |i: usize| {
                        let other = 1 - i;
                        plays[i] == Plays::Cut
                            && (plays[other] != Plays::Cut
                                || runs[i].begin < runs[other].begin
                                || runs[other].end <= runs[i].begin)
                    };
                    let moment = |i: usize, unit: usize| {
                        let lag = match plays[i] {
                            Plays::Plain => 0.0,
                            _ if cuts(i) => 1.0 + unit as f64,
                            _ => 1.0,
                        };
                        delays[i] + lag + if classes[i] == go { 0.25 } else { 0.0 }
                    };
                    for t in (0..105).map(|step| f64::from(step) * 0.1 + 0.03) {
                        let seen = pieces(&runs, &target(there), SLIDE, t);
                        let whole = object_look(&runs, &target(there), t).visible;
                        for (unit, (x, y)) in spots.into_iter().enumerate() {
                            let shown = (seen.as_ref()).map_or(whole, |seen| {
                                seen.iter().any(|p| {
                                    (p.area.0..p.area.2).contains(&x)
                                        && (p.area.1..p.area.3).contains(&y)
                                })
                            });
                            let want = ([0, 1].into_iter())
                                .filter(|i| moment(*i, unit) <= t)
                                .max_by(|a, b| moment(*a, unit).total_cmp(&moment(*b, unit)))
                                .map_or(there, |i| classes[i] == come);
                            assert_eq!(
                                shown, want,
                                "{classes:?} {plays:?} {delays:?}: unit {unit} at {t}"
                            );
                            looked += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(looked, 4 * 9 * 24 * 105 * 4);
    }

    /// Before its first unit's turn an entrance hides nothing.
    #[test]
    fn what_fades_out_fades_on_while_an_entrance_waits() {
        let away = Effect {
            start: "with".into(),
            duration: 0.5,
            interval: 0.0,
            units: 0,
            cells: Arc::default(),
            ..effect("ooo-exit-fade-out", Some(1.0))
        };
        for cells in [Arc::default(), cells()] {
            let come = Effect {
                start: "with".into(),
                duration: 0.25,
                delay: 0.25,
                interval: 1.0,
                cells,
                ..effect("ooo-entrance-fade-in", Some(1.0))
            };
            let list = [away.clone(), come];
            let first = |t| match at(&list, true, t) {
                Some(seen) => seen.first().map_or(Look::HIDDEN, |piece| piece.look),
                None => object_look(&schedule(&list), &target(true), t),
            };
            assert!((first(0.375).opacity - 0.156).abs() < 0.01, "still fading");
            assert!(!first(1.0).visible, "between the two");
            assert!((first(1.375).opacity - 0.5).abs() < 0.01, "and back");
            assert!(first(9.0).visible);
        }
    }

    /// The very moment it starts nothing shows in full.
    #[test]
    fn an_entrance_does_not_flash_as_it_starts() {
        for cells in [Arc::default(), cells()] {
            for late in (0..60).map(|n| f64::from(n) * 0.05) {
                let come = Effect {
                    start: "with".into(),
                    delay: late,
                    interval: 1.0,
                    cells: Arc::clone(&cells),
                    ..effect("ooo-entrance-fade-in", Some(1.0))
                };
                let list = [come];
                let looks = match at(&list, false, late + 1.0) {
                    Some(seen) => seen.iter().map(|piece| piece.look).collect(),
                    None => vec![object_look(&schedule(&list), &target(false), late + 1.0)],
                };
                assert!(looks.iter().all(|look| look.opacity < 0.01), "at {late}");
            }
        }
    }

    /// Nor does either as a later round starts.
    #[test]
    fn each_round_starts_as_the_first_did() {
        for (preset, there, want) in [
            ("ooo-entrance-fade-in", false, 0.0),
            ("ooo-exit-fade-out", true, 1.0),
        ] {
            for (duration, times) in [0.1, 0.3, 0.7]
                .into_iter()
                .flat_map(|duration| (2..=5).map(move |times| (duration, times)))
            {
                for cells in [Arc::default(), cells()] {
                    let units = cells.len() as u32;
                    let one = Effect {
                        duration,
                        units,
                        cells: Arc::clone(&cells),
                        ..effect(preset, Some(f64::from(times)))
                    };
                    let (list, wait) = ([one], if units > 0 { 0.5 } else { 0.0 });
                    for round in 0..times {
                        let t = f64::from(round) * (duration + 0.5 * f64::from(units)) + wait;
                        let looks: Vec<Look> = match at(&list, there, t) {
                            Some(seen) => seen.iter().map(|piece| piece.look).collect(),
                            None => vec![object_look(&schedule(&list), &target(there), t)],
                        };
                        assert!(!looks.is_empty(), "{preset} {duration}: none at {t}");
                        for look in looks {
                            assert!(look.visible, "{preset} {duration} at {t}");
                            let off = (look.opacity - want).abs();
                            assert!(off < 0.01, "{preset} {duration} at {t}: {look:?}");
                        }
                    }
                }
            }
        }
    }

    /// Only whole rounds play; what follows waits for the count.
    #[test]
    fn a_part_of_a_round_does_not_play() {
        for (times, half, rest, next) in [
            (0.0, 0.5, 1.0, 0.0),
            (0.5, 0.5, 1.0, 0.5),
            (1.5, 0.5, 1.0, 1.5),
            (2.5, 1.5, 2.0, 2.5),
        ] {
            for (preset, there) in [("ooo-entrance-fade-in", false), ("ooo-exit-fade-out", true)] {
                let one = Effect {
                    interval: 0.0,
                    units: 0,
                    cells: Arc::default(),
                    ..effect(preset, Some(times))
                };
                let runs = schedule(&[one.clone(), one]);
                assert_eq!(seconds(runs[1].begin), next, "{times} times");
                assert_eq!(length(&runs[..1]), next.max(rest), "{times} times");
                let look = |t| object_look(&runs[..1], &target(there), t);
                assert!((look(half).opacity - 0.5).abs() < 0.01, "{times} times");
                for late in [0.0, 0.25, 0.5, 9.0] {
                    let look = look(rest + late);
                    assert_eq!((look.visible, look.opacity), (!there, 1.0), "{times} times");
                }
            }
        }
        // Its rounds over, it leaves the cutting to the next.
        let words = Effect {
            start: "with".into(),
            delay: 3.5,
            by: 1,
            ..effect("ooo-exit-fade-out", Some(1.0))
        };
        let runs = schedule(&[effect("ooo-entrance-fade-in", Some(1.5)), words]);
        let cuts = |t| staggered(&runs, "one", t).map(|run| run.class.as_str());
        assert_eq!([3.2, 3.6].map(cuts), [Some("entrance"), Some("exit")]);
    }

    /// The very same shows, whenever the click came.
    #[test]
    fn a_show_plays_as_its_preview_does() {
        let come = Effect {
            start: "with".into(),
            duration: 0.25,
            units: 2,
            cells: cells().iter().copied().take(2).collect(),
            ..effect("ooo-entrance-fade-in", Some(1.0))
        };
        let away = |duration| Effect {
            start: "with".into(),
            duration,
            interval: 0.0,
            units: 0,
            cells: Arc::default(),
            ..effect("ooo-exit-fade-out", Some(1.0))
        };
        let shown = |runs: &[Run], t| {
            let whole = object_look(runs, &target(false), t).visible;
            [0.15, 0.25].map(|x| {
                (pieces(runs, &target(false), SLIDE, t)).map_or(whole, |seen| {
                    seen.iter().any(|p| (p.area.0..p.area.2).contains(&x))
                })
            })
        };
        // An exit ends as the first or second letter comes.
        for duration in [0.5, 1.0] {
            for list in [
                [come.clone(), away(duration)],
                [away(duration), come.clone()],
            ] {
                let preview = schedule(&list);
                for by in [
                    0.1000008,
                    1.0 / 3.0,
                    0.7,
                    2.0 / 7.0,
                    5.0 / 3.0,
                    1234.5678906,
                ] {
                    let show: Vec<Run> =
                        (preview.iter().cloned().map(|run| run.later(by))).collect();
                    for t in (0..30).map(|step| f64::from(step) * 0.1 + 0.03) {
                        let (a, b) = (shown(&preview, t), shown(&show, by + t));
                        assert_eq!(a, b, "{duration} clicked at {by}: {t}");
                    }
                }
            }
        }
    }

    /// The letters are done long before the words are.
    #[test]
    fn what_went_does_not_come_back_by_itself() {
        let timed = |preset, by, units, (interval, duration, delay): (f64, f64, f64)| Effect {
            start: "with".into(),
            interval,
            duration,
            delay,
            by,
            units,
            cells: cells().iter().copied().take(units as usize).collect(),
            ..effect(preset, Some(1.0))
        };
        let come = |delay| timed("ooo-entrance-appear", 2, 4, (0.1, 0.2, delay));
        let words = timed("ooo-exit-fade-out", 1, 2, (1.0, 0.25, 0.0));
        let letters = timed("ooo-exit-fade-out", 2, 4, (0.5, 0.25, 0.0));
        let lines = timed("ooo-exit-fade-out", 0, 1, (3.0, 0.25, 0.0));
        for (name, list) in [
            ("the words leave", vec![come(0.0), words.clone()]),
            ("listed the other way", vec![words.clone(), come(0.0)]),
            ("both by letter", vec![come(0.0), letters.clone()]),
            ("three at once", vec![lines, words.clone(), come(0.0)]),
            ("the letters come later", vec![words, come(0.3)]),
            ("leaving letters first", vec![letters, come(0.3)]),
        ] {
            let runs = schedule(&list);
            let begins =
                |run: &Run, from, to| from < seconds(run.begin) && seconds(run.begin) <= to;
            let (mut before, mut gone, mut ends) = (-1.0, false, false);
            for step in 0..400 {
                let t = f64::from(step) / 100.0;
                let shown = match pieces(&runs, &target(false), SLIDE, t) {
                    Some(seen) => !seen.is_empty(),
                    None => object_look(&runs, &target(false), t).visible,
                };
                gone &= !(runs.iter()).any(|run| run.class == "entrance" && begins(run, before, t));
                assert!(!(gone && shown), "{name}: back at {t}");
                gone |= ends && !shown;
                (before, ends) = (t, shown);
            }
            assert!(gone, "{name}: it went");
        }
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
            assert_eq!(seconds(runs[1].begin), starts, "{repeat:?}");
            assert_eq!(length(&runs), starts + 1.0, "{repeat:?}");
        }
        // Not cut, it still takes as long.
        let one = Effect {
            cells: Arc::default(),
            ..effect("ooo-entrance-fade-in", Some(1.0))
        };
        assert_eq!(seconds(schedule(&[one, next])[1].begin), 3.0);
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
