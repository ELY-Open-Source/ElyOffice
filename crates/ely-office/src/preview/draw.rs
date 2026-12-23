//! Draws the preview: the pages, and the settings beside.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    documents::source,
    forms::{Choice, Input, NumberInput, Select},
    primitives::Image,
    theme::{ActiveTheme as _, ControlSize, Elevation, TextSize},
    typography::tabular,
};
use ely_platform::{
    print::pages::{Subset, sheets},
    settings::Sides,
};
use gpui::{
    AnyElement, App, Context, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    ObjectFit, ParentElement as _, Render, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _,
};

use super::panel::{Panel, Way};
use crate::text;

const SUBSETS: [(Subset, &str); 3] = [
    (Subset::All, "all"),
    (Subset::Odd, "odd"),
    (Subset::Even, "even"),
];

/// Changes the panel and shows it again.
pub(super) fn set(panel: &Entity<Panel>, cx: &mut App, change: impl FnOnce(&mut Panel)) {
    panel.update(cx, |panel, cx| {
        if panel.sending {
            return;
        }
        change(panel);
        panel.said = None;
        panel.refit(cx);
        cx.notify();
    });
}

fn note(said: SharedString, bad: bool, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    div()
        .text_size(cx.theme().text_size(TextSize::Sm))
        .text_color(if bad { colors.danger } else { colors.fg_muted })
        .child(said)
}

fn row(label: SharedString, control: impl IntoElement, cx: &App) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(note(label, false, cx))
        .child(control)
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let picked = self.picked(cx);
        let theme = cx.theme();
        let border = theme.colors.border;
        div()
            .flex()
            .size_full()
            .border_1()
            .border_color(border)
            .overflow_hidden()
            .child(self.desk(&picked, cx))
            .child(
                div()
                    .flex_none()
                    .w(theme.sidebar_width(false))
                    .flex()
                    .flex_col()
                    .border_l_1()
                    .border_color(border)
                    .bg(theme.colors.surface)
                    .child(
                        // A short window scrolls these, never the buttons.
                        div()
                            .id("office-print-settings")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .p_4()
                            .children(self.settings(&picked, window, cx)),
                    )
                    .child(div().flex_none().p_4().child(self.buttons(cx))),
            )
    }
}

