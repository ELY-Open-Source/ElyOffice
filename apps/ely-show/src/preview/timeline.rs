//! When each effect runs, and how its object looks meanwhile.

use std::{cmp::Ordering, sync::Arc, time::Duration};

use ely_lok::show::{Cell, Effect};

/// Four shares of the slide, or of an object.
pub type Place = (f32, f32, f32, f32);

/// How an object looks at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub visible: bool,
    pub opacity: f32,
    /// Offset as a share of the slide's width and height.
    pub shift: (f32, f32),
    /// Scale about the object's centre.
    pub scale: f32,
    /// The part shown: left, top, right, bottom of the slide.
    pub clip: Place,
}

impl Look {
    pub const SHOWN: Look = Look {
        visible: true,
        opacity: 1.0,
        shift: (0.0, 0.0),
        scale: 1.0,
        clip: (0.0, 0.0, 1.0, 1.0),
    };
    pub const HIDDEN: Look = Look {
        visible: false,
        ..Look::SHOWN
    };

    /// Both at once.
    fn with(self, other: Look) -> Look {
        let (a, b) = (self.clip, other.clip);
        Look {
            visible: self.visible && other.visible,
            opacity: self.opacity * other.opacity,
            shift: (self.shift.0 + other.shift.0, self.shift.1 + other.shift.1),
            scale: self.scale * other.scale,
            clip: (a.0.max(b.0), a.1.max(b.1), a.2.min(b.2), a.3.min(b.3)),
        }
    }

    /// Where it takes `point` of what lies `at`.
    fn carry(&self, at: Place, point: (f32, f32)) -> (f32, f32) {
        let (x, y) = centre(at);
        (
            point.0 + (point.0 - x) * (self.scale - 1.0) + self.shift.0,
            point.1 + (point.1 - y) * (self.scale - 1.0) + self.shift.1,
        )
    }
}

pub fn centre((x, y, w, h): Place) -> (f32, f32) {
    (x + w / 2.0, y + h / 2.0)
}

/// One effect placed on the clock, in seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub hash: String,
    pub preset: String,
    pub class: String,
    pub direction: String,
    pub begin: f64,
    /// When what follows may start.
    pub end: f64,
    /// Plays on past `end`.
    pub endless: bool,
    /// One unit's time, and the wait between units.
    duration: f64,
    interval: f64,
    /// All units once.
    round: f64,
    /// 0 paragraphs, 1 words, 2 letters.
    by: u8,
    pub cells: Arc<[Cell]>,
}

impl Run {
    pub fn later(self, by: f64) -> Run {
        Run {
            begin: self.begin + by,
            end: self.end + by,
            ..self
        }
    }

    pub fn under_way(&self, t: f64) -> bool {
        self.begin <= t && (self.endless || t < self.end)
    }

    /// Progress at `t` of what starts `lag` into each round.
    fn progress(&self, t: f64, lag: f64) -> f64 {
        let own = (t - self.begin) % self.round - lag;
        match self.duration > 0.0 {
            true => own / self.duration,
            false if own < 0.0 => -1.0,
            false => 1.0,
        }
    }

    /// When unit `at` starts, as the kernel counts.
    fn lag(&self, at: usize) -> f64 {
        self.interval * (at + 1) as f64
    }

    /// The unit nearest `point`, its row first, and its place.
    fn unit(&self, point: (f32, f32), slide: (f32, f32)) -> Option<(usize, Place)> {
        let past = |start: f32, size: f32, at: f32| (start - at).max(at - start - size).max(0.0);
        // Tight rows overlap: the nearer middle counts.
        let far = |(x, y, w, h): Place| {
            [
                past(y, h, point.1),
                past(x, w, point.0),
                (y + h / 2.0 - point.1).abs(),
            ]
        };
        (self.cells.iter().enumerate())
            .filter(|(_, cell)| shows(cell))
            .map(|(unit, cell)| (unit, share(*cell, slide)))
            .min_by(|a, b| {
                (far(a.1).iter().zip(far(b.1)))
                    .map(|(a, b)| a.total_cmp(&b))
                    .fold(Ordering::Equal, Ordering::then)
            })
    }
}

