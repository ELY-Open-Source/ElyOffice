//! The Slide Show menu and a running show's keys.

use ely_gpui_component::{primitives::IconName, shell::StatusBarItem};
use ely_office::present::{DIGITS, Step, step};
use ely_ui::commands;
use gpui::{
    App, Context, Div, InteractiveElement as _, KeyBinding, Keystroke, Menu, MenuItem, actions,
};

use super::Show;
use crate::deck::Deck;

actions!(
    show,
    [
        StartShow,
        StartShowHere,
        StartConsole,
        CheckShow,
        LiveScoreboard,
        SlideTimer
    ]
);

/// The Slide Show menu.
pub fn menu(cx: &App) -> Menu {
    let label = |key: &str| Deck::text(cx, key, &[]);
    Menu::new(label("menu.play")).items([
        MenuItem::action(label("show.play.from_start"), StartShow),
        MenuItem::action(label("show.play.from_here"), StartShowHere),
        MenuItem::action(label("show.play.console"), StartConsole),
        MenuItem::separator(),
        MenuItem::action(label("show.score.menu"), LiveScoreboard),
        MenuItem::action(label("show.timer.menu"), SlideTimer),
        MenuItem::action(label("show.check.menu"), CheckShow),
    ])
}

/// PowerPoint's status bar button: show from this slide.
pub fn present_button(cx: &mut Context<Deck>) -> StatusBarItem {
    let deck = cx.entity();
    StatusBarItem::new("show-present")
        .icon(IconName::Play)
        .label(Deck::text(cx, "show.play.present", &[]))
        .tooltip(Deck::text(cx, "show.play.from_here", &[]))
        .on_click(move |_, _, cx| deck.update(cx, |deck, cx| deck.start_show(true, cx)))
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("f5", StartShow, Some(commands::CONTEXT)),
        KeyBinding::new("shift-f5", StartShowHere, Some(commands::CONTEXT)),
    ]);
}

pub fn bind(root: Div, cx: &mut Context<Deck>) -> Div {
    root.on_action(cx.listener(|deck, _: &StartShow, _, cx| deck.start_show(false, cx)))
        .on_action(cx.listener(|deck, _: &StartShowHere, _, cx| deck.start_show(true, cx)))
        .on_action(cx.listener(|deck, _: &StartConsole, _, cx| deck.start_console(cx)))
        .on_action(cx.listener(|deck, _: &CheckShow, _, cx| deck.check_show(cx)))
        .on_action(cx.listener(|deck, _: &LiveScoreboard, _, cx| deck.ask_scoreboard(cx)))
        .on_action(cx.listener(|deck, _: &SlideTimer, window, cx| deck.ask_timer(window, cx)))
}

impl Show {
    /// Show keys; true when taken.
    pub fn key(&mut self, keystroke: &Keystroke, cx: &mut Context<Self>) -> bool {
        let Some(step) = step(keystroke, &self.typed) else {
            return self.own_key(keystroke, cx);
        };
        match step {
            Step::Next => self.next(cx),
            Step::Previous => self.previous(cx),
            Step::First => self.jump(1, cx),
            Step::Last => {
                let last = (0..self.slides.len())
                    .rev()
                    .find(|at| !self.slides[*at].hidden);
                self.jump(last.map_or(0, |at| at + 1), cx);
            }
            Step::Jump(number) => self.jump(number, cx),
            Step::Digit(digit) => {
                if self.typed.len() < DIGITS {
                    self.typed.push(digit);
                    cx.notify();
                }
            }
            Step::Clear => {
                self.typed.clear();
                cx.notify();
            }
            Step::Black => self.toggle_black(cx),
            Step::Laser => self.toggle_laser(cx),
            Step::Close => self.close(cx),
        }
        true
    }

    /// The scoreboard's and timer's keys, which only ElyShow has.
    fn own_key(&mut self, keystroke: &Keystroke, cx: &mut Context<Self>) -> bool {
        let held = &keystroke.modifiers;
        if held.platform || held.control || held.alt || held.function {
            return false;
        }
        match keystroke.key.as_str() {
            "s" => self.cycle_scores(cx),
            "t" => self.toggle_timer(cx),
            "r" => self.reset_timer(cx),
            "f" => self.swap_focus(cx),
            _ => return false,
        }
        true
    }
}