impl Panel {
    /// The pages on a desk, those sharing a sheet close.
    fn desk(&self, picked: &[u32], cx: &App) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let thumb = theme.label_width();
        let page = |&n: &u32| {
            let page = &self.all[n as usize];
            let number = n + 1;
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_1()
                .child(
                    div()
                        .debug_selector(move || format!("print-sheet-{n}"))
                        .w(thumb)
                        .h(thumb * (page.height / page.width))
                        .bg(theme.colors.paper)
                        .shadow(theme.elevation(Elevation::Raised))
                        .child(
                            Image::new(("office-print-page", n), source(&page.source))
                                .fit(ObjectFit::Contain)
                                .size_full(),
                        ),
                )
                .child(
                    tabular(
                        div()
                            .text_size(theme.text_size(TextSize::Xs))
                            .text_color(theme.colors.fg_subtle),
                    )
                    .child(number.to_string()),
                )
        };
        let on_a_sheet = if self.both() { 2 } else { 1 };
        div()
            .id("office-print-desk")
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .bg(theme.colors.sunken)
            .p_6()
            .flex()
            .flex_wrap()
            .content_start()
            .gap_4()
            .children(
                picked
                    .chunks(on_a_sheet)
                    .map(|sheet| div().flex().gap_1().children(sheet.iter().map(page))),
            )
    }

    fn settings(
        &mut self,
        picked: &[u32],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut rows = vec![self.printer_row(cx).into_any_element()];
        rows.push(self.copies_row(cx).into_any_element());
        rows.push(self.range_row(window, cx).into_any_element());
        let none = picked.is_empty() && self.range(cx).is_some();
        rows.push(self.subset_row(none, cx).into_any_element());
        rows.push(self.sides_row(cx).into_any_element());
        let (pages, sheets) = (
            picked.len(),
            sheets(picked.len(), self.both()) * self.made() as usize,
        );
        let args = [("pages", pages.to_string()), ("sheets", sheets.to_string())];
        let args = args.each_ref().map(|(name, n)| (*name, n.as_str()));
        rows.push(
            div()
                .debug_selector(move || format!("print-count {pages} {sheets}"))
                .child(note(text(cx, "office.print.count", &args), false, cx))
                .into_any_element(),
        );
        rows
    }

    fn printer_row(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let listed = match &self.printers {
            Some(Ok(printers)) => printers.as_slice(),
            _ => &[],
        };
        let label = text(cx, "office.print.printer", &[]);
        let panel = cx.entity();
        let choices = listed
            .iter()
            .map(|printer| Choice::new(printer.name.clone(), printer.name.clone()));
        let select = Select::new("office-print-printer", choices)
            .label(label.clone())
            .size(ControlSize::Sm)
            .disabled(listed.is_empty() || self.sending || self.listing)
            .when_some(self.printer.clone(), Select::selected)
            .on_change(move |name, _, cx| {
                let name = name.clone();
                panel.update(cx, |panel, cx| {
                    if !panel.sending && !panel.listing {
                        panel.said = None;
                        panel.choose(name, cx);
                    }
                });
            });
        let bad = match (&self.printers, &self.able) {
            (Some(Err(error)), _) | (_, Some(Err(error))) => {
                let args = [("error", error.as_ref())];
                Some(text(cx, "office.print.printer.unread", &args))
            }
            (Some(Ok(printers)), _) if printers.is_empty() => {
                Some(text(cx, "office.print.printer.none", &[]))
            }
            _ => None,
        };
        row(label, select, cx).children(bad.map(|said| note(said, true, cx)))
    }

    fn copies_row(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let label = ely_gpui_component::i18n::text(cx, "print.copies", &[]);
        let most = self.abilities().map_or(1, |able| able.copies);
        if most == 1 || self.sending {
            let said = self
                .abilities()
                .filter(|_| most == 1)
                .map(|_| note(text(cx, "office.print.copies.single", &[]), false, cx));
            return row(label, div().child(self.made().to_string()), cx).children(said);
        }
        let panel = cx.entity();
        let copies = NumberInput::new("office-print-copies", f64::from(self.made()))
            .label(label.clone())
            .range(1.0, f64::from(most))
            .step(1.0)
            .size(ControlSize::Sm)
            .on_change(move |copies, _, cx| {
                set(&panel, cx, |panel| panel.copies = copies as u32);
            });
        row(label, copies, cx)
    }

    fn range_row(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let label = text(cx, "office.print.range", &[]);
        let panel = cx.entity();
        let choices = ["all", "some"].map(|word| {
            let shown = text(cx, &format!("office.print.range.{word}"), &[]);
            Choice::new(word, shown)
        });
        let select = Select::new("office-print-range", choices)
            .label(label.clone())
            .selected(if self.ranged { "some" } else { "all" })
            .disabled(self.sending)
            .size(ControlSize::Sm)
            .on_change(move |word, window, cx| {
                let ranged = word.as_ref() == "some";
                set(&panel, cx, |panel| panel.ranged = ranged);
                if ranged {
                    let field = panel.update(cx, |panel, cx| panel.field(window, cx));
                    window.focus(&field.focus_handle(cx), cx);
                }
            });
        let field = self.ranged.then(|| self.field(window, cx));
        // An empty field is not wrong yet.
        let typed = field
            .as_ref()
            .is_some_and(|field| !field.read(cx).is_empty());
        let wrong = typed && self.range(cx).is_none();
        let bad = wrong.then(|| note(text(cx, "office.print.range.bad", &[]), true, cx));
        row(label, select, cx)
            .children(field.map(|field| Input::new(&field).size(ControlSize::Sm).invalid(wrong)))
            .children(bad)
    }

    fn subset_row(&self, none: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let label = text(cx, "office.print.subset", &[]);
        let panel = cx.entity();
        let choices = SUBSETS.map(|(_, word)| {
            let shown = text(cx, &format!("office.print.subset.{word}"), &[]);
            Choice::new(word, shown)
        });
        let word = SUBSETS.iter().find(|(subset, _)| *subset == self.subset);
        let select = Select::new("office-print-subset", choices)
            .label(label.clone())
            .when_some(word, |select, (_, word)| select.selected(*word))
            .size(ControlSize::Sm)
            .disabled(self.sending)
            .on_change(move |word, _, cx| {
                let subset = SUBSETS.iter().find(|(_, named)| *named == word.as_ref());
                if let Some(&(subset, _)) = subset {
                    set(&panel, cx, |panel| panel.subset = subset);
                }
            });
        let bad = none.then(|| note(text(cx, "office.print.subset.none", &[]), true, cx));
        row(label, select, cx).children(bad)
    }

    fn sides_row(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let label = text(cx, "settings.two_sided", &[]);
        let panel = cx.entity();
        let (one, able) = (self.subset != Subset::All, self.abilities());
        let choices = Sides::ALL.map(|(_, word)| {
            let shown = text(cx, &format!("settings.two_sided.{word}"), &[]);
            Choice::new(word, shown)
        });
        let sides = self.sides();
        let word = Sides::ALL.iter().find(|(named, _)| *named == sides);
        let select = Select::new("office-print-sides", choices)
            .label(label.clone())
            .when_some(word, |select, (_, word)| select.selected(*word))
            .size(ControlSize::Sm)
            .disabled(self.sending || one || able.is_none_or(|able| !able.two_sided))
            .on_change(move |word, _, cx| {
                let sides = Sides::ALL.iter().find(|(_, named)| *named == word.as_ref());
                if let Some(&(sides, _)) = sides {
                    set(&panel, cx, |panel| panel.set_sides(sides));
                }
            });
        let why = one.then(|| note(text(cx, "office.print.sides.single", &[]), false, cx));
        row(label, select, cx).children(why)
    }

    fn buttons(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let ready = self.ready(cx);
        let act = |way: Option<Way>| {
            let (panel, act) = (cx.entity(), self.act.clone());
            move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                act(&panel, way, window, cx)
            }
        };
        let shared = |key| ely_gpui_component::i18n::text(cx, key, &[]);
        let button = |id: &'static str, label: SharedString| Button::new(id, label);
        div()
            .flex()
            .flex_col()
            .gap_2()
            .children(self.said.clone().map(|said| {
                div()
                    .debug_selector(|| "print.said".into())
                    .child(note(said, true, cx))
            }))
            .child(
                div().debug_selector(|| "print.print".into()).child(
                    button("office-print-print", shared("print.print"))
                        .variant(ButtonVariant::Primary)
                        .full_width()
                        .disabled(!ready)
                        .loading(self.sending)
                        .on_click(act(Some(Way::Straight))),
                ),
            )
            .child(
                div().debug_selector(|| "print.system".into()).child(
                    button("office-print-system", text(cx, "office.print.system", &[]))
                        .full_width()
                        .disabled(!ready)
                        .on_click(act(Some(Way::Dialog))),
                ),
            )
            .child(
                div().debug_selector(|| "print.cancel".into()).child(
                    button("office-print-cancel", shared("dialog.cancel"))
                        .variant(ButtonVariant::Ghost)
                        .full_width()
                        .on_click(act(None)),
                ),
            )
    }
}
