//! What each of the kernel's presets does to an object.

use svgtypes::{PathParser, PathSegment};

use super::timeline::{Look, Place, Run, centre};

/// The ease the kernel's presets mostly use.
fn ease(p: f32) -> f32 {
    p * p * (3.0 - 2.0 * p)
}

/// Whether `direction` names `side`: from-left, to-bottom-left.
fn names(direction: &str, side: &str) -> bool {
    direction.split('-').any(|word| word == side)
}

/// How far `at` flies to leave; downward unless told.
fn away(direction: &str, (x, y, w, h): Place) -> (f32, f32) {
    let toward = |side| names(direction, side);
    let across = match (toward("left"), toward("right")) {
        (true, _) => -(x + w),
        (_, true) => 1.0 - x,
        _ => 0.0,
    };
    let down = match (toward("top"), toward("bottom")) {
        (true, _) => -(y + h),
        (_, true) => 1.0 - y,
        _ if across == 0.0 => 1.0 - y,
        _ => 0.0,
    };
    (across, down)
}

/// What a wipe shows; `out` takes that side first.
fn wiped(direction: &str, p: f32, out: bool, (x, y, w, h): Place) -> Place {
    let (from, to) = if out { (p, 1.0) } else { (0.0, p) };
    let toward = |side| names(direction, side);
    let (l, t, r, b) = if toward("left") {
        (from, 0.0, to, 1.0)
    } else if toward("right") {
        (1.0 - to, 0.0, 1.0 - from, 1.0)
    } else if toward("top") {
        (0.0, from, 1.0, to)
    } else {
        (0.0, 1.0 - to, 1.0, 1.0 - from)
    };
    // An uncut side shows a shadow past it too.
    let low = |cut: f32, start: f32, size: f32| if cut > 0.0 { start + size * cut } else { 0.0 };
    let high = |cut: f32, start: f32, size: f32| if cut < 1.0 { start + size * cut } else { 1.0 };
    (low(l, x, w), low(t, y, h), high(r, x, w), high(b, y, h))
}

/// How large a zoom starts, and how far off.
fn zoomed(direction: &str, seat: Place) -> (f32, (f32, f32)) {
    let ((across, down), (_, _, w, h)) = (centre(seat), seat);
    let middle = (0.5 - across, 0.5 - down);
    // As the kernel sizes what comes from below the slide.
    let vast = (7.4 - 6.0 * (w * h).clamp(0.3, 1.0)) / 0.7;
    let below = 1.0 + vast * h / 2.0 - down;
    match direction {
        "out" => (4.0, (0.0, 0.0)),
        "in-slightly" => (2.0 / 3.0, (0.0, 0.0)),
        "out-slightly" => (4.0 / 3.0, (0.0, 0.0)),
        "in-from-screen-center" => (0.0, middle),
        "out-from-screen-center" => (vast, (middle.0, below)),
        "out-to-screen-bottom" => (vast, (0.0, below)),
        _ => (0.0, (0.0, 0.0)),
    }
}

/// The entrance an exit's zoom is backward.
fn unzoomed(direction: &str) -> &str {
    match direction {
        "in" => "out",
        "in-slightly" => "out-slightly",
        "out-slightly" => "in-slightly",
        // The kernel names these two by number.
        "544" => "in-from-screen-center",
        "20" => "out-to-screen-bottom",
        _ => "in",
    }
}

/// A float at `p`: down from the upper right.
fn floated(p: f32) -> Look {
    let (seen, shift) = match p < 0.8 {
        true => {
            let slowed = 1.0 - (1.0 - p / 0.8).powi(2);
            let (across, down) = (between(0.4, -0.05, slowed), between(-0.4, 0.1, slowed));
            (slowed, (across, down))
        }
        false => {
            let left = 1.0 - ((p - 0.8) / 0.2).powi(2);
            (1.0, (-0.05 * left, 0.1 * left))
        }
    };
    Look {
        opacity: seen,
        shift,
        ..Look::SHOWN
    }
}

