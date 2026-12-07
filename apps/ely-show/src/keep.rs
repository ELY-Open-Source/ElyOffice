//! Countdowns and scoreboards travel inside the saved deck.

use std::{
    collections::{HashMap, HashSet},
    io,
    path::Path,
    time::Duration,
};

use ely_gpui_component::primitives::Severity;
use ely_ipc::Worded;
use ely_office::{Finish, prelude::*};
use gpui::{AppContext as _, Context};

use crate::deck::Deck;
use crate::extra::Extra;
use crate::slideshow::scoreboard::{Ask, Source, ask_table, renamed};
use crate::slideshow::timer::{Alarm, Clocks, ENDINGS, Ending, Mute, SOUNDS, Sound, Spot, Timer};

mod package;

use package::Found;

/// What one slide keeps, by its place in the deck.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub at: usize,
    pub score: Option<Source>,
    pub timer: Option<Timer>,
}

/// Scoreboards and countdowns by slide id.
type Marks = (HashMap<u64, Source>, HashMap<u64, Timer>);

/// A tab's kept data, beside what its file holds.
#[derive(Default)]
pub struct Kept {
    saved: Marks,
    /// What the save under way holds; saved once it lands.
    saving: Marks,
    /// Another program's zip comment, which saves keep.
    theirs: Option<Vec<u8>>,
}

/// The formats that are zip packages ElyShow can mark.
const MARKED: [&str; 2] = ["pptx", "odp"];

/// What slides `ids` hold, by their place.
fn placed(ids: &[u64], scores: &HashMap<u64, Source>, timers: &HashMap<u64, Timer>) -> Vec<Held> {
    (ids.iter().enumerate())
        .filter_map(|(at, id)| {
            let (score, timer) = (scores.get(id).cloned(), timers.get(id).copied());
            (score.is_some() || timer.is_some()).then_some(Held { at, score, timer })
        })
        .collect()
}

/// What tab `extra` holds now.
fn marks(extra: &Extra) -> Marks {
    (extra.scoreboards.clone(), extra.timers.clone())
}

impl Deck {
    /// Reads what the opened file of tab `id` keeps.
    pub fn read_kept(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(tab) = self.tab_mut(id) else {
            return;
        };
        // The load's own step read them: nothing moved since.
        tab.extra.slide_ids = tab.parts.clone();
        tab.extra.live = Some((tab.doc.clone(), tab.parts.iter().copied().collect()));
        let Some(path) = tab.session.path().map(Path::to_path_buf) else {
            return;
        };
        // Only the file's tail is read, before any save.
        let held = match package::read(&path) {
            Ok(Found::Ours(held)) => held,
            Ok(Found::Nothing) => return,
            Ok(Found::Theirs(comment)) => {
                log::info!(
                    "show: tab {id}'s file has another program's zip comment; saves keep it"
                );
                if let Some(tab) = self.tab_mut(id) {
                    tab.extra.kept.theirs = Some(comment);
                }
                return;
            }
            Err(error) => {
                log::warn!(
                    "show: tab {id}'s countdowns and scoreboards did not read: {}",
                    ely_lok::logged(&error)
                );
                let text = Deck::text(cx, "show.keep.unread", &[("error", &error.to_string())]);
                return self.toast(text, Severity::Warning, cx);
            }
        };
        log::info!(
            "show: tab {id}'s file keeps {} slides' countdowns or scoreboards",
            held.len()
        );
        let last = held
            .iter()
            .filter_map(|held| held.timer)
            .map(|timer| timer.id)
            .max();
        if let Some(last) = last {
            let clocks = self.clocks(id, cx);
            clocks.update(cx, |clocks, _| clocks.taken(last));
        }
        let Some(extra) = self.tab_mut(id).map(|tab| &mut tab.extra) else {
            return;
        };
        for held in held {
            let Some(&slide) = extra.slide_ids.get(held.at) else {
                log::warn!(
                    "show: tab {id}'s file keeps data for slide {}, which it lacks",
                    held.at + 1
                );
                continue;
            };
            if let Some(score) = held.score {
                extra.scoreboards.insert(slide, score);
            }
            if let Some(timer) = held.timer {
                extra.timers.insert(slide, timer);
            }
        }
        extra.kept.saved = marks(extra);
    }

