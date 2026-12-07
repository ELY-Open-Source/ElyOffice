//! Slide Show, Timer: a countdown for a slide.

use std::collections::HashSet;

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::DescriptionList,
    forms::{Choice, Input, Select, TextInput},
    overlays::Dialog as Card,
    primitives::Severity,
    theme::ControlSize,
};
use ely_lok::show;
use ely_office::prelude::*;
use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement as _, ParentElement as _,
    Styled as _, Window, div,
};

use super::{Alarm, ENDINGS, SOUNDS, Sound, Spot, Timer, length};
use crate::deck::Deck;
use crate::dialog::{Dialog, edit};
use crate::slideshow::presenter::clock;

/// The shown slide's countdown, as the dialog edits it.
pub struct Setting {
    pub tab: u64,
    /// The kernel read the slides below came from.
    read: ely_lok::Doc,
    /// The slide's kernel id, and its number from one.
    slide: (u64, usize),
    /// Every slide, as the kernel listed them then.
    slides: Vec<u64>,
    length: Entity<TextInput>,
    spot: Spot,
    /// Where it was dragged; a picked position forgets it.
    at: Option<(f32, f32)>,
    alarm: Alarm,
    /// The slide has one already.
    held: bool,
}

/// The choice that keeps a dragged place.
const DRAGGED: &str = "dragged";

/// What a new countdown offers.
const OFFERED: &str = "5:00";

const SPOTS: [(Spot, &str, &str); 4] = [
    (Spot::Top, "top", "show.timer.top"),
    (Spot::Center, "center", "show.timer.center"),
    (Spot::Bottom, "bottom", "show.timer.bottom"),
    (Spot::Corner, "corner", "show.timer.corner"),
];

/// What the dialog's buttons ask.
#[derive(Clone, Copy)]
pub(crate) enum Asked {
    This,
    All,
    Remove,
}

impl Deck {
    pub fn ask_timer(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.core.active() else {
            return;
        };
        // Queued input may turn the slide or open the masters.
        let asked = self.ask_dialog();
        self.read_for_dialog(
            (tab, asked),
            |worker, doc| {
                Ok((
                    show::design(&worker.values(doc, show::DESIGN)?)?.master_view,
                    (doc.sheets(worker)?.current, doc.slide_ids(worker)?),
                ))
            },
            move |deck, (read, seen), window, cx| deck.offer_timer((tab, read), seen, window, cx),
            cx,
        );
    }

    /// Opens the dialog for the slide the kernel shows.
    fn offer_timer(
        &mut self,
        (tab, read): (u64, ely_lok::Doc),
        (masters, (current, ids)): (bool, (usize, Vec<u64>)),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(extra) = self.tab(tab).map(|tab| &tab.extra) else {
            return;
        };
        // Masters never play.
        let Some(&slide) = ids.get(current).filter(|_| !masters) else {
            let text = Deck::text(cx, "show.score.master", &[]);
            return self.toast(text, Severity::Warning, cx);
        };
        let held = extra.timers.get(&slide).copied();
        let typed = held.map_or_else(
            || OFFERED.to_string(),
            |timer| clock(timer.length.as_secs()),
        );
        let (slides, slide) = (ids, (slide, current + 1));
        let label = Deck::text(cx, "show.timer.length", &[]);
        let field = cx.new(|cx| TextInput::new(window, cx).label(label));
        field.update(cx, |field, cx| field.set_text(typed, cx));
        let spot = held.map_or_else(Spot::default, |timer| timer.spot);
        let at = held.and_then(|timer| timer.at);
        let alarm = held.map_or_else(Alarm::default, |timer| timer.alarm);
        let setting = Setting {
            tab,
            read,
            slide,
            slides,
            length: field,
            spot,
            at,
            alarm,
            held: held.is_some(),
        };
        // Refused while another dialog is open; it says so.
        let _ = self.open_dialog(Dialog::Timer(setting), cx);
    }

