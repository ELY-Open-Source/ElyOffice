//! When each effect runs, and how its object looks meanwhile.

use std::{sync::Arc, time::Duration};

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

/// One effect placed on the clock, in ticks.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub hash: String,
    pub preset: String,
    pub class: String,
    pub direction: String,
    pub begin: i64,
    /// When what follows may start.
    pub end: i64,
    /// When its last round is over.
    over: i64,
    /// Plays on past `over`.
    pub endless: bool,
    /// One unit's time, and the wait between units.
    duration: i64,
    interval: i64,
    /// All units once.
    round: i64,
    /// 0 paragraphs, 1 words, 2 letters.
    by: u8,
    pub cells: Arc<[Cell]>,
    /// Leaves the shape's paragraphs alone.
    background: bool,
}

impl Run {
    pub fn later(self, by: f64) -> Run {
        let by = ticks(by);
        Run {
            begin: self.begin.saturating_add(by),
            end: self.end.saturating_add(by),
            over: self.over.saturating_add(by),
            ..self
        }
    }

    fn acts(&self, layer: &str) -> bool {
        acts((&self.hash, self.background), layer)
    }

    pub fn under_way(&self, t: f64) -> bool {
        let t = ticks(t);
        self.begin <= t && (self.endless || t < self.over)
    }

    /// The last round, from 0.
    fn last(&self) -> i64 {
        if self.endless {
            return i64::MAX;
        }
        let all = self.over.saturating_sub(self.begin);
        // A round without time is the only one.
        ((all - 1).checked_div_euclid(self.round)).map_or(0, |last| last.max(0))
    }

    /// The round at `t`, and when it began.
    fn round_at(&self, t: i64) -> (i64, i64) {
        let into = t.saturating_sub(self.begin);
        let now = (into.checked_div_euclid(self.round)).map_or(0, |now| now.clamp(0, self.last()));
        let from = self.begin.saturating_add(now.saturating_mul(self.round));
        (now, from)
    }

    /// Progress at `t` of what starts `lag` into each round.
    fn progress(&self, t: i64, lag: i64) -> f64 {
        let own = t.saturating_sub(self.round_at(t).1).saturating_sub(lag);
        match self.duration > 0 {
            true => own as f64 / self.duration as f64,
            false if own < 0 => -1.0,
            false => 1.0,
        }
    }

    /// When unit `at` starts, as the kernel counts.
    fn lag(&self, at: usize) -> i64 {
        self.interval.saturating_mul(at as i64 + 1)
    }

    /// When what is not cut starts: with its first unit.
    fn first(&self) -> i64 {
        // No units, no wait.
        self.lag(0).min(self.round - self.duration)
    }

    /// When it last brought or took what starts `lag` in.
    fn turn(&self, t: i64, lag: i64) -> Option<(i64, bool)> {
        let (there, act) = match self.class.as_str() {
            "entrance" => (true, lag),
            "exit" => (false, lag.saturating_add(self.duration)),
            _ => return None,
        };
        let (now, from) = self.round_at(t);
        let acts = from.saturating_add(act);
        if acts <= t {
            return Some((acts, there));
        }
        // Each round but the last ends as it began.
        (now > 0).then_some((from, !there))
    }
}

/// One layer of a slide that effects move.
#[derive(Clone, Copy, Debug)]
pub struct Target<'a> {
    pub hash: &'a str,
    /// Whether it shows before any effect.
    pub visible: bool,
    /// Where it lies, and its whole shape.
    pub own: Place,
    pub shape: Place,
}

impl Target<'_> {
    /// What `run` moves uncut, and how far out it is.
    fn uncut(&self, run: &Run) -> (Place, u8) {
        match run.hash == self.hash {
            true => (self.own, 1),
            false => (self.shape, 2),
        }
    }
}

/// Whether an effect moves `layer`: itself or its paragraph.
fn acts((effect, background): (&str, bool), layer: &str) -> bool {
    let paragraph =
        |rest: &str| (rest.strip_prefix('_')).is_some_and(|line| line.parse::<u32>().is_ok());
    (layer.strip_prefix(effect))
        .is_some_and(|rest| rest.is_empty() || (!background && paragraph(rest)))
}

