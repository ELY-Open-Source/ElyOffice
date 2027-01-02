//! The filters that open an object part by part.

use super::{
    presets::kind,
    timeline::{Place, Run, Target, opening, part_look},
    units::{ALL, Piece},
};

/// Bars over a slide's height; an object has its share.
const BARS: f32 = 64.0;
/// The steps of a stair, as the kernel has them.
const STAIR: usize = 11;
/// The kernel's wheels.
const BLADES: [usize; 5] = [1, 2, 3, 4, 8];

/// Whether `run` is one of these, drawn here or not.
pub fn named(run: &Run) -> bool {
    let all = ["split", "random-bars", "diagonal-squares", "wheel"];
    run.class == "entrance" && all.contains(&kind(&run.preset))
}

/// Whether `run` opens its object so.
pub fn opens(run: &Run) -> bool {
    named(run) && shown(kind(&run.preset), &run.direction, 0.0, ALL, (1.0, 1.0)).is_some()
}

/// The parts a filter shows of the layer at `t`.
pub fn pieces(runs: &[Run], target: &Target, slide: (f32, f32), t: f64) -> Option<Vec<Piece>> {
    let (run, p, at) = opening(runs, target, t)?;
    let parts = shown(kind(&run.preset), &run.direction, p as f32, at, slide)?;
    let piece = |part| Piece {
        look: part_look(runs, target, t, (run, part)),
        own: target.own,
        area: ALL,
    };
    Some(
        (parts
            .into_iter()
            .map(piece)
            .filter(|piece| piece.look.visible))
        .collect(),
    )
}

/// What a filter shows of `at`, if drawn here.
fn shown(kind: &str, direction: &str, p: f32, at: Place, page: (f32, f32)) -> Option<Vec<Place>> {
    let rows = |size: f32| (size * BARS).ceil().clamp(4.0, BARS) as usize;
    let parts = match kind {
        "split" => split(direction, p)?,
        "random-bars" => {
            let along = if direction == "horizontal" {
                at.2
            } else {
                at.3
            };
            bars(direction, p, rows(along).next_power_of_two())?
        }
        "diagonal-squares" => stair(direction, p)?,
        "wheel" => {
            let blades = (direction.parse().ok()).filter(|blades| BLADES.contains(blades))?;
            // More blades cut a row more often.
            let rows = rows(at.3) / if blades > 2 { 2 } else { 1 };
            wheel(blades, p, rows, (at.2 * page.0, at.3 * page.1))
        }
        _ => return None,
    };
    let place = |(l, t, r, b): Place| {
        let (x, y) = (|cut| at.0 + at.2 * cut, |cut| at.1 + at.3 * cut);
        (x(l), y(t), x(r), y(b))
    };
    Some(joined(parts).into_iter().map(place).collect())
}

/// Parts of one width that touch, as one: no seams.
fn joined(parts: Vec<Place>) -> Vec<Place> {
    let mut all: Vec<Place> = Vec::new();
    for part in parts {
        let above =
            (all.iter_mut()).find(|last| (last.0, last.2, last.3) == (part.0, part.2, part.1));
        match above {
            Some(last) => last.3 = part.3,
            None => all.push(part),
        }
    }
    all
}

/// Shares of an object: left, top, right, bottom.
fn split(direction: &str, p: f32) -> Option<Vec<Place>> {
    let half = p / 2.0;
    let (across, spans) = match direction.split_once('-')? {
        (along, "in") => (along, vec![(0.0, half), (1.0 - half, 1.0)]),
        (along, "out") => (along, vec![(0.5 - half, 0.5 + half)]),
        _ => return None,
    };
    let part: fn((f32, f32)) -> Place = match across {
        "vertical" => |(from, to)| (from, 0.0, to, 1.0),
        "horizontal" => |(from, to)| (0.0, from, 1.0, to),
        _ => return None,
    };
    Some(spans.into_iter().map(part).collect())
}

