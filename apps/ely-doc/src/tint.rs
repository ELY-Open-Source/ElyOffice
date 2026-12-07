//! The reading colour: pages tinted on screen only (#189).

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::ColorPicker,
    overlays::Dialog as Card,
};
use ely_office::prelude::*;
use ely_ui::settings::tint;
use gpui::{
    Action, App, Context, Div, Entity, Hsla, InteractiveElement as _, MenuItem, ParentElement as _,
    Window, div,
};

use crate::actions::Dialog;
use crate::docs::Docs;

gpui::actions!(
    doc,
    [TintDocument, TintGreen, TintSepia, TintGrey, TintCustom]
);

const GREEN: &str = "#c7edcc";
const SEPIA: &str = "#f5ecd7";
const GREY: &str = "#e8e8e8";

/// The Reading color submenu, the colour in force checked.
pub(crate) fn menu(cx: &App) -> MenuItem {
    let now = tint::current(cx);
    let preset = [GREEN, SEPIA, GREY]
        .into_iter()
        .any(|color| now.as_deref() == Some(color));
    let item = |key: &str, action: Box<dyn Action>, checked: bool| MenuItem::Action {
        name: ely_ui::i18n::text(cx, key, &[]),
        action,
        os_action: None,
        checked,
        disabled: false,
    };
    let is = |color: &str| now.as_deref() == Some(color);
    MenuItem::submenu(
        gpui::Menu::new(ely_ui::i18n::text(cx, "doc.menu.tint", &[])).items([
            item(
                "doc.menu.tint.document",
                Box::new(TintDocument),
                now.is_none(),
            ),
            item("doc.menu.tint.green", Box::new(TintGreen), is(GREEN)),
            item("doc.menu.tint.sepia", Box::new(TintSepia), is(SEPIA)),
            item("doc.menu.tint.grey", Box::new(TintGrey), is(GREY)),
            MenuItem::separator(),
            item(
                "doc.menu.tint.custom",
                Box::new(TintCustom),
                now.is_some() && !preset,
            ),
        ]),
    )
}

pub(crate) fn bind(root: Div, cx: &mut Context<Docs>) -> Div {
    root.on_action(cx.listener(|docs, _: &TintDocument, _, cx| docs.take_tint(None, cx)))
        .on_action(cx.listener(|docs, _: &TintGreen, _, cx| docs.take_tint(Some(GREEN.into()), cx)))
        .on_action(cx.listener(|docs, _: &TintSepia, _, cx| docs.take_tint(Some(SEPIA.into()), cx)))
        .on_action(cx.listener(|docs, _: &TintGrey, _, cx| docs.take_tint(Some(GREY.into()), cx)))
        .on_action(cx.listener(Docs::on_tint_custom))
}

/// `#rrggbb` for `color`, alpha dropped.
pub(crate) fn hex(color: Hsla) -> String {
    let rgba = gpui::Rgba::from(color);
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        byte(rgba.r),
        byte(rgba.g),
        byte(rgba.b)
    )
}

impl Docs {
    /// Saves `color`; every window's pages follow.
    pub(crate) fn take_tint(&mut self, color: Option<String>, cx: &mut Context<Self>) {
        log::info!(
            "doc: reading colour {}",
            color.as_deref().unwrap_or("of the document")
        );
        tint::set(color, cx);
        let hosts = self.core.shared.hosts();
        cx.defer(move |cx| {
            for host in hosts {
                host.update(cx, |docs, cx| docs.follow_tint(cx));
            }
        });
    }

    /// Every tab shows the saved colour; the menu checks it.
    pub(crate) fn follow_tint(&mut self, cx: &mut Context<Self>) {
        let color = tint::current(cx);
        for view in self
            .core
            .tabs
            .iter()
            .map(|tab| tab.view.clone())
            .collect::<Vec<_>>()
        {
            view.update(cx, |view, cx| view.set_tint(color.clone(), cx));
        }
        // The app has one menu: the front window's.
        if ely_ui::tray::main(cx) == self.core.window {
            let state = self.menu_now(cx);
            self.install_menus(state, cx);
        }
    }

    /// Tab `id` shows the saved colour.
    pub(crate) fn tint_tab(&mut self, id: u64, cx: &mut Context<Self>) {
        let color = tint::current(cx);
        if let Some(view) = self.tab(id).map(|tab| tab.view.clone()) {
            view.update(cx, |view, cx| view.set_tint(color, cx));
        }
    }

    fn on_tint_custom(&mut self, _: &TintCustom, _: &mut Window, cx: &mut Context<Self>) {
        let color = tint::current(cx)
            .and_then(|color| gpui::Rgba::try_from(color.as_str()).ok())
            .map_or_else(ely_lok::paper, Hsla::from);
        self.dialog = Some(Dialog::Tint { color });
        cx.notify();
    }
}

/// Picks a colour; Apply saves it.
pub(crate) fn tint_dialog(
    this: Entity<Docs>,
    color: Hsla,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let picked = this.clone();
    let picker = ColorPicker::new("doc-tint-picker", color)
        .opaque()
        .on_change(move |color, _, cx| {
            picked.update(cx, |docs, cx| {
                if let Some(Dialog::Tint { color: open }) = docs.dialog.as_mut() {
                    *open = color;
                    cx.notify();
                }
            });
        });
    let (apply, cancel) = (
        Docs::text(cx, "doc.tint.apply", &[]),
        Docs::text(cx, "office.cancel", &[]),
    );
    Card::new("doc-tint", Docs::text(cx, "doc.tint.title", &[]), dismiss)
        .child(
            div()
                .id("doc-tint-note")
                .child(Docs::text(cx, "doc.tint.note", &[])),
        )
        .child(picker)
        .action(move |close| {
            Button::new("doc-tint-cancel", cancel).on_click(move |_, window, cx| close(window, cx))
        })
        .action(move |close| {
            Button::new("doc-tint-apply", apply)
                .variant(ButtonVariant::Primary)
                .on_click(move |_, window, cx| {
                    close(window, cx);
                    this.update(cx, |docs, cx| docs.take_tint(Some(hex(color)), cx));
                })
        })
}

#[cfg(test)]
mod tests {
    use super::{GREEN, hex};

    #[test]
    fn a_picked_colour_saves_as_six_hex_digits() {
        let green = gpui::Rgba::try_from(GREEN).unwrap();
        assert_eq!(hex(green.into()), GREEN);
        assert_eq!(hex(gpui::black()), "#000000");
        assert_eq!(hex(gpui::white()), "#ffffff");
    }
}