/// Whether a layer shows at first: its shape's effects count.
pub fn starts_shown(effects: &[Effect], hash: &str, visible: bool) -> bool {
    (effects.iter())
        .filter(|effect| acts((&effect.hash, effect.background), hash))
        .find(|effect| matches!(effect.class.as_str(), "entrance" | "exit"))
        .filter(|effect| effect.hash != hash)
        .map_or(visible, |effect| effect.class == "exit")
}

/// Places the effects as the kernel nests them.
pub fn schedule(effects: &[Effect]) -> Vec<Run> {
    let (mut runs, mut from) = (Vec::new(), 0i64);
    let (mut end_of_all, mut all_over) = (0i64, 0i64);
    for effect in effects {
        if effect.start == "click" {
            // Nothing of a click comes before its own moment.
            end_of_all = end_of_all.max(all_over);
        }
        // Joined ones count from one start.
        if effect.start != "with" {
            from = end_of_all;
        }
        let begin = from.saturating_add(ticks(effect.delay));
        let duration = ticks(effect.duration.max(0.0));
        let interval = ticks(effect.interval.max(0.0));
        let units = interval.saturating_mul(i64::from(effect.units));
        let round = duration.saturating_add(units);
        let times = effect.repeat.unwrap_or(1.0);
        // A cast stops at the greatest number.
        let end = begin.saturating_add((round as f64 * times).round() as i64);
        // The kernel plays whole rounds, and one at least.
        let over = begin.saturating_add(round.saturating_mul((times as i64).max(1)));
        runs.push(Run {
            hash: effect.hash.clone(),
            preset: effect.preset.clone(),
            class: effect.class.clone(),
            direction: effect.direction.clone(),
            begin,
            end,
            over,
            endless: effect.repeat.is_none() && round > 0,
            duration,
            interval,
            round,
            by: effect.by,
            cells: effect.cells.clone(),
            background: effect.background,
        });
        end_of_all = end_of_all.max(end);
        all_over = all_over.max(over);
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
fn ticks(seconds: f64) -> i64 {
    (seconds * 1e6).round() as i64
}

pub fn seconds(ticks: i64) -> f64 {
    ticks as f64 / 1e6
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
    // Before and after, `turn` alone tells.
    if !(0.0..1.0).contains(&p) {
        return Look::SHOWN;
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

/// The layer's look at `t`, all under way together.
pub fn object_look(runs: &[Run], target: &Target, t: f64) -> Look {
    looks(runs, target, t, target.own, |run| {
        (run.first(), target.uncut(run))
    })
}

/// Like `object_look` for one unit of `cut`, which lies `at`.
pub fn unit_look(
    runs: &[Run],
    target: &Target,
    t: f64,
    (cut, unit, at): (&Run, usize, Place),
) -> Look {
    looks(runs, target, t, at, |run| match std::ptr::eq(run, cut) {
        true => (run.lag(unit), (at, 0)),
        false => (run.first(), target.uncut(run)),
    })
}

/// What cuts the layer at `t`, or did last.
pub fn staggered<'a>(runs: &'a [Run], hash: &str, t: f64) -> Option<&'a Run> {
    let mut all: Vec<&Run> = (runs.iter())
        .filter(|run| run.acts(hash) && !run.cells.is_empty())
        .collect();
    // The first to start cuts, of several the finest.
    all.sort_by(|a, b| a.begin.cmp(&b.begin).then(b.by.cmp(&a.by)));
    let mut cuts: Vec<&Run> = Vec::new();
    for run in all {
        // Under another it goes whole, all its time.
        if (cuts.iter()).all(|cut| !cut.endless && cut.over <= run.begin) {
            cuts.push(run);
        }
    }
    let t = ticks(t);
    cuts.into_iter().rfind(|run| run.begin <= t)
}

/// Whether a unit has a place; empty paragraphs have none.
pub fn shows((_, _, w, h, ..): &Cell) -> bool {
    *w > 0 && *h > 0
}

/// Where `cell` lies, as shares of the slide.
pub fn share((x, y, w, h, ..): Cell, slide: (f32, f32)) -> Place {
    (
        x as f32 / slide.0,
        y as f32 / slide.1,
        w as f32 / slide.0,
        h as f32 / slide.1,
    )
}

/// `clip` on the picture before `from` went `to`.
fn carried_back(clip: Place, scale: f32, (from, to): ((f32, f32), (f32, f32))) -> Place {
    let back = |cut: f32, from: f32, to: f32| from + (cut - to) / scale.max(0.001);
    // An uncut side stays uncut.
    let low = |cut: f32, from, to| if cut > 0.0 { back(cut, from, to) } else { 0.0 };
    let high = |cut: f32, from, to| if cut < 1.0 { back(cut, from, to) } else { 1.0 };
    (
        low(clip.0, from.0, to.0),
        low(clip.1, from.1, to.1),
        high(clip.2, from.0, to.0),
        high(clip.3, from.1, to.1),
    )
}

fn looks(
    runs: &[Run],
    target: &Target,
    t: f64,
    about: Place,
    of: impl Fn(&Run) -> (i64, (Place, u8)),
) -> Look {
    let now = ticks(t);
    let own = || runs.iter().filter(|run| run.acts(target.hash));
    // The latest in time, then in the list.
    let there = (own().filter_map(|run| run.turn(now, of(run).0)))
        .max_by_key(|(when, _)| *when)
        .map_or(target.visible, |(_, there)| there);
    let still = Look {
        visible: there,
        ..Look::SHOWN
    };
    let mut parts: Vec<(u8, Place, Look)> = (own().filter(|run| run.under_way(t)))
        .map(|run| {
            let (lag, (at, level)) = of(run);
            (level, at, look(run, run.progress(now, lag), at))
        })
        .collect();
    // Letters first, then what carries them, out to the shape.
    parts.sort_by_key(|(level, ..)| *level);
    let (from, mut middle) = (centre(about), centre(about));
    let mut all = still;
    for level in parts.chunk_by(|a, b| a.0 == b.0) {
        let mut one = (level.iter()).fold(Look::SHOWN, |so_far, (.., look)| so_far.with(*look));
        one.clip = carried_back(one.clip, all.scale, (from, middle));
        middle = one.carry(level[0].1, middle);
        all = all.with(one);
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
    seconds((runs.iter().map(|run| run.end.max(run.over))).fold(0, i64::max))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    const AT: Place = (0.2, 0.3, 0.4, 0.1);

    fn target(hash: &str, visible: bool) -> Target<'_> {
        Target {
            hash,
            visible,
            own: AT,
            shape: AT,
        }
    }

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
            background: false,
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
        let times: Vec<(f64, f64)> =
            (runs.iter().map(|r| (seconds(r.begin), seconds(r.end)))).collect();
        assert_eq!(times, [(0.0, 2.0), (0.5, 1.5), (2.0, 3.0), (3.0, 4.0)]);
        assert_eq!(length(&runs), 4.0);
        // Each delay counts from the same start.
        let runs = schedule(&[
            effect("ooo-entrance-zoom", "after", 1.0, 0.2),
            effect("ooo-entrance-zoom", "with", 1.0, 0.4),
            effect("ooo-entrance-zoom", "with", 1.0, 0.1),
        ]);
        let begins: Vec<f64> = runs.iter().map(|run| seconds(run.begin)).collect();
        assert_eq!(begins, [0.2, 0.4, 0.1]);
    }

    #[test]
    fn entrances_hide_before_and_rest_in_place_after() {
        let run = &schedule(&[effect("ooo-entrance-fade-in", "click", 2.0, 1.0)])[0];
        let at = |t| object_look(std::slice::from_ref(run), &target(&run.hash, false), t);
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
        let out = |t| object_look(&runs[..1], &target(&runs[0].hash, true), t);
        assert_eq!(out(0.0), Look::SHOWN);
        assert!(out(0.5).shift.1 > 0.0, "on its way down");
        assert_eq!(out(1.0), Look::HIDDEN);
        let grow = |t| object_look(&runs[1..], &target(&runs[1].hash, true), t).scale;
        assert!((grow(2.0) - 1.5).abs() < 0.01, "biggest halfway");
        assert!((grow(3.0) - 1.0).abs() < 0.01, "back after");
    }

    pub(crate) fn near(a: Place, b: Place) -> bool {
        [a.0 - b.0, a.1 - b.1, a.2 - b.2, a.3 - b.3]
            .iter()
            .all(|off| off.abs() < 1e-5)
    }

    /// A paragraph with own effects is its own layer.
    #[test]
    fn what_moves_a_shape_moves_its_paragraphs() {
        for (effect, layer, moves) in [
            ("7", "7", true),
            ("7", "7_1", true),
            ("7_1", "7_1", true),
            ("7", "71", false),
            ("7", "7_", false),
            ("7_1", "7", false),
            ("7_1", "7_12", false),
        ] {
            assert_eq!(acts((effect, false), layer), moves, "{effect} on {layer}");
            let own = effect == layer;
            assert_eq!(acts((effect, true), layer), own, "{effect}'s background");
        }
        let one = |preset: &str, hash: &str| Effect {
            hash: hash.into(),
            ..effect(preset, "click", 2.0, 0.0)
        };
        let (come, go) = ("ooo-entrance-fade-in", "ooo-exit-fade-out");
        let grow = "ooo-emphasis-grow-and-shrink";
        for (list, kernel, shown) in [
            (vec![one(come, "7"), one(go, "7_1")], true, false),
            (vec![one(go, "7"), one(come, "7_1")], false, true),
            (vec![one(go, "7_1"), one(come, "7")], true, true),
            (vec![one(grow, "7"), one(come, "7_1")], false, false),
            (vec![one(come, "8"), one(go, "7_1")], true, true),
        ] {
            assert_eq!(starts_shown(&list, "7_1", kernel), shown, "{list:?}");
        }
        // The shape grows about its own middle, not the line's.
        let line = Target {
            shape: (0.2, 0.3, 0.4, 0.5),
            ..target("7_1", true)
        };
        let grown = |hash| object_look(&schedule(&[one(grow, hash)]), &line, 1.0);
        assert!((grown("7").shift.1 + 0.1).abs() < 1e-5, "{:?}", grown("7"));
        assert_eq!((grown("7").scale, grown("7_1").scale), (1.5, 1.5));
        assert_eq!(grown("7_1").shift, (0.0, 0.0));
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

    /// Neither no time nor too much stops a show.
    #[test]
    fn a_round_without_time_and_one_without_end_are_told() {
        for (preset, there) in [("ooo-entrance-appear", true), ("ooo-exit-disappear", false)] {
            for repeat in [Some(0.0), Some(1.0), Some(3.0), None] {
                let none = Effect {
                    repeat,
                    ..effect(preset, "after", 0.0, 1.0)
                };
                let runs = schedule(&[none]);
                let seen = |t| object_look(&runs, &target(preset, !there), t).visible;
                assert_eq!(
                    [0.5, 1.0, 9.0].map(seen),
                    [!there, there, there],
                    "{repeat:?}"
                );
                assert_eq!(length(&runs), 1.0);
            }
            let many = Effect {
                repeat: Some(1e20),
                ..effect(preset, "after", 1.0, 0.0)
            };
            for by in [0.0, 5.0, -1e13, 1e13] {
                let runs = schedule(&[many.clone(), many.clone()]);
                let runs: Vec<Run> = runs.into_iter().map(|run| run.later(by)).collect();
                for t in [0.0, 0.5, 1e6, 1e13, 1e20] {
                    object_look(&runs, &target(preset, !there), t);
                }
            }
        }
    }

    fn at(preset: &str, direction: &str, t: f64) -> Look {
        let one = Effect {
            direction: direction.into(),
            ..effect(preset, "click", 1.0, 0.0)
        };
        let runs = schedule(&[one]);
        let there = preset.starts_with("ooo-exit");
        object_look(&runs, &target(preset, there), t)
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
        let still = object_look(&runs, &target(&runs[0].hash, true), 0.5);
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
                assert!(
                    !object_look(&runs, &target("one", true), t).visible,
                    "{later}"
                );
            }
            let runs = schedule(&[one("ooo-entrance-fade-in"), one(later)]);
            assert!(
                object_look(&runs, &target("one", false), 5.0).visible,
                "{later}"
            );
            // Its entrance yet to come, the object stays hidden.
            let runs = schedule(&[one(later)]);
            assert!(
                !object_look(&runs, &target("one", false), 0.7).visible,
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
        let seen = |list: &[Effect], t| object_look(&schedule(list), &target("one", true), t);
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
        object_look(&schedule(list), &target("one", visible), t)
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