    pub(crate) fn timer_asked(&mut self, asked: Asked, cx: &mut Context<Self>) {
        let Some(Dialog::Timer(setting)) = self.dialog.as_ref() else {
            return;
        };
        let (tab, read, place) = (
            setting.tab,
            setting.read.clone(),
            (setting.spot, setting.at, setting.alarm),
        );
        let names = match asked {
            Asked::All => setting.slides.clone(),
            Asked::This | Asked::Remove => vec![setting.slide.0],
        };
        let typed = setting.length.read(cx).text().to_string();
        let length = length(&typed);
        if length.is_none() && !matches!(asked, Asked::Remove) {
            // The dialog stays, to correct it.
            let text = Deck::text(cx, "show.timer.bad", &[]);
            return self.toast(text, Severity::Warning, cx);
        }
        self.dialog = None;
        cx.notify();
        let length = length.filter(|_| !matches!(asked, Asked::Remove));
        // The dialog read these slides; edits since refuse.
        self.if_unchanged(
            (tab, read),
            move |deck, cx| deck.set_timer(tab, names, length, place, cx),
            cx,
        );
    }

    /// Gives slides `names` (kernel ids) one countdown, one clock.
    pub fn set_timer(
        &mut self,
        tab: u64,
        names: Vec<u64>,
        length: Option<std::time::Duration>,
        (spot, at, alarm): (Spot, Option<(f32, f32)>, Alarm),
        cx: &mut Context<Self>,
    ) {
        let clocks = self.clocks(tab, cx);
        let id = clocks.update(cx, |clocks, _| clocks.fresh());
        let Some(extra) = self.tab_mut(tab).map(|tab| &mut tab.extra) else {
            return;
        };
        for name in names {
            // Editing a countdown leaves the focus where it was.
            let ahead = extra.timers.get(&name).is_some_and(|timer| timer.ahead);
            match length {
                Some(length) => extra.timers.insert(
                    name,
                    Timer {
                        id,
                        length,
                        spot,
                        at,
                        ahead,
                        alarm,
                    },
                ),
                None => extra.timers.remove(&name),
            };
        }
        let live: HashSet<u64> = extra.timers.values().map(|timer| timer.id).collect();
        clocks.update(cx, |clocks, cx| clocks.keep(&live, cx));
        self.mark_unsaved(tab, cx);
        cx.notify();
    }

    /// Moves a slide's countdown; its clock runs on.
    pub fn drag_timer(&mut self, tab: u64, slide: u64, at: (f32, f32), cx: &mut Context<Self>) {
        let timer = self
            .tab_mut(tab)
            .and_then(|tab| tab.extra.timers.get_mut(&slide));
        if let Some(timer) = timer.filter(|timer| timer.at != Some(at)) {
            timer.at = Some(at);
            self.mark_unsaved(tab, cx);
        }
    }

    /// Swaps which of a slide's two has the focus.
    pub fn swap_focus(&mut self, tab: u64, slide: u64, cx: &mut Context<Self>) {
        if let Some(timer) = self
            .tab_mut(tab)
            .and_then(|tab| tab.extra.timers.get_mut(&slide))
        {
            timer.ahead = !timer.ahead;
            self.mark_unsaved(tab, cx);
            cx.notify();
        }
    }

