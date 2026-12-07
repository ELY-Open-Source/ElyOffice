//! The text group of the object panel (SHOW-03).

use ely_gpui_component::{
    data_display::PropertyGroup,
    forms::{Choice, Select},
    primitives::IconName,
    theme::ControlSize,
};
use ely_lok::show::Selection;
use ely_office::panel::{self as kernel, font_box, palette, row, size_box, toggle};
use ely_office::prelude::*;
use gpui::{AnyElement, Context, IntoElement, SharedString, Window};

use crate::deck::Deck;
use crate::design::{Panel, on_deck};

impl Deck {
    /// Reads the font families once, off the window.
    pub(crate) fn read_fonts(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.fonts.is_empty() {
            self.fetch_fonts(id, cx);
        }
    }

    /// Reads them again, for the font box opening (#183).
    pub(crate) fn reread_fonts(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.active_tab().map(|tab| tab.id) {
            self.fetch_fonts(id, cx);
        }
    }

    fn fetch_fonts(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.reading_fonts {
            return;
        }
        let Some(doc) = self.tab_mut(id).map(|tab| tab.doc.clone()) else {
            return;
        };
        self.reading_fonts = true;
        ely_lok::read_off(
            &self.core.worker,
            &doc,
            |worker, doc| {
                ely_lok::commands::fonts(&worker.values(doc, ely_lok::commands::FONTS_NOW)?)
            },
            |deck: &mut Self, read, cx| {
                deck.reading_fonts = false;
                match read {
                    Ok(fonts) => deck.fonts = fonts.into_iter().map(Into::into).collect(),
                    Err(error) => deck.engine_failed(&format!("the font list: {error}"), cx),
                }
                cx.notify();
            },
            cx,
        );
    }
}

impl Panel {
    pub(crate) fn words(
        &self,
        sel: &Selection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> PropertyGroup {
        let why = "show.object.why_text";
        let effects = row([
            toggle(
                self,
                "format.bold",
                (Some(IconName::Bold), ""),
                ("doc.props.bold", why),
                cx,
            ),
            toggle(
                self,
                "format.italic",
                (Some(IconName::Italic), ""),
                ("doc.props.italic", why),
                cx,
            ),
            toggle(
                self,
                "format.underline",
                (Some(IconName::Underline), ""),
                ("doc.props.underline", why),
                cx,
            ),
            toggle(
                self,
                "format.strikeout",
                (Some(IconName::Strikethrough), ""),
                ("doc.props.strikeout", why),
                cx,
            ),
        ]);
        let align = row([
            toggle(
                self,
                "paragraph.left",
                (Some(IconName::AlignLeft), ""),
                ("doc.props.left", why),
                cx,
            ),
            toggle(
                self,
                "paragraph.center",
                (Some(IconName::AlignCenter), ""),
                ("doc.props.center", why),
                cx,
            ),
            toggle(
                self,
                "paragraph.right",
                (Some(IconName::AlignRight), ""),
                ("doc.props.right", why),
                cx,
            ),
            toggle(
                self,
                "paragraph.justify",
                (Some(IconName::AlignJustify), ""),
                ("doc.props.justify", why),
                cx,
            ),
        ]);
        let lists = row([
            toggle(
                self,
                "list.bullets",
                (Some(IconName::List), ""),
                ("doc.props.bullets", why),
                cx,
            ),
            toggle(
                self,
                "list.numbering",
                (Some(IconName::ListOrdered), ""),
                ("doc.props.numbering", why),
                cx,
            ),
        ]);
        let this = cx.entity();
        let ink = kernel::color_state(self, ".uno:FontColor", cx);
        let fonts = self.fonts(cx);
        let name = Deck::text(cx, "show.object.font", &[]);
        let font = font_box(self, ("show-font", name), &fonts, window, cx);
        let size = size_box(
            self,
            ("show-size", Deck::text(cx, "show.object.font_size", &[])),
            window,
            cx,
        );
        let fit = self.fit(&sel.autofit, cx);
        let tip = |key: &str| Deck::text(cx, key, &[]);
        PropertyGroup::new(tip("show.object.text"))
            .row(tip("show.object.font"), font)
            .row(tip("show.object.font_size"), size)
            .row(tip("show.object.effects"), effects)
            .row(
                tip("show.object.color"),
                palette(
                    &this,
                    "format.color",
                    (ink, "office.props.automatic"),
                    None,
                    cx,
                ),
            )
            .row(tip("show.object.align"), align)
            .row(tip("show.object.lists"), lists)
            .row(tip("show.object.autofit"), fit)
    }

    /// Off, shrink on overflow, or grow the box.
    fn fit(&self, now: &str, cx: &mut Context<Self>) -> AnyElement {
        let label = |key: &str| Deck::text(cx, key, &[]);
        let mut choices: Vec<Choice> = ["off", "shrink", "grow"]
            .iter()
            .map(|key| Choice::new(*key, label(&format!("show.fit.{key}"))))
            .collect();
        if now == "mixed" {
            choices.push(Choice::new("mixed", label("office.props.mixed")));
        }
        let deck = self.deck.clone();
        Select::new("show-fit", choices)
            .label(label("show.object.autofit"))
            .selected(SharedString::from(now.to_string()))
            .size(ControlSize::Sm)
            .on_change(move |to, _, cx| {
                let to = to.to_string();
                if to != "mixed" {
                    on_deck(&deck, cx, |deck, cx| {
                        deck.object_command("text.fit", &[&to], cx)
                    })
                }
            })
            .into_any_element()
    }
}
