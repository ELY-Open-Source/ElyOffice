//! Where a show stands, and where each key takes it.

use ely_lok::show::{Effect, ShowSlide};

use crate::preview::timeline::{Run, length, schedule};

/// Effects in click groups; group 0 runs on entry.
pub fn groups(effects: &[Effect]) -> Vec<Vec<Effect>> {
    let mut groups = vec![Vec::new()];
    for effect in effects {
        if effect.start == "click" {
            groups.push(Vec::new());
        }
        groups.last_mut().expect("one group").push(effect.clone());
    }
    groups
}

/// A slide and its clicks done, or the end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Slide { part: usize, clicks: usize },
    End,
}

/// The next place on a click.
pub fn next(slides: &[ShowSlide], place: Place) -> Place {
    match place {
        Place::Slide { part, clicks } if clicks + 1 < groups(&slides[part].effects).len() => {
            Place::Slide {
                part,
                clicks: clicks + 1,
            }
        }
        Place::Slide { part, .. } => after(slides, part),
        Place::End => Place::End,
    }
}

/// The first shown slide after `part`, or the end.
pub fn after(slides: &[ShowSlide], part: usize) -> Place {
    (part + 1..slides.len())
        .find(|at| !slides[*at].hidden)
        .map_or(Place::End, |part| Place::Slide { part, clicks: 0 })
}

/// The previous slide, fully built; the first stays.
pub fn previous(slides: &[ShowSlide], place: Place) -> Place {
    let from = match place {
        Place::Slide { part, .. } => part,
        Place::End => slides.len(),
    };
    let built = |part: usize| Place::Slide {
        part,
        clicks: groups(&slides[part].effects).len() - 1,
    };
    match (0..from).rev().find(|at| !slides[*at].hidden) {
        Some(part) => built(part),
        None => place,
    }
}

/// Runs from entry: group `n` starts at `started[n]` seconds.
pub fn runs(effects: &[Effect], started: &[f64]) -> Vec<Run> {
    (groups(effects).iter().zip(started))
        .flat_map(|(group, at)| schedule(group).into_iter().map(move |run| run.later(*at)))
        .collect()
}

/// When each group up to `clicks` began, all over.
pub fn built(effects: &[Effect], clicks: usize) -> Vec<f64> {
    let groups = groups(effects);
    let lengths: Vec<f64> = (groups.iter().take(clicks + 1))
        .map(|group| length(&schedule(group)))
        .collect();
    let mut next = -1.0 - lengths.iter().sum::<f64>();
    (lengths.into_iter())
        .map(|length| {
            let start = next;
            next += length;
            start
        })
        .collect()
}

