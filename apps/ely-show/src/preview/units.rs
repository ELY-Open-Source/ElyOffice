//! A staggered text's units, cut out of its one picture.

use std::sync::Arc;

use ely_lok::show::Cell;

use super::timeline::{Look, Place, Run, staggered, unit_look};

/// One unit: where its letters lie, and what it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Unit {
    /// x, y, width, height, as shares of the slide.
    own: Place,
    /// left, top, right, bottom, as shares of the slide.
    area: Place,
}

/// A part of an object's picture with one look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub look: Look,
    /// What it scales about and flies by.
    pub own: Place,
    pub area: Place,
}

/// The whole slide, as an area.
pub const ALL: Place = (0.0, 0.0, 1.0, 1.0);

/// Whether `a`'s middle lies beside `b`.
fn level(a: &Unit, b: &Unit) -> bool {
    let middle = a.own.1 + a.own.3 / 2.0;
    (b.own.1..b.own.1 + b.own.3).contains(&middle)
}

/// Cuts halfway between neighbours, outward to the slide's edges.
fn cut(cells: &[Cell], slide: (f32, f32)) -> Option<Vec<Unit>> {
    let mut units: Vec<Unit> = (cells.iter())
        .map(|(x, y, w, h)| Unit {
            own: (
                *x as f32 / slide.0,
                *y as f32 / slide.1,
                *w as f32 / slide.0,
                *h as f32 / slide.1,
            ),
            area: ALL,
        })
        .collect();
    let mut rows: Vec<&mut [Unit]> = units
        .chunk_by_mut(|a, b| b.own.0 > a.own.0 && (level(a, b) || level(b, a)))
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
            let right = (row.get(i + 1)).map_or(1.0, |next| (own.0 + own.2 + next.own.0) / 2.0);
            row[i].area = (left, top, right, bottom);
            left = right;
        }
        top = bottom;
    }
    Some(units)
}

/// How a staggered object looks at `t`, if any.
pub fn pieces(
    (runs, hash, visible): (&[Run], &str, bool),
    slide: (f32, f32),
    t: f64,
    whole: Place,
) -> Option<Vec<Piece>> {
    let cells: &Arc<[Cell]> = staggered(runs, hash, t)?;
    let mut pieces: Vec<Piece> = Vec::new();
    for (at, unit) in cut(cells, slide)?.into_iter().enumerate() {
        let look = unit_look((runs, hash, visible), (cells, at), t, (whole, unit.own));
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
    use super::super::timeline::{length, schedule};
    use super::*;
    use ely_lok::show::Effect;

    const SLIDE: (f32, f32) = (1000.0, 1000.0);

    /// Two rows: three letters, then one.
    fn cells() -> Arc<[Cell]> {
        Arc::new([
            (100, 100, 100, 100),
            (200, 100, 100, 100),
            (320, 100, 80, 100),
            (100, 220, 100, 100),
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
            units: 4,
            cells: cells(),
        }
    }

    fn at(list: &[Effect], visible: bool, t: f64) -> Option<Vec<Piece>> {
        pieces(
            (&schedule(list), "one", visible),
            SLIDE,
            t,
            (0.1, 0.1, 0.3, 0.22),
        )
    }

    fn near(a: Place, b: Place) -> bool {
        [a.0 - b.0, a.1 - b.1, a.2 - b.2, a.3 - b.3]
            .iter()
            .all(|off| off.abs() < 1e-5)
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
        let columns = [(100, 500, 100, 100), (600, 100, 100, 100)];
        assert_eq!(cut(&columns, SLIDE), None, "a second column");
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