    /// A hidden tab's slide ids, read after its edits.
    pub fn follow_ids(&mut self, id: u64, rev: u64, cx: &mut Context<Self>) {
        let Some(tab) = self
            .tab_mut(id)
            .filter(|tab| tab.extra.ids_rev != Some(rev))
        else {
            return;
        };
        tab.extra.ids_rev = Some(rev);
        let doc = tab.doc.clone();
        self.read_for_tab(
            id,
            &doc,
            |worker, doc| Ok((worker.now(doc)?, doc.slide_ids(worker)?)),
            // Only the live set moves; the list keeps its ids.
            move |deck: &mut Self, read, cx| match read {
                Ok((at, ids)) => deck.see_live(id, at, ids.into_iter().collect(), cx),
                Err(error) => deck.engine_failed(&error.to_string(), cx),
            },
            cx,
        );
    }

    /// The list read just now names the live slides.
    pub fn follow_read(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(extra) = self.tab(id).map(|tab| &tab.extra) else {
            return;
        };
        if let Some(at) = extra.read_at.clone() {
            let ids = extra.slide_ids.iter().copied().collect();
            self.see_live(id, at, ids, cx);
        }
    }

    /// Slides `ids` live at `at`; a gone slide's clock waits.
    pub fn see_live(
        &mut self,
        id: u64,
        at: ely_lok::Doc,
        ids: HashSet<u64>,
        cx: &mut Context<Self>,
    ) {
        let Some(extra) = self.tab_mut(id).map(|tab| &mut tab.extra) else {
            return;
        };
        // Reads land out of order; the newest document wins.
        if extra
            .live
            .as_ref()
            .is_some_and(|(seen, _)| seen.newer_than(&at))
        {
            return;
        }
        let gone: HashSet<u64> = (extra.timers.iter())
            .filter(|(slide, _)| !ids.contains(slide))
            .map(|(_, timer)| timer.id)
            .collect();
        extra.live = Some((at, ids));
        if let Some(clocks) = extra.clocks.clone() {
            clocks.update(cx, |clocks, cx| clocks.hold(&gone, cx));
        }
    }

    /// Tab `id`'s clocks, made at first need.
    pub fn clocks(&mut self, id: u64, cx: &mut Context<Self>) -> gpui::Entity<Clocks> {
        if let Some(clocks) = self.tab(id).and_then(|tab| tab.extra.clocks.clone()) {
            return clocks;
        }
        let clocks = cx.new(|_| Clocks::default());
        cx.observe(&clocks, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&clocks, |deck, _, Mute(reason), cx| {
            let text = Deck::text(cx, "show.timer.sound_failed", &[("reason", reason)]);
            deck.toast(text, Severity::Warning, cx);
        })
        .detach();
        if let Some(tab) = self.tab_mut(id) {
            tab.extra.clocks = Some(clocks.clone());
        }
        clocks
    }

    /// A change of ElyShow's own leaves the deck unsaved.
    pub fn mark_unsaved(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(tab) = self.tab_mut(id) {
            // By slide id: moving a slide is the kernel's edit.
            let kept = &tab.extra.kept;
            let saved = if tab.exporting {
                &kept.saving
            } else {
                &kept.saved
            };
            // Gone slides' entries stay; the kernel reports the delete.
            if marks(&tab.extra) != *saved {
                tab.session.edit();
                cx.notify();
            }
        }
    }

    /// The kernel's undo to saved does not undo ours.
    pub fn stay_unsaved(&mut self, id: u64, cx: &mut Context<Self>) {
        let saved = self
            .tab(id)
            .is_some_and(|tab| tab.session.state() == ely_files::SaveState::Saved);
        if saved {
            self.mark_unsaved(id, cx);
        }
    }