/// An entrance at `p`; a path left it at `seat`.
fn entrance(kind: &str, direction: &str, p: f32, (at, seat): (Place, Place)) -> Look {
    let p = ease(p.clamp(0.0, 1.0));
    let faded = Look {
        opacity: p,
        ..Look::SHOWN
    };
    let left = 1.0 - p;
    match kind {
        "appear" => Look::SHOWN,
        "fly-in" => {
            let (across, down) = away(direction, seat);
            Look {
                shift: (across * left, down * left),
                ..Look::SHOWN
            }
        }
        "wipe" => Look {
            clip: wiped(direction, p, false, at),
            ..Look::SHOWN
        },
        "zoom" | "fade-in-and-zoom" => {
            let (size, (across, down)) = zoomed(direction, seat);
            let size = between(size, 1.0, p);
            Look {
                opacity: if kind == "zoom" { 1.0 } else { p },
                scale: (size, size),
                shift: (across * left, down * left),
                ..Look::SHOWN
            }
        }
        "ascend" => Look {
            shift: (0.0, left * 0.1),
            ..faded
        },
        "descend" => Look {
            shift: (0.0, left * -0.1),
            ..faded
        },
        // Also for any Ely does not draw (#273).
        _ => faded,
    }
}

/// An exit at progress `p`: its entrance backward, or nearly.
fn exit(kind: &str, direction: &str, p: f32, (at, seat): (Place, Place)) -> Look {
    let entered = match kind {
        // The named side goes first, not last.
        "wipe" => {
            return Look {
                clip: wiped(direction, ease(p), true, at),
                ..Look::SHOWN
            };
        }
        "float" => return floated(1.0 - p),
        "disappear" => "appear".to_string(),
        // Up and away, where the entrance came up.
        "ascend" => "descend".to_string(),
        "descend" => "ascend".to_string(),
        kind => kind.replace("-out", "-in"),
    };
    let direction = match entered.ends_with("zoom") {
        true => unzoomed(direction),
        false => direction,
    };
    entrance(&entered, direction, 1.0 - p, (at, seat))
}

fn between(from: f32, to: f32, p: f32) -> f32 {
    from + (to - from) * p
}

/// By way of `middle`, reached at half.
fn by_way((from, middle, to): (f32, f32, f32), p: f32) -> f32 {
    match p < 0.5 {
        true => between(from, middle, p * 2.0),
        false => between(middle, to, p * 2.0 - 1.0),
    }
}

/// The kernel's ease when half the time slows down.
fn slowing(p: f32) -> f32 {
    // Full speed is a third above the mean.
    match p < 0.5 {
        true => p * 4.0 / 3.0,
        false => 1.0 - (1.0 - p).powi(2) * 4.0 / 3.0,
    }
}

/// An entrance that keeps the kernel's own pace, if one.
fn paced(kind: &str, p: f32, at: Place) -> Option<Look> {
    let (_, y, w, h) = at;
    let left = 1.0 - p;
    let faded = Look {
        opacity: p,
        ..Look::SHOWN
    };
    Some(match kind {
        "float" => floated(p),
        "expand" => Look {
            scale: (between(0.7, 1.0, p), 1.0),
            ..faded
        },
        // A picture cannot turn over: its back is its front.
        "fade-in-and-swivel" => Look {
            scale: ((2.5 * std::f32::consts::PI * p).sin().abs(), 1.0),
            ..faded
        },
        // Nor can it lean: these three grow or slide upright.
        "turn-and-grow" => Look {
            scale: (p, p),
            ..faded
        },
        "boomerang" => {
            let (first, then) = (slowing((p * 2.0).min(1.0)), (p * 2.0 - 1.0).max(0.0));
            // Speeding up is slowing down backward.
            let then = 1.0 - slowing(1.0 - then);
            let wide = between(between(1.0, 0.05, first), 1.0, then);
            let down = between(between(-0.2, 0.1, first), 0.0, then);
            Look {
                opacity: slowing(p),
                scale: (wide, 1.0),
                shift: (0.4 * (1.0 - first), down),
                ..Look::SHOWN
            }
        }
        "flip" => {
            let there = 1.0 - (2.0 * p - 1.0).abs();
            Look {
                scale: ((1.0 - 2.0 * there).abs(), 1.0),
                shift: (0.5 * w * slowing(there), -(y + h) * left),
                ..Look::SHOWN
            }
        }
        "whip" => {
            let grown = |size: f32| by_way((0.1, 1.0 + 0.01 / size.max(0.001), 1.0), p);
            Look {
                opacity: (p * 2.0).min(1.0),
                scale: (grown(w), grown(h)),
                shift: (by_way((0.0, 0.1, 0.0), p), 0.0),
                ..Look::SHOWN
            }
        }
        _ => return None,
    })
}