    pub fn timer_dialog(&self, setting: &Setting, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity();
        let label = |key: &str| Deck::text(cx, key, &[]);
        let mut choices: Vec<Choice> = SPOTS
            .iter()
            .map(|(_, id, key)| Choice::new(*id, label(key)))
            .collect();
        let mut picked = SPOTS
            .iter()
            .find(|(spot, ..)| *spot == setting.spot)
            .map_or(SPOTS[0].1, |found| found.1);
        if setting.at.is_some() {
            choices.push(Choice::new(DRAGGED, label("show.timer.dragged")));
            picked = DRAGGED;
        }
        let pick = this.clone();
        let select = Select::new("show-timer-spot", choices)
            .label(label("show.timer.place"))
            .selected(picked)
            .on_change(move |value, _, cx| {
                let found = SPOTS.iter().find(|(_, id, _)| *id == value.as_ref());
                edit(&pick, cx, |dialog, _| {
                    if let (Dialog::Timer(setting), Some((spot, ..))) = (dialog, found) {
                        (setting.spot, setting.at) = (*spot, None);
                    }
                })
            });
        let endings: Vec<_> = ENDINGS
            .iter()
            .map(|(_, id, key)| Choice::new(*id, label(key)))
            .collect();
        let picked = ENDINGS
            .iter()
            .find(|(ending, ..)| *ending == setting.alarm.ending)
            .map_or("", |found| found.1);
        let pick = this.clone();
        let effect = Select::new("show-timer-effect", endings)
            .label(label("show.timer.effect"))
            .selected(picked)
            .on_change(move |value, _, cx| {
                let found = ENDINGS.iter().find(|(_, id, _)| *id == value.as_ref());
                edit(&pick, cx, |dialog, _| {
                    if let (Dialog::Timer(setting), Some((ending, ..))) = (dialog, found) {
                        setting.alarm.ending = *ending;
                    }
                })
            });
        let sounds: Vec<_> = SOUNDS
            .iter()
            .map(|(_, id, key)| Choice::new(*id, label(key)))
            .collect();
        let picked = SOUNDS
            .iter()
            .find(|(sound, ..)| *sound == setting.alarm.sound)
            .map_or("", |found| found.1);
        let pick = this.clone();
        let sound = Select::new("show-timer-sound", sounds)
            .label(label("show.timer.sound"))
            .selected(picked)
            .on_change(move |value, _, cx| {
                let found = SOUNDS.iter().find(|(_, id, _)| *id == value.as_ref());
                edit(&pick, cx, |dialog, _| {
                    if let (Dialog::Timer(setting), Some((sound, ..))) = (dialog, found) {
                        setting.alarm.sound = *sound;
                    }
                })
            });
        let (trial, tab, chosen) = (this.clone(), setting.tab, setting.alarm.sound);
        let listen = Button::new("show-timer-listen", label("show.timer.listen"))
            .size(ControlSize::Sm)
            .disabled(chosen == Sound::None)
            .on_click(move |_, _, cx| {
                trial.update(cx, |deck, cx| {
                    deck.clocks(tab, cx)
                        .update(cx, |clocks, cx| clocks.listen(chosen, cx))
                })
            });
        let closing = this.clone();
        let dismiss = move |_: &mut Window, cx: &mut App| {
            closing.update(cx, |deck, cx| {
                deck.dialog = None;
                cx.notify();
            })
        };
        let title = Deck::text(
            cx,
            "show.timer.title",
            &[("number", &setting.slide.1.to_string())],
        );
        let apply = |id: &'static str, key: &str, asked: Asked, variant| {
            let (this, label) = (this.clone(), label(key));
            move |_| {
                Button::new(id, label)
                    .variant(variant)
                    .on_click(move |_, _, cx| {
                        this.update(cx, |deck, cx| deck.timer_asked(asked, cx))
                    })
            }
        };
        let fields = DescriptionList::new()
            .item(
                label("show.timer.length"),
                div().w_full().max_w_64().child(Input::new(&setting.length)),
            )
            .item(label("show.timer.place"), select)
            .item(label("show.timer.effect"), effect)
            .item(
                label("show.timer.sound"),
                div().flex().gap_2().child(sound).child(listen),
            );
        let card = Card::new("show-timer", title, dismiss)
            .detail(label("show.timer.detail"))
            .child(fields)
            .action(ely_office::cancel(cx));
        let card = match setting.held {
            true => card.action(apply(
                "show-timer-remove",
                "show.timer.remove",
                Asked::Remove,
                ButtonVariant::Secondary,
            )),
            false => card,
        };
        card.action(apply(
            "show-timer-all",
            "show.score.all",
            Asked::All,
            ButtonVariant::Secondary,
        ))
        .action(apply(
            "show-timer-this",
            "show.score.this",
            Asked::This,
            ButtonVariant::Primary,
        ))
        .into_any_element()
    }
}