    /// What saving tab `id` adds to the bytes.
    pub fn keeping(
        &mut self,
        id: u64,
        format: &str,
        ask: Ask,
        cx: &mut Context<Self>,
    ) -> Option<Finish<Deck>> {
        let tab = self.tab_mut(id)?;
        let (scores, timers) = marks(&tab.extra);
        tab.extra.kept.saving = (scores.clone(), timers.clone());
        let theirs = tab.extra.kept.theirs.clone();
        if !MARKED.contains(&format) {
            if !scores.is_empty() || !timers.is_empty() {
                let text = Deck::text(cx, "show.keep.format", &[("format", format)]);
                self.toast(text, Severity::Warning, cx);
            }
            return None;
        }
        // The slides' order as the kernel exports them.
        Some(Box::new(move |worker, doc, bytes| {
            let held = placed(&doc.slide_ids(worker)?, &scores, &timers);
            match (held.is_empty(), theirs) {
                (true, None) => Ok(bytes),
                (true, Some(theirs)) => package::attach(bytes, &theirs),
                // Theirs is never written over: the save fails.
                (false, Some(_)) => Err(Worded::error(
                    io::ErrorKind::InvalidData,
                    "show.keep.theirs",
                    &[],
                )),
                (false, None) => package::seal(bytes, &renamed(held, ask)),
            }
        }))
    }

    /// Tab `id`'s save landed with what it kept.
    pub fn kept_landed(&mut self, id: u64) {
        if let Some(kept) = self.tab_mut(id).map(|tab| &mut tab.extra.kept) {
            kept.saved = std::mem::take(&mut kept.saving);
        }
    }

    /// A countdown or scoreboard changed after the save took them.
    pub fn kept_changed(&self, id: u64) -> bool {
        self.tab(id)
            .is_some_and(|tab| marks(&tab.extra) != tab.extra.kept.saving)
    }

    /// [`Deck::keeping`], asking the running ElyTable.
    pub fn finish_save(
        &mut self,
        id: u64,
        format: &str,
        cx: &mut Context<Self>,
    ) -> Option<Finish<Deck>> {
        self.keeping(id, format, ask_table, cx)
    }
}

/// The words a spot is kept as.
const SPOTS: [(Spot, &str); 4] = [
    (Spot::Top, "top"),
    (Spot::Center, "center"),
    (Spot::Bottom, "bottom"),
    (Spot::Corner, "corner"),
];

fn invalid(what: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("unreadable kept {what}"),
    )
}

fn written(held: &[Held]) -> serde_json::Value {
    let slides: Vec<_> = held
        .iter()
        .map(|held| {
            let score = held.score.as_ref().map(|score| {
                serde_json::json!({ "path": score.path, "name": score.name, "sheet": score.sheet })
            });
            let timer = held.timer.map(|timer| {
                let spot = SPOTS
                    .iter()
                    .find(|(spot, _)| *spot == timer.spot)
                    .map(|(_, word)| *word);
                let ending = ENDINGS
                    .iter()
                    .find(|(ending, ..)| *ending == timer.alarm.ending)
                    .map(|found| found.1);
                let sound = SOUNDS
                    .iter()
                    .find(|(sound, ..)| *sound == timer.alarm.sound)
                    .map(|found| found.1);
                serde_json::json!({
                    "id": timer.id, "seconds": timer.length.as_secs(), "spot": spot, "at": timer.at,
                    "ahead": timer.ahead, "ending": ending, "sound": sound,
                })
            });
            serde_json::json!({ "slide": held.at, "score": score, "timer": timer })
        })
        .collect();
    serde_json::json!({ "version": 1, "slides": slides })
}

fn parsed(value: &serde_json::Value) -> io::Result<Vec<Held>> {
    if value["version"] != 1 {
        return Err(invalid("version"));
    }
    let slides = value["slides"]
        .as_array()
        .ok_or_else(|| invalid("slides"))?;
    slides.iter().map(slide).collect()
}

