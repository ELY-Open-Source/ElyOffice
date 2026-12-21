//! What draws the fonts this computer lacks (#264).

use ely_gpui_component::{
    buttons::Button, feedback::Banner, overlays::Dialog as Card, primitives::Severity,
};
use ely_lok::LokView;
use ely_office::{panel::Panel as _, prelude::*};
use ely_ui::settings::fonts::{self, FontBox};
use gpui::{
    App, Context, Entity, InteractiveElement as _, ParentElement as _, SharedString, Styled as _,
    Window, div,
};

use crate::{actions::Dialog, docs::Docs, props::Props};

impl Docs {
    /// The active tab's missing fonts, each with what draws it.
    pub(crate) fn stand_ins(&self, cx: &App) -> Option<String> {
        let tab = self.active_tab()?;
        let picks = fonts::picks(cx);
        let named: Vec<String> = (tab.view.read(cx).missing_fonts().iter())
            .map(|(font, used)| {
                // Loaded before the pick, `used` no longer draws it.
                let used = match tab.extra.repicked.contains(font) {
                    true => picks.get(font).cloned().unwrap_or_default(),
                    false => used.join(", "),
                };
                match used.is_empty() {
                    true => font.clone(),
                    false => Self::text(cx, "fonts.instead", &[("font", font), ("used", &used)])
                        .to_string(),
                }
            })
            .collect();
        (!named.is_empty()).then(|| named.join(", "))
    }

    pub(crate) fn fonts_banner(&self, cx: &mut Context<Self>) -> Option<Banner> {
        let fonts = self.stand_ins(cx)?;
        let warning = Self::text(cx, "doc.fonts.missing", &[("fonts", &fonts)]);
        let this = cx.entity();
        Some(
            Banner::new("doc-fonts", Severity::Warning, warning)
                .action(Self::text(cx, "doc.fonts.pick", &[]), move |_, cx| {
                    this.update(cx, |docs, cx| docs.ask_fonts(cx))
                }),
        )
    }

    /// Asks what draws each font the active tab lacks.
    pub(crate) fn ask_fonts(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else { return };
        self.dialog = Some(Dialog::Fonts {
            tab: tab.id,
            view: tab.view.clone(),
        });
        cx.notify();
    }

    /// Saves the pick; the engine lays open documents out again.
    pub(crate) fn font_picked(&mut self, font: &str, family: Option<&str>, cx: &mut Context<Self>) {
        log::info!("doc: a missing font's stand-in is picked");
        fonts::set_pick(font, family, cx);
        let (hosts, font) = (self.core.shared.hosts(), font.to_string());
        cx.defer(move |cx| {
            for host in hosts {
                host.update(cx, |docs, cx| {
                    for tab in &mut docs.core.tabs {
                        tab.extra.repicked.insert(font.clone());
                    }
                    cx.notify();
                });
            }
        });
    }
}

/// One list of the engine's fonts per missing font.
pub(crate) fn dialog(
    this: Entity<Docs>,
    (view, props): (&Entity<LokView>, &Entity<Props>),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let families = props.read(cx).fonts().to_vec();
    let picks = fonts::picks(cx);
    let missing = view.read(cx).missing_fonts();
    let rows = missing.iter().map(|(font, _)| {
        let (this, props, asked) = (this.clone(), props.clone(), font.clone());
        let list = FontBox::new(
            format!("doc-fonts-{font}"),
            Docs::text(cx, "doc.fonts.pick.for", &[("font", font)]),
            families.clone(),
            move |family, cx| {
                this.update(cx, |docs, cx| docs.font_picked(&asked, family, cx));
            },
        )
        .chosen(picks.get(font).cloned())
        .on_open(move |cx| props.update(cx, |props, cx| props.refresh_fonts(cx)));
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(SharedString::from(font.clone())),
            )
            .child(
                div()
                    .debug_selector(|| "doc-fonts-list".into())
                    .w_64()
                    .flex_none()
                    .child(list),
            )
    });
    let done = Docs::text(cx, "pdf.sign.close", &[]);
    Card::new(
        "doc-fonts-pick",
        Docs::text(cx, "doc.fonts.pick.title", &[]),
        dismiss,
    )
    .child(
        div()
            .id("doc-fonts-hint")
            .child(Docs::text(cx, "doc.fonts.pick.hint", &[])),
    )
    .child(div().flex().flex_col().gap_2().children(rows))
    .action(move |close| {
        Button::new("doc-fonts-close", done).on_click(move |_, window, cx| close(window, cx))
    })
}