/// A flash: half faint and a little larger.
fn flash(p: f32) -> Look {
    let faint = (p / 0.2).min((1.0 - p) / 0.2).min(1.0);
    let large = 1.0 + 0.05 * (1.0 - (2.0 * p - 1.0).abs());
    Look {
        opacity: 1.0 - 0.5 * faint,
        scale: (large, large),
        ..Look::SHOWN
    }
}

/// Where a kernel path is at share `p`.
fn along(path: &str, p: f32) -> Option<(f32, f32)> {
    let points = points(path)?;
    let far = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0).hypot(b.1 - a.1);
    let whole: f32 = points.windows(2).map(|two| far(two[0], two[1])).sum();
    let mut left = whole * p.clamp(0.0, 1.0);
    for two in points.windows(2) {
        let long = far(two[0], two[1]);
        if left <= long && long > 0.0 {
            let share = left / long;
            return Some((
                between(two[0].0, two[1].0, share),
                between(two[0].1, two[1].1, share),
            ));
        }
        left -= long;
    }
    points.last().copied()
}

/// The corners of straight lines; `None` for any other path.
fn points(path: &str) -> Option<Vec<(f32, f32)>> {
    let mut points: Vec<(f64, f64)> = Vec::new();
    for segment in PathParser::from(path) {
        let (x, y) = match segment.ok()? {
            PathSegment::MoveTo { abs: true, x, y } if points.is_empty() => (x, y),
            PathSegment::LineTo { abs: true, x, y } => (x, y),
            PathSegment::HorizontalLineTo { abs: true, x } => (x, points.last()?.1),
            PathSegment::VerticalLineTo { abs: true, y } => (points.last()?.0, y),
            _ => return None,
        };
        points.push((x, y));
    }
    (!points.is_empty()).then(|| {
        (points.iter())
            .map(|(x, y)| (*x as f32, *y as f32))
            .collect()
    })
}

/// The preset's name without its class.
pub fn kind(preset: &str) -> &str {
    (preset.strip_prefix("ooo-"))
        .and_then(|rest| rest.split_once('-'))
        .map_or("", |(_, kind)| kind)
}

/// Whether `run` cuts its object as it plays.
pub fn wipes(run: &Run) -> bool {
    matches!(run.class.as_str(), "entrance" | "exit") && kind(&run.preset) == "wipe"
}

/// How far the path of `run` leads at progress `p`.
pub fn walked(run: &Run, p: f64) -> (f32, f32) {
    // Any but straight lines leaves the object as it is.
    along(&run.path, p as f32).unwrap_or_default()
}