/// Places the effects as the kernel nests them.
pub fn schedule(effects: &[Effect]) -> Vec<Run> {
    let (mut runs, mut from, mut end_of_all) = (Vec::new(), 0.0f64, 0.0f64);
    for effect in effects {
        // Joined ones count from one start.
        if effect.start != "with" {
            from = end_of_all;
        }
        let begin = micro(from + effect.delay);
        let duration = effect.duration.max(0.0);
        let round = duration + effect.interval * f64::from(effect.units);
        let end = micro(begin + round * effect.repeat.unwrap_or(1.0));
        runs.push(Run {
            hash: effect.hash.clone(),
            preset: effect.preset.clone(),
            class: effect.class.clone(),
            direction: effect.direction.clone(),
            begin,
            end,
            endless: effect.repeat.is_none() && round > 0.0,
            duration,
            interval: effect.interval,
            round,
            by: effect.by,
            cells: effect.cells.clone(),
        });
        end_of_all = end_of_all.max(end);
    }
    runs
}

/// Like `schedule`, but what never stops plays one round.
pub fn previewed(effects: &[Effect]) -> Vec<Run> {
    (schedule(effects).into_iter())
        .map(|run| Run {
            endless: false,
            ..run
        })
        .collect()
}

/// Whole microseconds: sums meant as one moment are one.
fn micro(seconds: f64) -> f64 {
    (seconds * 1e6).round() / 1e6
}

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