fn slide(value: &serde_json::Value) -> io::Result<Held> {
    let at = value["slide"].as_u64().ok_or_else(|| invalid("slide"))? as usize;
    let score = match &value["score"] {
        serde_json::Value::Null => None,
        score => {
            let word = |key: &str| {
                score[key]
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| invalid("scoreboard"))
            };
            let path = match &score["path"] {
                serde_json::Value::Null => None,
                _ => Some(word("path")?),
            };
            // ElyTable's key dies with it: found again.
            Some(Source {
                book: String::new(),
                path,
                name: word("name")?,
                sheet: word("sheet")?,
            })
        }
    };
    let timer = match &value["timer"] {
        serde_json::Value::Null => None,
        timer => {
            let number = |key: &str| timer[key].as_u64().ok_or_else(|| invalid("countdown"));
            let spot = SPOTS
                .iter()
                .find(|(_, word)| timer["spot"] == *word)
                .map(|(spot, _)| *spot);
            let at = match &timer["at"] {
                serde_json::Value::Null => None,
                at => {
                    let share =
                        |n: usize| at[n].as_f64().filter(|share| (0.0..=1.0).contains(share));
                    let (x, y) = share(0)
                        .zip(share(1))
                        .ok_or_else(|| invalid("countdown place"))?;
                    Some((x as f32, y as f32))
                }
            };
            let ahead = match &timer["ahead"] {
                // Files saved before focus existed have none.
                serde_json::Value::Null => false,
                ahead => ahead.as_bool().ok_or_else(|| invalid("countdown focus"))?,
            };
            // Files saved before alarms existed have none.
            let ending = match &timer["ending"] {
                serde_json::Value::Null => Ending::Nothing,
                word => ENDINGS
                    .iter()
                    .find(|(_, kept, _)| word == kept)
                    .map(|found| found.0)
                    .ok_or_else(|| invalid("countdown effect"))?,
            };
            let sound = match &timer["sound"] {
                serde_json::Value::Null => Sound::None,
                word => SOUNDS
                    .iter()
                    .find(|(_, kept, _)| word == kept)
                    .map(|found| found.0)
                    .ok_or_else(|| invalid("countdown sound"))?,
            };
            Some(Timer {
                id: number("id")?,
                length: Duration::from_secs(number("seconds")?),
                spot: spot.ok_or_else(|| invalid("countdown spot"))?,
                at,
                ahead,
                alarm: Alarm { ending, sound },
            })
        }
    };
    Ok(Held { at, score, timer })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_reads_back_without_elytables_key() {
        let score = Source {
            book: "7:0".into(),
            path: None,
            name: "Game".into(),
            sheet: "S 1".into(),
        };
        let timer = Timer {
            id: 3,
            length: Duration::from_secs(90),
            spot: Spot::Corner,
            at: Some((0.25, 0.5)),
            ahead: true,
            alarm: Alarm {
                ending: Ending::Balloons,
                sound: Sound::Fanfare,
            },
        };
        let held = vec![
            Held {
                at: 0,
                score: Some(score.clone()),
                timer: None,
            },
            Held {
                at: 4,
                score: None,
                timer: Some(timer),
            },
        ];
        let read = parsed(&written(&held)).expect("reads");
        assert_eq!(
            read[0].score,
            Some(Source {
                book: String::new(),
                ..score
            })
        );
        assert_eq!(read[1], held[1]);
        for (spot, _) in SPOTS {
            let held = [Held {
                at: 0,
                score: None,
                timer: Some(Timer { spot, ..timer }),
            }];
            assert_eq!(parsed(&written(&held)).expect("reads"), held);
        }
        let mut broken = written(&held);
        broken["slides"][1]["timer"]["spot"] = "middle".into();
        assert!(parsed(&broken).is_err(), "refused, not guessed");
    }
}