/// A click group starts now or once all before end.
pub fn click_at(effects: &[Effect], clicks: &[f64], now: f64) -> f64 {
    let before = clicks.iter().copied().fold(now, f64::max);
    length(&runs(effects, clicks)).max(before)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preview::timeline;
    use ely_lok::show::Transition;

    fn effect(start: &str) -> Effect {
        Effect {
            preset: "ooo-entrance-fade-in".into(),
            label: String::new(),
            class: "entrance".into(),
            target: Some(0),
            hash: start.into(),
            start: start.into(),
            duration: 1.0,
            delay: 0.0,
            direction: String::new(),
            repeat: Some(1.0),
            interval: 0.0,
            background: false,
            by: 0,
            units: 0,
            cells: Default::default(),
        }
    }

    fn slide(hidden: bool, effects: Vec<Effect>) -> ShowSlide {
        ShowSlide {
            hidden,
            notes: String::new(),
            transition: Transition {
                preset: String::new(),
                duration: 0.0,
                auto: false,
                time: 0.0,
            },
            effects,
            media: Vec::new(),
        }
    }

    fn one(start: &str, class: &str, hash: &str, times: (f64, f64, Option<f64>)) -> Effect {
        let (delay, duration, repeat) = times;
        Effect {
            preset: format!(
                "ooo-{class}-fade-{}",
                if class == "exit" { "out" } else { "in" }
            ),
            class: class.into(),
            hash: hash.into(),
            delay,
            duration,
            repeat,
            ..effect(start)
        }
    }

    /// A show clicked as early as can be.
    fn hurried(list: &[Effect]) -> Vec<Run> {
        let mut clicks = vec![0.0];
        while clicks.len() < groups(list).len() {
            clicks.push(click_at(list, &clicks, 0.0));
        }
        runs(list, &clicks)
    }

    #[test]
    fn a_hurried_show_is_its_preview() {
        let counts = [Some(0.0), Some(0.5), Some(1.0), Some(1.5), None];
        let delays = [-0.25, 0.0, 0.3];
        let mut tried = 0;
        for (first, second) in counts.iter().flat_map(|a| counts.map(|b| (*a, b))) {
            for at in 0..27 {
                let late = [delays[at % 3], delays[at / 3 % 3], delays[at / 9]];
                let [click, with, after] = late;
                let letters = Effect {
                    interval: 0.2,
                    by: 2,
                    units: 3,
                    ..one("with", "entrance", "other", (with, 0.1, second))
                };
                let list = [
                    one("click", "exit", "one", (0.0, 1.0, first)),
                    one("click", "entrance", "one", (click, 0.25, second)),
                    letters,
                    one("after", "exit", "one", (after, 0.4, first)),
                    one("after", "entrance", "one", (0.0, 0.3, second)),
                    one("click", "exit", "one", (click, 0.5, Some(1.0))),
                ];
                assert_eq!(
                    schedule(&list),
                    hurried(&list),
                    "{first:?} and {second:?}, late by {late:?}"
                );
                tried += 1;
            }
        }
        assert_eq!(tried, 675);
    }

    /// The second click comes once the half round is whole.
    #[test]
    fn what_a_click_brings_back_stays_in_both() {
        let target = timeline::Target {
            hash: "one",
            visible: true,
            own: (0.0, 0.0, 1.0, 1.0),
            shape: (0.0, 0.0, 1.0, 1.0),
        };
        let gone = one("click", "exit", "one", (0.0, 1.0, Some(0.5)));
        let early = one("click", "entrance", "other", (-0.25, 0.1, Some(1.0)));
        for rest in [
            vec![one("click", "entrance", "one", (0.0, 0.25, Some(1.0)))],
            vec![
                early,
                one("after", "entrance", "one", (0.0, 0.25, Some(1.0))),
            ],
        ] {
            let list: Vec<Effect> = [gone.clone()].into_iter().chain(rest).collect();
            for runs in [timeline::previewed(&list), hurried(&list)] {
                assert!(timeline::object_look(&runs, &target, 9.0).visible);
            }
        }
    }

    #[test]
    fn with_and_after_join_the_click_before() {
        let sizes = |effects: &[Effect]| groups(effects).iter().map(Vec::len).collect::<Vec<_>>();
        assert_eq!(sizes(&[]), [0]);
        assert_eq!(sizes(&[effect("with"), effect("click")]), [1, 1]);
        assert_eq!(
            sizes(&[effect("click"), effect("after"), effect("click")]),
            [0, 2, 1]
        );
    }

    #[test]
    fn clicks_play_effects_then_skip_hidden_slides_to_the_end() {
        let deck = [
            slide(false, vec![effect("click")]),
            slide(true, Vec::new()),
            slide(false, Vec::new()),
        ];
        let mut place = Place::Slide { part: 0, clicks: 0 };
        let mut seen = Vec::new();
        for _ in 0..4 {
            place = next(&deck, place);
            seen.push(place);
        }
        assert_eq!(
            seen,
            [
                Place::Slide { part: 0, clicks: 1 },
                Place::Slide { part: 2, clicks: 0 },
                Place::End,
                Place::End
            ]
        );
        assert_eq!(
            previous(&deck, Place::End),
            Place::Slide { part: 2, clicks: 0 }
        );
        assert_eq!(
            previous(&deck, Place::Slide { part: 2, clicks: 0 }),
            Place::Slide { part: 0, clicks: 1 },
            "back to a built slide, past the hidden one"
        );
        let first = Place::Slide { part: 0, clicks: 0 };
        assert_eq!(previous(&deck, first), first);
    }

    #[test]
    fn a_quick_click_waits_for_the_groups_and_transition_before() {
        let long = |start| Effect {
            duration: 10.0,
            ..effect(start)
        };
        let effects = [long("click"), long("click")];
        assert_eq!(click_at(&effects, &[0.0], 0.1), 0.1, "nothing runs yet");
        assert_eq!(
            click_at(&effects, &[0.0, 0.1], 0.2),
            10.1,
            "after the first"
        );
        assert_eq!(click_at(&effects, &[2.0], 0.5), 2.0, "after the transition");
    }

    #[test]
    fn each_group_runs_from_its_own_click() {
        let effects = [effect("with"), effect("click"), effect("after")];
        let times: Vec<(f64, f64)> = runs(&effects, &[0.0, 5.0])
            .iter()
            .map(|r| (timeline::seconds(r.begin), timeline::seconds(r.end)))
            .collect();
        assert_eq!(times, [(0.0, 1.0), (5.0, 6.0), (6.0, 7.0)]);
    }

    /// The later in the list counts, whenever the click came.
    #[test]
    fn what_comes_and_goes_at_one_moment_is_gone() {
        let come = Effect {
            hash: "one".into(),
            duration: 0.25,
            interval: 0.5,
            units: 2,
            by: 2,
            ..effect("click")
        };
        let away = Effect {
            hash: "one".into(),
            preset: "ooo-exit-fade-out".into(),
            class: "exit".into(),
            ..effect("with")
        };
        let all = (0.0, 0.0, 1.0, 1.0);
        let target = timeline::Target {
            hash: "one",
            visible: false,
            own: all,
            shape: all,
        };
        for click in [0.1, 0.1000008] {
            let runs = runs(&[come.clone(), away.clone()], &[0.0, click]);
            let second = timeline::unit_look(&runs, &target, 9.0, (&runs[0], 1, all));
            assert!(!second.visible, "clicked at {click}");
        }
    }

    #[test]
    fn a_slide_gone_back_to_keeps_its_clicks_in_order() {
        let one = |preset: &str, start: &str, delay| Effect {
            preset: format!("ooo-{preset}"),
            class: preset.split('-').next().expect("a class").into(),
            hash: "one".into(),
            delay,
            ..effect(start)
        };
        let after = |list: &[Effect], visible| {
            let runs = runs(list, &built(list, 1));
            let all = (0.0, 0.0, 1.0, 1.0);
            let target = timeline::Target {
                hash: "one",
                visible,
                own: all,
                shape: all,
            };
            timeline::object_look(&runs, &target, 0.0)
        };
        // The first group ends late; the click still counts.
        let (come, go) = ("entrance-fade-in", "exit-fade-out");
        assert!(!after(&[one(come, "with", 2.0), one(go, "click", 0.0)], false).visible);
        assert!(after(&[one(go, "with", 2.0), one(come, "click", 0.0)], true).visible);
        let slow = |start| Effect {
            delay: 600_000.0,
            ..effect(start)
        };
        let effects = [slow("click"), slow("click"), slow("click")];
        let starts = built(&effects, 2);
        assert_eq!(starts.len(), 3);
        assert!(length(&runs(&effects, &starts)) <= 0.0, "all long done");
    }
}