/// Bars in a fixed scatter; the kernel draws lots.
fn bars(direction: &str, p: f32, count: usize) -> Option<Vec<Place>> {
    // The kernel's word names what the bars stack along.
    let part: fn((f32, f32)) -> Place = match direction {
        "horizontal" => |(from, to)| (from, 0.0, to, 1.0),
        "vertical" => |(from, to)| (0.0, from, 1.0, to),
        _ => return None,
    };
    let mut there = vec![false; count];
    // An odd stride visits each of a power of two.
    (0..(p * count as f32) as usize).for_each(|n| there[(n * 37) % count] = true);
    let side = 1.0 / count as f32;
    let (mut at, mut parts) = (0, Vec::new());
    for run in there.chunk_by(|a, b| a == b) {
        let from = at as f32 * side;
        at += run.len();
        if run[0] {
            parts.push(part((from, at as f32 * side)));
        }
    }
    Some(parts)
}

/// A stair moving from one side toward top or bottom.
fn stair(direction: &str, p: f32) -> Option<Vec<Place>> {
    let (right, top) = match direction {
        "left-to-bottom" => (false, false),
        "left-to-top" => (false, true),
        "right-to-bottom" => (true, false),
        "right-to-top" => (true, true),
        _ => return None,
    };
    let side = 1.0 / STAIR as f32;
    let step = |step: usize| {
        let from = step as f32 * side;
        let far = (2.0 * p - from).min(1.0);
        let (left, right) = if right { (1.0 - far, 1.0) } else { (0.0, far) };
        let above = if top { 1.0 - from - side } else { from };
        (far > 0.0).then_some((left, above, right, above + side))
    };
    Some((0..STAIR).filter_map(step).collect())
}