/// What `run` makes of `at`, `moved` by a path.
pub fn look(run: &Run, p: f64, at: Place, moved: (f32, f32)) -> Look {
    if !run.path.is_empty() {
        return Look {
            shift: walked(run, p),
            ..Look::SHOWN
        };
    }
    // Before and after, `turn` alone tells.
    if !(0.0..1.0).contains(&p) {
        return Look::SHOWN;
    }
    let p = p as f32;
    let seat = (at.0 + moved.0, at.1 + moved.1, at.2, at.3);
    let kind = if run.fades { "" } else { kind(&run.preset) };
    match (run.class.as_str(), kind) {
        ("entrance", kind) => {
            paced(kind, p, seat).unwrap_or_else(|| entrance(kind, &run.direction, p, (at, seat)))
        }
        ("exit", kind) => exit(kind, &run.direction, p, (at, seat)),
        ("emphasis", "grow-and-shrink") => {
            let large = 1.0 + 0.5 * (1.0 - (2.0 * p - 1.0).abs());
            Look {
                scale: (large, large),
                ..Look::SHOWN
            }
        }
        ("emphasis", "flash-bulb") => flash(p),
        ("emphasis", "blink") if p < 0.5 => Look::HIDDEN,
        // Not drawn: the object stays as it is.
        _ => Look::SHOWN,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ely_lok::show::Effect;

    use super::super::filters;
    use super::super::timeline::{
        length, object_look, schedule, seconds, staggered,
        tests::{AT, effect, near, target},
    };
    use super::*;

    /// Every preset of the kernel's: drawn, near it, or no.
    const TABLE: &str = include_str!("presets.tsv");

    #[test]
    fn a_path_is_walked_at_one_speed() {
        let near = |a: Option<(f32, f32)>, b: (f32, f32)| {
            let a = a.expect("a path");
            (a.0 - b.0).hypot(a.1 - b.1) < 1e-4
        };
        let right = "M -4.58333E-006 1.48148E-006 L 0.1125 -0.00023";
        assert!(near(along(right, 0.0), (0.0, 0.0)));
        assert!(near(along(right, 0.5), (0.05625, -0.000115)));
        assert!(near(along(right, 1.0), (0.1125, -0.00023)));
        // Three to the right, then one down.
        let corner = "M 0 0 L 0.3 0 L 0.3 0.1";
        assert!(near(along(corner, 0.375), (0.15, 0.0)));
        assert!(near(along(corner, 0.875), (0.3, 0.05)));
        // Files need not space their words, nor repeat them.
        for way in [
            "M0 0 L0.3 0 L0.3 0.1",
            "M 0 0 0.3 0 0.3,0.1",
            "M0,0L.3,0,.3,.1",
        ] {
            assert!(near(along(way, 0.875), (0.3, 0.05)), "{way}");
        }
        for other in [
            "",
            "L 0 0",
            "M 0 0 C 0 0 1 1 2 2",
            "M 0",
            "M 0 0 L 1 x",
            "M 0 0 l 1 0",
            "M 0 0 L 1 0 Z",
        ] {
            assert_eq!(along(other, 0.5), None, "{other}");
        }
    }

    /// Each entrance ends as the object lies.
    #[test]
    fn an_entrance_ends_in_place() {
        let at = (0.2, 0.3, 0.4, 0.1);
        for kind in [
            "expand",
            "fade-in-and-swivel",
            "turn-and-grow",
            "boomerang",
            "flip",
            "whip",
        ] {
            let look = paced(kind, 1.0, at).expect("drawn");
            let off = [
                look.opacity - 1.0,
                look.scale.0 - 1.0,
                look.scale.1 - 1.0,
                look.shift.0,
                look.shift.1,
            ];
            assert!(off.iter().all(|off| off.abs() < 1e-4), "{kind}: {off:?}");
        }
        let half = flash(0.5);
        assert!((half.opacity - 0.5).abs() < 1e-4 && (half.scale.0 - 1.05).abs() < 1e-4);
        assert!((flash(1.0).opacity - 1.0).abs() < 1e-4 && (flash(1.0).scale.0 - 1.0).abs() < 1e-4);
    }

    /// No preset goes undecided; `no` fades or stays still.
    #[test]
    fn every_preset_is_drawn_as_the_table_says() {
        let mut ways = 0;
        for line in TABLE.lines() {
            let mut words = line.split('\t');
            let (preset, state) = (words.next().expect("a name"), words.next());
            assert_eq!(state == Some("no"), words.next().is_some(), "{line}: why");
            let class = preset.split('-').nth(1).expect("a class");
            if class == "motionpath" {
                continue;
            }
            // Its look for each word a direction may be.
            let looks = |preset: &str| -> Vec<Look> {
                let words = [
                    "",
                    "from-left",
                    "vertical-out",
                    "vertical",
                    "left-to-top",
                    "1",
                ];
                (words.iter())
                    .flat_map(|direction| {
                        let one = Effect {
                            class: class.into(),
                            direction: (*direction).into(),
                            ..effect(preset, "after", 1.0, 0.0)
                        };
                        let runs = schedule(&[one]);
                        let target = target(preset, true);
                        [0.2, 0.45, 0.8].map(|t| {
                            let open = filters::pieces(&runs, &target, (16.0, 9.0), t);
                            let open = open.and_then(|open| open.first().map(|one| one.look));
                            open.unwrap_or_else(|| object_look(&runs, &target, t))
                        })
                    })
                    .collect()
            };
            let plain = match class {
                "entrance" => "ooo-entrance-fade-in",
                "exit" => "ooo-exit-fade-out",
                _ => "ooo-emphasis-none",
            };
            let own = looks(preset) != looks(plain) || preset == plain;
            assert_eq!(own, state != Some("no"), "{line}");
            ways += usize::from(own);
        }
        assert!(ways > 20, "{ways}");
    }

    /// A path's object stays at its end until another path.
    #[test]
    fn a_path_leaves_its_object_at_the_end() {
        let path = |delay, path: &str| Effect {
            hash: "7".into(),
            path: path.into(),
            ..effect("ooo-motionpath-right", "with", 1.0, delay)
        };
        let fade = Effect {
            hash: "7".into(),
            ..effect("ooo-exit-fade-out", "with", 1.0, 4.0)
        };
        let runs = schedule(&[path(1.0, "M 0 0 L 0.2 0"), path(3.0, "M 0 0 L 0 0.4"), fade]);
        let shift = |t| object_look(&runs, &target("7", true), t).shift;
        for (t, want) in [
            (0.5, (0.0, 0.0)),
            (1.5, (0.1, 0.0)),
            (2.5, (0.2, 0.0)),
            (3.5, (0.0, 0.2)),
            (4.5, (0.0, 0.4)),
        ] {
            let seen = shift(t);
            let off = (seen.0 - want.0).hypot(seen.1 - want.1);
            assert!(off < 1e-5, "{t}: {seen:?}, not {want:?}");
        }
        let curve = schedule(&[path(0.0, "M 0 0 C 0 0 1 1 2 2")]);
        assert_eq!(object_look(&curve, &target("7", true), 0.5), Look::SHOWN);
    }

    #[test]
    fn a_path_may_go_straight_across_and_down() {
        for (path, half, end) in [
            ("M0 0 H0.25 V0.25", (0.25, 0.0), (0.25, 0.25)),
            ("M0.1 0.2V0.3H0.2", (0.1, 0.3), (0.2, 0.3)),
            ("M0 0 H0.1 L0.2 0", (0.1, 0.0), (0.2, 0.0)),
        ] {
            for (p, want) in [(0.5, half), (1.0, end)] {
                let seen: (f32, f32) = along(path, p).expect(path);
                let off = (seen.0 - want.0).hypot(seen.1 - want.1);
                assert!(off < 1e-5, "{path} at {p}: {seen:?}");
            }
        }
        for path in ["M0 0 h0.25", "M0 0 v0.1", "M0 0 H0.1 Z", "H0.1"] {
            assert_eq!(along(path, 0.5), None, "{path}");
        }
    }

    /// It goes once the first letter's turn has come.
    #[test]
    fn a_path_takes_its_letters_whole() {
        let runs = schedule(&[by_letter()]);
        for (t, want) in [
            (0.4, 0.0),
            (0.5, 0.25),
            (1.0, 0.375),
            (1.5, 0.5),
            (9.0, 0.5),
        ] {
            assert_eq!(staggered(&runs, "7", t), None);
            let seen = object_look(&runs, &target("7", true), t).shift.0;
            assert!((seen - want).abs() < 1e-5, "at {t}: {seen}");
        }
        assert_eq!(length(&runs), 2.0, "all their turns still count");
    }

    /// Nor does it keep the letters from another's turns.
    #[test]
    fn letters_take_turns_while_a_path_takes_them_along() {
        let grow = Effect {
            path: String::new(),
            ..by_letter()
        };
        for (start, delay) in [("with", 0.0), ("with", 0.25), ("click", -1.0)] {
            let grow = Effect {
                preset: "ooo-emphasis-grow-and-shrink".into(),
                class: "emphasis".into(),
                start: start.into(),
                delay,
                ..grow.clone()
            };
            let runs = schedule(&[by_letter(), grow]);
            let t = seconds(runs[1].begin) + 0.75;
            let cut = staggered(&runs, "7", t).expect("letters grow");
            assert_eq!(cut.class, "emphasis", "{start} {delay}");
        }
    }

    fn by_letter() -> Effect {
        Effect {
            hash: "7".into(),
            path: "M 0.25 0 L 0.5 0".into(),
            interval: 0.5,
            by: 2,
            units: 2,
            cells: Arc::new([(1, 1, 1, 1, 0, 0), (3, 1, 1, 1, 0, 0)]),
            ..effect("ooo-motionpath-right", "with", 1.0, 0.0)
        }
    }

    /// A wipe goes along with what a path moved.
    #[test]
    fn what_a_path_moved_is_wiped_where_it_is() {
        let wipe = |hash: &str| Effect {
            hash: hash.into(),
            direction: "from-left".into(),
            ..effect("ooo-exit-wipe", "after", 1.0, 0.0)
        };
        let straight = Effect {
            interval: 0.0,
            units: 0,
            ..by_letter()
        };
        for path in [straight.clone(), by_letter()] {
            let runs = schedule(&[path, wipe("7")]);
            let half = seconds(runs[1].begin) + 0.5;
            let look = object_look(&runs, &target("7", true), half);
            assert!((look.shift.0 - 0.5).abs() < 1e-5, "{look:?}");
            // Half of what lies at 0.2 to 0.6 is gone.
            assert!(near(look.clip, (0.4, 0.0, 1.0, 1.0)), "{look:?}");
        }
        // Lines may have left their box: it fades.
        let line = Effect {
            hash: "7_1".into(),
            ..straight.clone()
        };
        for (path, wiped, fades) in [(line, "7", true), (straight, "7_1", false)] {
            let runs = schedule(&[path, wipe(wiped)]);
            assert_eq!(runs[1].fades, fades, "{wiped}");
            let look = object_look(&runs, &target("7_1", true), seconds(runs[1].begin) + 0.5);
            let want = if fades { (0.5, 0.0) } else { (1.0, 0.4) };
            assert_eq!((look.opacity, look.clip.0), want, "{look:?}");
        }
    }

    /// Only a motion path is walked, whatever else has one.
    #[test]
    fn a_path_in_another_effect_moves_nothing() {
        let with = |preset: &str, path: &str| {
            let one = Effect {
                hash: "7".into(),
                path: path.into(),
                ..effect(preset, "with", 1.0, 0.0)
            };
            schedule(&[one])
        };
        let wave = with("ooo-emphasis-wave", "M 0.0 0.0 L 0.0 -0.07213");
        for t in [0.5, 2.0] {
            assert_eq!(object_look(&wave, &target("7", true), t), Look::SHOWN);
        }
        for (preset, visible) in [("entrance-curve-up", false), ("exit-curve-down", true)] {
            let runs = with(&format!("ooo-{preset}"), "M 0 0 C 0 0 1 1 2 2");
            let look = object_look(&runs, &target("7", visible), 0.5);
            assert!(
                look.visible && (look.opacity - 0.5).abs() < 1e-4,
                "{look:?}"
            );
        }
    }

    /// A zoom starts small or large, as its word says.
    #[test]
    fn a_zoom_goes_the_way_its_word_says() {
        let (wide, high) = (AT.2, AT.3);
        let (x, y) = (AT.0 + wide / 2.0, AT.1 + high / 2.0);
        // The kernel's own for an object this small.
        let vast = 8.0;
        let below = 1.0 + vast * high / 2.0 - y;
        for (preset, direction, size, shift) in [
            ("ooo-entrance-zoom", "", 0.0, (0.0, 0.0)),
            ("ooo-entrance-zoom", "in", 0.0, (0.0, 0.0)),
            ("ooo-entrance-zoom", "out", 4.0, (0.0, 0.0)),
            ("ooo-entrance-zoom", "in-slightly", 2.0 / 3.0, (0.0, 0.0)),
            ("ooo-entrance-zoom", "out-slightly", 4.0 / 3.0, (0.0, 0.0)),
            (
                "ooo-entrance-zoom",
                "in-from-screen-center",
                0.0,
                (0.5 - x, 0.5 - y),
            ),
            (
                "ooo-entrance-zoom",
                "out-from-screen-center",
                vast,
                (0.5 - x, below),
            ),
            ("ooo-entrance-fade-in-and-zoom", "in", 0.0, (0.0, 0.0)),
            (
                "ooo-entrance-fade-in-and-zoom",
                "in-from-screen-center",
                0.0,
                (0.5 - x, 0.5 - y),
            ),
            ("ooo-exit-zoom", "out", 0.0, (0.0, 0.0)),
            ("ooo-exit-zoom", "in", 4.0, (0.0, 0.0)),
            ("ooo-exit-zoom", "out-slightly", 2.0 / 3.0, (0.0, 0.0)),
            ("ooo-exit-zoom", "in-slightly", 4.0 / 3.0, (0.0, 0.0)),
            ("ooo-exit-zoom", "544", 0.0, (0.5 - x, 0.5 - y)),
            ("ooo-exit-zoom", "20", vast, (0.0, below)),
            ("ooo-exit-fade-out-and-zoom", "out", 0.0, (0.0, 0.0)),
            ("ooo-exit-fade-out-and-zoom", "544", 0.0, (0.5 - x, 0.5 - y)),
        ] {
            let zoom = Effect {
                hash: "7".into(),
                direction: direction.into(),
                ..effect(preset, "with", 1.0, 0.0)
            };
            let entering = preset.contains("entrance");
            let runs = schedule(&[zoom]);
            let at = |t| object_look(&runs, &target("7", !entering), t);
            // One end is away from its seat, the other home.
            let (far, home) = if entering {
                (0.0, 0.99999)
            } else {
                (0.99999, 0.0)
            };
            let off = |look: Look, size: f32, shift: (f32, f32)| {
                (look.scale.0 - size).abs()
                    + (look.scale.1 - size).abs()
                    + (look.shift.0 - shift.0).abs()
                    + (look.shift.1 - shift.1).abs()
            };
            let (far, home) = (at(far), at(home));
            assert!(
                off(far, size, shift) < 1e-3,
                "{preset} {direction}: {far:?}"
            );
            assert!(
                off(home, 1.0, (0.0, 0.0)) < 1e-3,
                "{preset} {direction}: {home:?}"
            );
        }
    }

    /// From the upper right, past its seat, and back.
    #[test]
    fn a_float_comes_down_from_the_upper_right() {
        let float = |preset| Effect {
            hash: "7".into(),
            ..effect(preset, "with", 1.0, 0.0)
        };
        let (comes, goes) = (
            schedule(&[float("ooo-entrance-float")]),
            schedule(&[float("ooo-exit-float")]),
        );
        for (t, want, seen) in [
            (0.0, (0.4, -0.4), 0.0),
            (0.4, (0.0625, -0.025), 0.75),
            (0.8, (-0.05, 0.1), 1.0),
            (0.9, (-0.0375, 0.075), 1.0),
        ] {
            // A moment goes out backward.
            for (look, way) in [
                (object_look(&comes, &target("7", false), t), "in"),
                (object_look(&goes, &target("7", true), 0.999999 - t), "out"),
            ] {
                let off = (look.shift.0 - want.0).hypot(look.shift.1 - want.1);
                let clear = (look.opacity - seen).abs();
                assert!(off < 1e-3 && clear < 1e-3, "{way} at {t}: {look:?}");
            }
        }
    }

    /// Flying starts and ends off the slide, path or no.
    #[test]
    fn what_a_path_moved_still_flies_all_the_way() {
        let path = Effect {
            hash: "7".into(),
            path: "M 0 0 L 0.25 0.1".into(),
            ..effect("ooo-motionpath-right", "with", 1.0, 0.0)
        };
        for (preset, direction, t, gone) in [
            ("ooo-exit-fly-out", "to-left", 2.9999, (-1, 0)),
            ("ooo-exit-fly-out", "to-bottom", 2.9999, (0, 1)),
            ("ooo-entrance-fly-in", "from-right", 2.0001, (1, 0)),
            ("ooo-entrance-flip", "", 2.0001, (0, -1)),
        ] {
            let fly = Effect {
                hash: "7".into(),
                direction: direction.into(),
                ..effect(preset, "with", 1.0, 2.0)
            };
            let entering = preset.contains("entrance");
            let look = object_look(&schedule(&[path.clone(), fly]), &target("7", !entering), t);
            assert!(look.visible, "{preset}");
            let (x, y) = (AT.0 + look.shift.0, AT.1 + look.shift.1);
            let off = match gone {
                (-1, _) => x + AT.2 < 0.01,
                (1, _) => x > 0.99,
                (_, -1) => y + AT.3 < 0.01,
                _ => y > 0.99,
            };
            assert!(off, "{preset} {direction}: {x} {y}");
        }
    }
}