/// An entrance at progress `p`: 0 hidden, 1 in place.
fn entrance(kind: &str, direction: &str, p: f32, at: Place) -> Look {
    let p = ease(p.clamp(0.0, 1.0));
    let faded = Look {
        opacity: p,
        ..Look::SHOWN
    };
    let left = 1.0 - p;
    match kind {
        "appear" => Look::SHOWN,
        "fly-in" => {
            let (across, down) = away(direction, at);
            Look {
                shift: (across * left, down * left),
                ..Look::SHOWN
            }
        }
        "wipe" => Look {
            clip: wiped(direction, p, false, at),
            ..Look::SHOWN
        },
        "zoom" => Look {
            scale: p,
            ..Look::SHOWN
        },
        "fade-in-and-zoom" => Look { scale: p, ..faded },
        "float" | "ascend" => Look {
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
fn exit(kind: &str, direction: &str, p: f32, at: Place) -> Look {
    let entered = match kind {
        // The named side goes first, not last.
        "wipe" => {
            return Look {
                clip: wiped(direction, ease(p), true, at),
                ..Look::SHOWN
            };
        }
        "disappear" => "appear".to_string(),
        // Up and away, where the entrance came up.
        "ascend" => "descend".to_string(),
        "descend" => "ascend".to_string(),
        kind => kind.replace("-out", "-in"),
    };
    entrance(&entered, direction, 1.0 - p, at)
}

/// What `run` at progress `p` makes of what lies `at`.
fn look(run: &Run, p: f64, at: Place) -> Look {
    match run.class.as_str() {
        "entrance" if p < 0.0 => return Look::HIDDEN,
        "exit" if p >= 1.0 => return Look::HIDDEN,
        _ if !(0.0..1.0).contains(&p) => return Look::SHOWN,
        _ => {}
    }
    let p = p as f32;
    let kind = (run.preset.strip_prefix("ooo-"))
        .and_then(|rest| rest.split_once('-'))
        .map_or("", |(_, kind)| kind);
    match (run.class.as_str(), kind) {
        ("entrance", kind) => entrance(kind, &run.direction, p, at),
        ("exit", kind) => exit(kind, &run.direction, p, at),
        ("emphasis", "grow-and-shrink") => Look {
            scale: 1.0 + 0.5 * (1.0 - (2.0 * p - 1.0).abs()),
            ..Look::SHOWN
        },
        ("emphasis", "blink") if p < 0.5 => Look::HIDDEN,
        // Not drawn: the object stays as it is.
        _ => Look::SHOWN,
    }
}

/// When `run` brings its object, or takes it away.
fn turn(run: &Run) -> Option<(f64, bool)> {
    match run.class.as_str() {
        "entrance" => Some((run.begin, true)),
        "exit" if !run.endless => Some((run.end, false)),
        _ => None,
    }
}

/// The object's look at `t`, all under way together.
pub fn object_look(runs: &[Run], hash: &str, visible: bool, t: f64, at: Place) -> Look {
    looks(runs, hash, visible, t, at, |run| (run.progress(t, 0.0), at))
}

/// Like `object_look` for the unit that lies `own`.
pub fn unit_look(
    (runs, hash, visible): (&[Run], &str, bool),
    slide: (f32, f32),
    t: f64,
    (whole, own): (Place, Place),
) -> Look {
    looks(runs, hash, visible, t, own, |run| {
        match run.unit(centre(own), slide) {
            Some((unit, at)) => (run.progress(t, run.lag(unit)), at),
            None => (run.progress(t, 0.0), whole),
        }
    })
}

/// The finest units under way at `t`.
pub fn staggered<'a>(runs: &'a [Run], hash: &str, t: f64) -> Option<&'a Arc<[Cell]>> {
    (runs.iter())
        .filter(|run| run.hash == hash && !run.cells.is_empty() && run.under_way(t))
        .max_by_key(|run| run.by)
        .map(|run| &run.cells)
}

/// Whether a unit has a place; empty paragraphs have none.
pub fn shows((_, _, w, h): &Cell) -> bool {
    *w > 0 && *h > 0
}

/// Where `cell` lies, as shares of the slide.
pub fn share((x, y, w, h): Cell, slide: (f32, f32)) -> Place {
    (
        x as f32 / slide.0,
        y as f32 / slide.1,
        w as f32 / slide.0,
        h as f32 / slide.1,
    )
}

fn looks(
    runs: &[Run],
    hash: &str,
    visible: bool,
    t: f64,
    about: Place,
    of: impl Fn(&Run) -> (f64, Place),
) -> Look {
    let own = || runs.iter().filter(|run| run.hash == hash);
    // The latest in time, then in the list.
    let there = (own().filter_map(turn))
        .filter(|(when, _)| *when <= t)
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(visible, |(_, there)| there);
    let still = Look {
        visible: there,
        ..Look::SHOWN
    };
    // What moves together is one; words carry their letters.
    let mut parts: Vec<(Place, Look)> = Vec::new();
    for run in own().filter(|run| run.under_way(t)) {
        let (p, at) = of(run);
        let one = look(run, p, at);
        match parts.iter_mut().find(|(part, _)| *part == at) {
            Some((_, so_far)) => *so_far = so_far.with(one),
            None => parts.push((at, one)),
        }
    }
    let size = |(_, _, w, h): Place| w * h;
    parts.sort_by(|a, b| size(a.0).total_cmp(&size(b.0)));
    let (from, mut middle) = (centre(about), centre(about));
    let mut all = still;
    for (at, part) in parts {
        middle = part.carry(at, middle);
        all = all.with(part);
    }
    Look {
        shift: (middle.0 - from.0, middle.1 - from.1),
        ..all
    }
}

/// A wait a clock can keep; files may ask more.
pub fn wait(seconds: f64) -> Option<Duration> {
    const YEAR: Duration = Duration::from_secs(365 * 86_400);
    (Duration::try_from_secs_f64(seconds).ok()).filter(|wait| *wait < YEAR)
}

/// When the last effect ends.
pub fn length(runs: &[Run]) -> f64 {
    runs.iter().map(|run| run.end).fold(0.0, f64::max)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    const AT: Place = (0.2, 0.3, 0.4, 0.1);

    fn effect(preset: &str, start: &str, duration: f64, delay: f64) -> Effect {
        Effect {
            preset: preset.into(),
            label: String::new(),
            class: preset.split('-').nth(1).unwrap_or("other").into(),
            target: Some(0),
            hash: preset.into(),
            start: start.into(),
            duration,
            delay,
            direction: String::new(),
            repeat: Some(1.0),
            interval: 0.0,
            by: 0,
            units: 0,
            cells: Arc::default(),
        }
    }

    #[test]
    fn clicks_wait_with_joins_and_after_follows() {
        let runs = schedule(&[
            effect("ooo-entrance-fade-in", "click", 2.0, 0.0),
            effect("ooo-entrance-fly-in", "with", 1.0, 0.5),
            effect("ooo-entrance-wipe", "after", 1.0, 0.0),
            effect("ooo-entrance-zoom", "click", 1.0, 0.0),
        ]);
        let times: Vec<(f64, f64)> = runs.iter().map(|r| (r.begin, r.end)).collect();
        assert_eq!(times, [(0.0, 2.0), (0.5, 1.5), (2.0, 3.0), (3.0, 4.0)]);
        assert_eq!(length(&runs), 4.0);
        // Each delay counts from the same start.
        let runs = schedule(&[
            effect("ooo-entrance-zoom", "after", 1.0, 0.2),
            effect("ooo-entrance-zoom", "with", 1.0, 0.4),
            effect("ooo-entrance-zoom", "with", 1.0, 0.1),
        ]);
        let begins: Vec<f64> = runs.iter().map(|run| run.begin).collect();
        assert_eq!(begins, [0.2, 0.4, 0.1]);
    }

    #[test]
    fn entrances_hide_before_and_rest_in_place_after() {
        let run = &schedule(&[effect("ooo-entrance-fade-in", "click", 2.0, 1.0)])[0];
        let at = |t| object_look(std::slice::from_ref(run), &run.hash, false, t, AT);
        assert_eq!(at(0.5), Look::HIDDEN);
        assert!((at(2.0).opacity - 0.5).abs() < 0.01);
        assert_eq!(at(4.0), Look::SHOWN);
    }

    #[test]
    fn exits_end_hidden_and_emphasis_returns() {
        let runs = schedule(&[
            effect("ooo-exit-fly-out", "click", 1.0, 0.0),
            effect("ooo-emphasis-grow-and-shrink", "click", 2.0, 0.0),
        ]);
        let out = |t| object_look(&runs[..1], &runs[0].hash, true, t, AT);
        assert_eq!(out(0.0), Look::SHOWN);
        assert!(out(0.5).shift.1 > 0.0, "on its way down");
        assert_eq!(out(1.0), Look::HIDDEN);
        let grow = |t| object_look(&runs[1..], &runs[1].hash, true, t, AT).scale;
        assert!((grow(2.0) - 1.5).abs() < 0.01, "biggest halfway");
        assert!((grow(3.0) - 1.0).abs() < 0.01, "back after");
    }

    pub(crate) fn near(a: Place, b: Place) -> bool {
        [a.0 - b.0, a.1 - b.1, a.2 - b.2, a.3 - b.3]
            .iter()
            .all(|off| off.abs() < 1e-5)
    }

    /// A middle may fall between two units.
    #[test]
    fn a_middle_no_unit_holds_goes_with_the_nearest() {
        let one = Effect {
            by: 2,
            units: 4,
            cells: Arc::new([
                (0, 0, 0, 0),
                (100, 100, 100, 100),
                (700, 100, 100, 100),
                (100, 300, 700, 100),
            ]),
            ..effect("ooo-entrance-appear", "after", 1.0, 0.0)
        };
        let run = &schedule(&[one])[0];
        let unit = |x, y| run.unit((x, y), (1000.0, 1000.0)).map(|(unit, _)| unit);
        assert_eq!(unit(0.3, 0.15), Some(1));
        assert_eq!(unit(0.6, 0.15), Some(2));
        assert_eq!(unit(0.9, 0.35), Some(3));
    }

    #[test]
    fn a_wait_no_clock_can_keep_is_none() {
        let many = Effect {
            repeat: Some(1e20),
            ..effect("ooo-entrance-appear", "after", 1.0, 0.0)
        };
        assert_eq!(wait(length(&schedule(&[many]))), None);
        assert_eq!(wait(1e15), None, "past what a timer adds up");
        assert_eq!(wait(2.5), Some(Duration::from_millis(2500)));
    }

    fn at(preset: &str, direction: &str, t: f64) -> Look {
        let one = Effect {
            direction: direction.into(),
            ..effect(preset, "click", 1.0, 0.0)
        };
        let runs = schedule(&[one]);
        let there = preset.starts_with("ooo-exit");
        object_look(&runs, preset, there, t, AT)
    }

    #[test]
    fn a_fly_starts_and_ends_wholly_off_its_side() {
        let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() + (a.1 - b.1).abs() < 1e-5;
        for (side, off) in [
            ("left", (-0.6, 0.0)),
            ("right", (0.8, 0.0)),
            ("top", (0.0, -0.4)),
            ("bottom", (0.0, 0.7)),
            ("bottom-left", (-0.6, 0.7)),
            ("top-right", (0.8, -0.4)),
        ] {
            let come = at("ooo-entrance-fly-in", &format!("from-{side}"), 0.0);
            assert!(near(come.shift, off), "{side}: {come:?}");
            let go = at("ooo-exit-fly-out", &format!("to-{side}"), 0.9999);
            assert!((go.shift.0 - off.0).abs() < 0.01, "{side}: {go:?}");
            assert!((go.shift.1 - off.1).abs() < 0.01, "{side}: {go:?}");
        }
        for unknown in ["", "7", "in"] {
            let come = at("ooo-entrance-fly-in", unknown, 0.0);
            assert!(near(come.shift, (0.0, 0.7)), "{unknown}: from below");
        }
        assert_eq!(at("ooo-entrance-fly-in", "from-top", 1.0), Look::SHOWN);
    }

    #[test]
    fn a_wipe_starts_at_the_side_it_names() {
        for (side, come, go) in [
            ("from-left", (0.0, 0.0, 0.4, 1.0), (0.4, 0.0, 1.0, 1.0)),
            ("from-right", (0.4, 0.0, 1.0, 1.0), (0.0, 0.0, 0.4, 1.0)),
            ("from-top", (0.0, 0.0, 1.0, 0.35), (0.0, 0.35, 1.0, 1.0)),
            ("from-bottom", (0.0, 0.35, 1.0, 1.0), (0.0, 0.0, 1.0, 0.35)),
            ("", (0.0, 0.35, 1.0, 1.0), (0.0, 0.0, 1.0, 0.35)),
        ] {
            let come_in = at("ooo-entrance-wipe", side, 0.5).clip;
            assert!(near(come_in, come), "{side} in: {come_in:?}");
            let go_out = at("ooo-exit-wipe", side, 0.5).clip;
            assert!(near(go_out, go), "{side} out: {go_out:?}");
        }
    }

    #[test]
    fn what_is_not_drawn_fades_and_never_waits() {
        for preset in ["ooo-entrance-boomerang", "ooo-entrance-fade-in"] {
            assert!((at(preset, "", 0.5).opacity - 0.5).abs() < 0.01, "{preset}");
            assert_eq!(at(preset, "", 1.0), Look::SHOWN, "{preset}");
        }
        let out = at("ooo-exit-boomerang", "", 0.5);
        assert!(out.visible && (out.opacity - 0.5).abs() < 0.01);
        assert_eq!(at("ooo-exit-boomerang", "", 1.0), Look::HIDDEN);
        assert_eq!(at("ooo-entrance-appear", "", 0.01), Look::SHOWN);
        assert_eq!(at("ooo-exit-disappear", "", 0.5), Look::SHOWN);
        let runs = schedule(&[effect("ooo-emphasis-flash-bulb", "click", 1.0, 0.0)]);
        let still = object_look(&runs, &runs[0].hash, true, 0.5, AT);
        assert_eq!(still, Look::SHOWN, "emphasis stays as it is");
        // Up on the way in and out.
        assert!(at("ooo-entrance-ascend", "", 0.5).shift.1 > 0.0);
        assert!(at("ooo-exit-ascend", "", 0.5).shift.1 < 0.0);
    }

    #[test]
    fn an_emphasis_brings_no_gone_object_back() {
        let one = |preset: &str| Effect {
            hash: "one".into(),
            ..effect(preset, "click", 1.0, 0.0)
        };
        for later in [
            "ooo-emphasis-flash-bulb",
            "ooo-emphasis-blink",
            "ooo-emphasis-grow-and-shrink",
            "ooo-motionpath-right",
        ] {
            let runs = schedule(&[one("ooo-exit-fade-out"), one(later)]);
            for t in [1.0, 1.7, 5.0] {
                assert!(!object_look(&runs, "one", true, t, AT).visible, "{later}");
            }
            let runs = schedule(&[one("ooo-entrance-fade-in"), one(later)]);
            assert!(object_look(&runs, "one", false, 5.0, AT).visible, "{later}");
            // Its entrance yet to come, the object stays hidden.
            let runs = schedule(&[one(later)]);
            assert!(
                !object_look(&runs, "one", false, 0.7, AT).visible,
                "{later}"
            );
        }
    }

    #[test]
    fn an_emphasis_adds_to_what_comes_or_goes() {
        let one = |preset: &str, start: &str, duration, delay| Effect {
            hash: "one".into(),
            direction: "from-left".into(),
            ..effect(preset, start, duration, delay)
        };
        let seen = |list: &[Effect], t| object_look(&schedule(list), "one", true, t, AT);
        let grow = "ooo-emphasis-grow-and-shrink";
        for (preset, kept) in [
            ("ooo-exit-fade-out", "opacity"),
            ("ooo-exit-fly-out", "shift"),
            ("ooo-exit-wipe", "clip"),
        ] {
            let alone = seen(&[one(preset, "click", 2.0, 0.0)], 1.0);
            // Over by then, listed before or after.
            for list in [
                [one(grow, "click", 0.5, 0.0), one(preset, "with", 2.0, 0.0)],
                [one(preset, "click", 2.0, 0.0), one(grow, "with", 0.5, 0.25)],
            ] {
                assert_eq!(seen(&list, 1.0), alone, "{preset} keeps its {kept}");
            }
            // Both under way.
            let both = [one(preset, "click", 2.0, 0.0), one(grow, "with", 2.0, 0.0)];
            let look = seen(&both, 1.0);
            assert_eq!(
                look,
                Look {
                    scale: 1.5,
                    ..alone
                },
                "{preset}: both show"
            );
        }
        // A blink hides one still coming in.
        let blink = [
            one("ooo-entrance-fade-in", "click", 2.0, 0.0),
            one("ooo-emphasis-blink", "with", 1.0, 0.5),
        ];
        assert!(!seen(&blink, 0.8).visible && seen(&blink, 1.2).visible);
        assert!(seen(&blink, 1.2).opacity < 1.0, "still fading in");
    }

    fn one(preset: &str, start: &str, duration: f64, delay: f64) -> Effect {
        Effect {
            hash: "one".into(),
            ..effect(preset, start, duration, delay)
        }
    }

    fn seen(list: &[Effect], visible: bool, t: f64) -> Look {
        object_look(&schedule(list), "one", visible, t, AT)
    }

    #[test]
    fn effects_under_way_all_count_in_any_order() {
        // The first starts at a click, the other with it.
        let grow = |start| one("ooo-emphasis-grow-and-shrink", start, 2.0, 0.0);
        let blink = |start| one("ooo-emphasis-blink", start, 0.5, 0.5);
        for list in [
            [grow("click"), blink("with")],
            [blink("with"), grow("with")],
        ] {
            assert!(!seen(&list, true, 0.6).visible, "the blink's dark half");
            for t in [0.9, 1.2] {
                let look = seen(&list, true, t);
                assert!(look.visible && look.scale > 1.2, "{t}: {look:?}");
            }
        }
        let fade = |start| one("ooo-exit-fade-out", start, 2.0, 0.0);
        let appear = |start| one("ooo-entrance-appear", start, 0.0, 0.0);
        for list in [
            [fade("click"), appear("with")],
            [appear("click"), fade("with")],
        ] {
            let look = seen(&list, false, 1.0);
            assert!(
                look.visible && (look.opacity - 0.5).abs() < 0.01,
                "{look:?}"
            );
            assert!(!seen(&list, false, 3.0).visible, "gone for good");
        }
    }

    #[test]
    fn whether_it_is_there_goes_by_time_not_by_the_list() {
        let out = |start| one("ooo-exit-fade-out", start, 1.0, 3.0);
        let come = |start| one("ooo-entrance-fade-in", start, 1.0, 0.0);
        for list in [[out("with"), come("with")], [come("with"), out("with")]] {
            let there = [0.5, 3.5, 5.0].map(|t| seen(&list, false, t).visible);
            assert_eq!(there, [true, true, false]);
        }
        let out = |start| one("ooo-exit-fade-out", start, 1.0, 0.0);
        let come = |start| one("ooo-entrance-fade-in", start, 1.0, 3.0);
        for list in [[out("with"), come("with")], [come("with"), out("with")]] {
            let there = [0.5, 2.0, 3.5, 5.0].map(|t| seen(&list, true, t).visible);
            assert_eq!(there, [true, false, true, true]);
        }
        // An exit's end and an entrance's start at one moment.
        let list = [out("click"), one("ooo-entrance-fade-in", "after", 1.0, 0.0)];
        assert!(seen(&list, true, 1.5).visible && seen(&list, true, 9.0).visible);
    }

    #[test]
    fn an_exit_shows_nothing_that_is_not_there() {
        let out = || one("ooo-exit-fade-out", "click", 1.0, 0.0);
        let list = [out(), out(), one("ooo-entrance-fade-in", "click", 1.0, 0.0)];
        for t in [1.0, 1.5, 1.99] {
            assert!(!seen(&list, true, t).visible, "{t}: gone already");
        }
        for t in [0.0, 0.5, 1.5] {
            assert!(!seen(&list, false, t).visible, "{t}: not come yet");
        }
        assert!(seen(&list, false, 2.5).visible, "then it comes");
    }

    #[test]
    fn two_moments_meant_as_one_are_one() {
        // 0.1 + 0.2 is a hair past 0.3.
        let list = [
            one("ooo-exit-fade-out", "click", 0.2, 0.1),
            one("ooo-entrance-appear", "with", 0.0, 0.3),
        ];
        assert!(seen(&list, true, 1.0).visible, "the later listed counts");
    }

    #[test]
    fn a_blink_is_dark_from_its_first_moment() {
        let list = [one("ooo-emphasis-blink", "click", 1.0, 0.0)];
        let there = [0.0, 0.49, 0.5, 1.0].map(|t| seen(&list, true, t).visible);
        assert_eq!(there, [false, false, true, true]);
    }
}