/// Blades opening clockwise from the top, in `rows` bars.
fn wheel(blades: usize, p: f32, rows: usize, (w, h): (f32, f32)) -> Vec<Place> {
    use std::f32::consts::TAU;
    let blade = TAU / blades as f32;
    // Turned from the top, clockwise; `y` runs down.
    let open = |x: f32, y: f32| x.atan2(-y).rem_euclid(TAU) % blade < blade * p;
    let edges: Vec<f32> = (0..blades)
        .flat_map(|at| [at as f32 * blade, (at as f32 + p) * blade])
        .collect();
    let side = 1.0 / rows as f32;
    let mut parts = Vec::new();
    for row in 0..rows {
        let top = row as f32 * side;
        let y = (top + side / 2.0 - 0.5) * h;
        let mut cuts: Vec<f32> = (edges.iter())
            // Only an edge on this side meets the row.
            .filter(|turn| turn.cos() * -y > 0.0)
            .map(|turn| turn.tan() * -y / w.max(0.001) + 0.5)
            .filter(|cut| (0.0..1.0).contains(cut))
            .chain([0.0, 1.0])
            .collect();
        cuts.sort_by(f32::total_cmp);
        for pair in cuts.windows(2) {
            let (l, r) = (pair[0], pair[1]);
            if r > l && open(((l + r) / 2.0 - 0.5) * w, y) {
                parts.push((l, top, r, top + side));
            }
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ely_lok::show::Effect;

    use super::super::timeline::{
        Look, object_look, schedule, seconds,
        tests::{effect, near, target},
    };
    use super::{super::presets::look, *};

    const WHOLE: Place = (0.0, 0.0, 1.0, 1.0);
    const PAGE: (f32, f32) = (16.0, 9.0);

    fn area(parts: &[Place]) -> f32 {
        parts.iter().map(|(l, t, r, b)| (r - l) * (b - t)).sum()
    }

    fn holds((l, t, r, b): Place, (x, y): (f32, f32)) -> bool {
        l <= x && x < r && t <= y && y < b
    }

    const FILTERS: [(&str, &[&str]); 4] = [
        (
            "split",
            &[
                "vertical-out",
                "vertical-in",
                "horizontal-out",
                "horizontal-in",
            ],
        ),
        ("random-bars", &["vertical", "horizontal"]),
        (
            "diagonal-squares",
            &[
                "left-to-bottom",
                "left-to-top",
                "right-to-bottom",
                "right-to-top",
            ],
        ),
        ("wheel", &["1", "2", "3", "4", "8"]),
    ];

    /// Nothing at first, all at last, no spot twice.
    #[test]
    fn a_filter_goes_from_nothing_to_all() {
        for (kind, direction) in
            (FILTERS.iter()).flat_map(|(kind, all)| all.iter().map(move |d| (*kind, *d)))
        {
            let at = |p| shown(kind, direction, p, WHOLE, PAGE).expect("drawn");
            assert!(area(&at(0.0)) < 1e-4, "{kind} {direction}");
            assert!((area(&at(1.0)) - 1.0).abs() < 1e-3, "{kind} {direction}");
            let mut seen = 0.0;
            for step in 0..=20 {
                let parts = at(step as f32 / 20.0);
                assert!(area(&parts) >= seen - 1e-4, "{kind} {direction} goes back");
                seen = area(&parts);
                // A stair runs ahead; a wheel opens by angle.
                let even = match kind {
                    "diagonal-squares" => false,
                    "wheel" => step % 20 == 0,
                    _ => true,
                };
                if even {
                    let near = (seen - step as f32 / 20.0).abs();
                    assert!(near < 0.03, "{kind} {direction}: {seen} at {step}");
                }
                for spot in (0..900).map(|n| {
                    (
                        (n % 30) as f32 / 30.0 + 0.017,
                        (n / 30) as f32 / 30.0 + 0.017,
                    )
                }) {
                    let times = parts.iter().filter(|part| holds(**part, spot)).count();
                    assert!(
                        times < 2,
                        "{kind} {direction} at {step} shows {spot:?} twice"
                    );
                }
            }
        }
    }

    #[test]
    fn a_filter_comes_from_its_own_side() {
        let has = |kind, direction, p, spot| {
            let parts = shown(kind, direction, p, WHOLE, PAGE).expect("drawn");
            parts.iter().any(|part| holds(*part, spot))
        };
        assert!(has("split", "vertical-out", 0.2, (0.5, 0.05)));
        assert!(!has("split", "vertical-out", 0.2, (0.05, 0.5)));
        assert!(has("split", "horizontal-in", 0.2, (0.5, 0.05)));
        assert!(!has("split", "horizontal-in", 0.2, (0.05, 0.5)));
        assert!(has("diagonal-squares", "left-to-bottom", 0.3, (0.05, 0.05)));
        assert!(!has(
            "diagonal-squares",
            "left-to-bottom",
            0.3,
            (0.95, 0.95)
        ));
        assert!(has("diagonal-squares", "right-to-top", 0.3, (0.95, 0.95)));
        assert!(!has("diagonal-squares", "right-to-top", 0.3, (0.05, 0.05)));
        assert!(has("diagonal-squares", "left-to-top", 0.3, (0.05, 0.95)));
        assert!(!has("diagonal-squares", "left-to-top", 0.3, (0.05, 0.05)));
        // A quarter turn opens the upper right first.
        assert!(has("wheel", "1", 0.25, (0.75, 0.25)));
        assert!(!has("wheel", "1", 0.25, (0.25, 0.25)));
        assert!(!has("wheel", "1", 0.25, (0.75, 0.75)));
        assert!(has("wheel", "2", 0.25, (0.45, 0.95)));
        // The bars of `vertical` lie across, as the kernel's.
        let lying = shown("random-bars", "vertical", 0.5, WHOLE, PAGE).expect("drawn");
        assert!(lying.iter().all(|(l, _, r, _)| (*l, *r) == (0.0, 1.0)));
    }

    /// Each part is painted anew in every frame.
    #[test]
    fn a_filter_has_few_parts() {
        let parts =
            |kind, direction, p| shown(kind, direction, p, WHOLE, PAGE).expect("drawn").len();
        // Its rows are alike, so they are one.
        assert_eq!(parts("wheel", "1", 0.25), 1);
        for (kind, direction) in
            (FILTERS.iter()).flat_map(|(kind, all)| all.iter().map(move |d| (*kind, *d)))
        {
            for step in 0..=100 {
                let count = parts(kind, direction, step as f32 / 100.0);
                assert!(count <= 160, "{kind} {direction} at {step}: {count}");
            }
        }
    }

    /// Bars are as fine as the side they stack along.
    #[test]
    fn a_flat_object_has_fine_bars_across() {
        let flat = (0.0, 0.0, 1.0, 0.1);
        let first = |direction, p| {
            let parts = shown("random-bars", direction, p, flat, PAGE).expect("drawn");
            assert_eq!(parts.len(), 1, "{direction}");
            parts[0]
        };
        let (l, _, r, _) = first("horizontal", 1.0 / 64.0);
        assert!((r - l - 1.0 / 64.0).abs() < 1e-5);
        let (_, t, _, b) = first("vertical", 1.0 / 8.0);
        assert!((b - t - 0.1 / 8.0).abs() < 1e-5);
    }

    #[test]
    fn a_filter_stays_within_its_object() {
        let at = (0.2, 0.3, 0.4, 0.1);
        for (kind, direction) in [
            ("split", "vertical-out"),
            ("wheel", "1"),
            ("random-bars", "vertical"),
        ] {
            for (l, t, r, b) in shown(kind, direction, 0.6, at, PAGE).expect("drawn") {
                assert!(
                    l > 0.1999 && r < 0.6001 && t > 0.2999 && b < 0.4001,
                    "{kind}"
                );
            }
        }
    }

    #[test]
    fn a_word_not_known_is_not_drawn() {
        for (kind, direction) in [
            ("split", ""),
            ("split", "vertical"),
            ("random-bars", "across"),
            ("diagonal-squares", "left"),
            ("wheel", ""),
            ("wheel", "0"),
            ("wheel", "5"),
            ("wheel", "9"),
            ("dissolve-in", ""),
        ] {
            assert_eq!(
                shown(kind, direction, 0.5, WHOLE, PAGE),
                None,
                "{kind} {direction}"
            );
        }
    }

    /// Going out, no side goes first: the whole fades.
    #[test]
    fn a_stair_going_out_fades_whole_whatever_its_way() {
        for (_, ways) in FILTERS
            .iter()
            .filter(|(kind, _)| *kind == "diagonal-squares")
        {
            for way in *ways {
                let out = one("ooo-exit-diagonal-squares", way, 1.0, 0.0);
                let list = std::slice::from_ref(&out);
                assert_eq!(seen(list, "7", 0.5), None, "{way}");
                let look = object_look(&schedule(list), &target("7", true), 0.5);
                let want = Look {
                    opacity: 0.5,
                    ..Look::SHOWN
                };
                assert_eq!(look, want, "{way}");
            }
        }
    }

    fn one(preset: &str, direction: &str, duration: f64, delay: f64) -> Effect {
        Effect {
            hash: "7".into(),
            direction: direction.into(),
            ..effect(preset, "with", duration, delay)
        }
    }

    fn seen(list: &[Effect], hash: &str, t: f64) -> Option<Vec<Piece>> {
        pieces(&schedule(list), &target(hash, false), PAGE, t)
    }

    #[test]
    fn a_split_opens_its_object_from_the_middle() {
        let split = one("ooo-entrance-split", "vertical-out", 2.0, 1.0);
        let list = std::slice::from_ref(&split);
        assert_eq!(seen(list, "7", 0.5), None, "not yet");
        let open = seen(list, "7", 2.0).expect("halfway");
        assert_eq!(open.len(), 1);
        assert!(near(open[0].look.clip, (0.3, 0.3, 0.5, 0.4)), "{open:?}");
        assert_eq!(seen(list, "7", 3.0), None, "whole again");
        // What grows meanwhile takes the opening along.
        let grow = one("ooo-emphasis-grow-and-shrink", "", 2.0, 1.0);
        let both = seen(&[split, grow], "7", 2.0).expect("halfway");
        let want = Look {
            scale: (1.5, 1.5),
            ..open[0].look
        };
        assert_eq!(both[0].look, want);
    }

    /// Whenever the other comes, and in whichever order.
    #[test]
    fn a_filter_keeps_its_shape_only_alone_on_its_object() {
        let split = one("ooo-entrance-split", "vertical-out", 2.0, 0.0);
        let letters = |delay| Effect {
            interval: 0.5,
            by: 2,
            units: 2,
            cells: Arc::new([(1, 1, 1, 1, 0, 0), (3, 1, 1, 1, 0, 0)]),
            ..one("ooo-entrance-fade-in", "", 1.0, delay)
        };
        let wheel = one("ooo-entrance-wheel", "1", 2.0, 0.0);
        let on = |hash: &str| Effect {
            hash: hash.into(),
            ..wheel.clone()
        };
        let filled = Effect {
            cells: Arc::default(),
            ..letters(0.0)
        };
        let path = Effect {
            path: "M 0 0 L 0.4 0".into(),
            ..one("ooo-motionpath-right", "", 1.0, 0.0)
        };
        for (other, drawn) in [
            (wheel.clone(), false),
            // Nine blades are not drawn, yet a wheel.
            (one("ooo-entrance-wheel", "9", 2.0, 0.0), false),
            (letters(0.0), false),
            (filled.clone(), false),
            // Letters set, but none there: still a filter.
            (
                Effect {
                    interval: 0.5,
                    by: 2,
                    ..wheel.clone()
                },
                false,
            ),
            (one("ooo-entrance-wipe", "from-left", 2.0, 0.0), false),
            (one("ooo-exit-wipe", "to-left", 2.0, 0.0), false),
            (path, false),
            (on("7_1"), false),
            (on("8"), true),
            (Effect { units: 0, ..filled }, true),
            (one("ooo-emphasis-grow-and-shrink", "", 1.0, 0.0), true),
        ] {
            for (delay, start) in [-5.0, 0.0, 1.0, 9.0]
                .iter()
                .flat_map(|delay| ["with", "click"].map(|start| (*delay, start)))
            {
                let other = Effect {
                    delay,
                    start: start.into(),
                    ..other.clone()
                };
                for list in [[split.clone(), other.clone()], [other, split.clone()]] {
                    let runs = schedule(&list);
                    let run = (runs.iter().find(|run| kind(&run.preset) == "split")).expect("one");
                    let half = seconds(run.begin) + 1.0;
                    let open = opening(&runs, &target("7", false), half);
                    let open = open.map(|(run, ..)| kind(&run.preset));
                    assert_eq!(open, drawn.then_some("split"), "{list:?}");
                    if !drawn {
                        let faded = runs.iter().all(|run| run.fades || !opens(run));
                        assert!(faded, "both fade: {list:?}");
                        let look = look(run, 0.5, WHOLE, (0.0, 0.0));
                        assert_eq!((look.opacity, look.clip), (0.5, WHOLE), "{list:?}");
                    }
                }
            }
        }
        // One that staggers itself fades by its letters.
        let own = Effect {
            preset: "ooo-entrance-split".into(),
            direction: "vertical-out".into(),
            ..letters(0.0)
        };
        let filled = Effect {
            cells: Arc::default(),
            ..own.clone()
        };
        let bare = Effect {
            units: 0,
            ..filled.clone()
        };
        for (own, drawn) in [(own, false), (filled, false), (bare, true)] {
            assert_eq!(seen(&[own], "7", 0.75).is_some(), drawn);
        }
    }

    /// The box's opening stays put as a paragraph flies in.
    #[test]
    fn a_box_opens_where_it_is_as_its_line_moves() {
        let split = one("ooo-entrance-split", "vertical-out", 2.0, 0.0);
        let fly = Effect {
            hash: "7_1".into(),
            ..one("ooo-entrance-fly-in", "from-left", 2.0, 0.0)
        };
        let runs = schedule(&[split, fly]);
        let line = Target {
            shape: (0.1, 0.1, 0.8, 0.8),
            ..target("7_1", false)
        };
        let open = pieces(&runs, &line, PAGE, 1.0).expect("halfway");
        let Look { clip, shift, .. } = open[0].look;
        assert!(shift.0 < -0.2, "on its way: {shift:?}");
        let drawn = (clip.0 + shift.0, clip.2 + shift.0);
        assert!((drawn.0 - 0.3).abs() < 1e-4, "{drawn:?}");
        assert!((drawn.1 - 0.7).abs() < 1e-4, "{drawn:?}");
    }
}
