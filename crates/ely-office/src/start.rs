//! Start panel: create a document or open a recent file.

use std::path::PathBuf;

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    layout::ScrollArea,
    lists::{ListItem, SelectableList},
    menus::{ContextMenu, Menu, MenuItem},
    primitives::{FocusRing as _, Icon, IconName},
    theme::{ActiveTheme as _, ControlSize, IconSize, TextSize},
};
use ely_ui::{commands, menu::Offer};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use crate::{Engine, Host, Recent as _, Stopping as _, Tabs as _, files::file_name, text};

/// Action run when a start card is pressed.
pub type StartRun = Box<dyn Fn(&mut Window, &mut App)>;

/// One creation card on the start panel.
pub struct StartAction {
    pub id: SharedString,
    pub label: SharedString,
    pub detail: SharedString,
    pub icon: IconName,
    pub primary: bool,
    pub run: StartRun,
}

/// Start panel rendering and Home tab toggle.
pub trait Starting: Host {
    /// Leading Home button sitting before document tabs.
    fn home_button(&self, cx: &mut Context<Self>) -> AnyElement {
        let on = self.core().showing_home();
        let theme = cx.theme();
        let colors = &theme.colors;
        let fg = if on { colors.fg } else { colors.fg_muted };
        let label = text(cx, "office.start.home", &[]);
        let this = cx.weak_entity();
        div()
            .id("office-home-tab")
            .debug_selector(|| "office-home-tab".into())
            .role(Role::Tab)
            .aria_selected(on)
            .aria_label(label.clone())
            .tab_index(0)
            .focus_ring(cx)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap_1p5()
            .h(theme.control_height(ControlSize::Lg))
            .px_3()
            .border_r_1()
            .border_b_1()
            .border_color(colors.border)
            .bg(if on { colors.bg } else { colors.sunken })
            .when(on, |el| {
                el.child(div().absolute().top_0().left_0().right_0().h(theme.tab_indicator()).bg(colors.accent))
            })
            .when(!on, |el| el.hover(|style| style.text_color(colors.fg)))
            .text_size(theme.text_size(TextSize::Sm))
            .text_color(fg)
            .cursor_pointer()
            .child(Icon::new(IconName::House).size(IconSize::Sm).color(fg))
            .child(label)
            .on_click(move |_, window, cx| {
                this.update(cx, |host, cx| host.toggle_home(window, cx)).ok();
            })
            .into_any_element()
    }

    /// Switches between the start panel and the active document.
    fn toggle_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.core().tabs.is_empty() && self.core().loading.is_empty() {
            return;
        }
        let open = !self.core().home;
        self.core_mut().home = open;
        self.core_mut().recent_offer = None;
        log::info!("{}: start panel {}", Self::KIND.app.slug(), if open { "shown" } else { "closed" });
        if !open && let Some(tab) = self.active_tab() {
            window.focus(&Self::Engine::focus(tab.view.read(cx)), cx);
        }
        cx.notify();
    }

    /// The start panel, or loading/stopped state when no tab shows.
    fn start_body(
        &self,
        id: &'static str,
        icon: IconName,
        actions: Vec<StartAction>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let Some(page) = self.stopped_page(cx) {
            return page;
        }
        if !self.core().showing_home() {
            return self.empty_body(id, icon, cx);
        }
        let bg = cx.theme().colors.bg;
        let open = Button::new("office-start-open", text(cx, "office.start.open", &[]))
            .icon(IconName::FolderOpen)
            .on_click(|_, window, cx| window.dispatch_action(Box::new(commands::Open), cx));
        let header = {
            let theme = cx.theme();
            let colors = &theme.colors;
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2p5()
                        .child(Icon::new(icon).size(IconSize::Lg).color(colors.accent))
                        .child(
                            div()
                                .text_size(theme.text_size(TextSize::Xl))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(colors.fg)
                                .child(Self::KIND.app.name()),
                        ),
                )
                .child(div().debug_selector(|| "office-start-open".into()).child(open))
        };
        let cards: Vec<AnyElement> = actions.into_iter().map(|action| card(action, cx)).collect();
        let create = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_label(text(cx, "office.start.new", &[]), cx))
            .child(div().flex().flex_wrap().gap_3().children(cards));
        let recent = self.recent_section(icon, cx);
        let content = div()
            .debug_selector(|| "office-start-panel".into())
            .w_full()
            .max_w(px(860.0))
            .mx_auto()
            .px_8()
            .py_6()
            .flex()
            .flex_col()
            .gap_6()
            .child(header)
            .child(create)
            .child(recent);
        ScrollArea::new("office-start-scroll")
            .vertical()
            .size_full()
            .bg(bg)
            .child(content)
            .into_any_element()
    }

    /// Recent files list, clear button and row menu.
    fn recent_section(&self, icon: IconName, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let colors = &theme.colors;
        let files = self.recent_files();
        let mut head = div()
            .flex()
            .items_center()
            .justify_between()
            .child(section_label(text(cx, "office.start.recent", &[]), cx));
        if !files.is_empty() {
            let clearer = cx.weak_entity();
            let clear = Button::new("office-clear-recent", text(cx, "office.start.recent.clear", &[]))
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(move |_, _, cx| {
                    clearer.update(cx, |host, cx| host.clear_recent(cx)).ok();
                });
            head = head.child(div().debug_selector(|| "office-clear-recent".into()).child(clear));
        }
        let body: AnyElement = if files.is_empty() {
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_4()
                .py_5()
                .rounded_lg()
                .border_1()
                .border_color(colors.border)
                .text_size(theme.text_size(TextSize::Sm))
                .text_color(colors.fg_muted)
                .child(Icon::new(IconName::History).size(IconSize::Sm).color(colors.fg_muted))
                .child(text(cx, "office.start.recent.none", &[]))
                .into_any_element()
        } else {
            let (opener, asker) = (cx.weak_entity(), cx.weak_entity());
            let list = files
                .iter()
                .fold(
                    SelectableList::new("office-recent").label(text(cx, "office.start.recent", &[])),
                    |list, path| {
                        let key: SharedString = path.to_string_lossy().into_owned().into();
                        let name = file_name(path);
                        let dir = path.parent().map(|dir| dir.display().to_string()).unwrap_or_default();
                        let (asker, file) = (asker.clone(), path.clone());
                        let item = ListItem::new(key.clone(), name)
                            .leading(Icon::new(icon).size(IconSize::Sm).color(colors.fg_muted))
                            .description(dir)
                            .on_secondary(move |at, _, cx| {
                                asker
                                    .update(cx, |host, cx| {
                                        let last = host.core().recent_offer.as_ref();
                                        host.core_mut().recent_offer = Some(Offer::new(last, 0, file.clone(), at));
                                        cx.notify();
                                    })
                                    .ok();
                            });
                        list.row(key, item)
                    },
                )
                .on_activate(move |key, _, cx| {
                    let path = PathBuf::from(key.as_ref());
                    opener.update(cx, |host, cx| host.open_recent_path(path, cx)).ok();
                });
            div()
                .debug_selector(|| "office-recent-list".into())
                .child(self.recent_menu(cx).child(list))
                .into_any_element()
        };
        div().flex().flex_col().gap_2p5().child(head).child(body).into_any_element()
    }

    /// Right-click menu for a recent file row.
    fn recent_menu(&self, cx: &mut Context<Self>) -> ContextMenu {
        let Some(offer) = &self.core().recent_offer else {
            return ContextMenu::new("office-recent-menu", Menu::new()).manual(None);
        };
        let (host, path) = (cx.weak_entity(), offer.what.clone());
        let remove = MenuItem::new(text(cx, "office.start.recent.remove", &[])).on_click(move |_, cx| {
            host.update(cx, |host, cx| {
                host.core_mut().recent_offer = None;
                host.forget_recent(&path, cx);
            })
            .ok();
        });
        offer.host("office-recent-menu", Menu::new().item(remove))
    }
}

impl<H: Host> Starting for H {}

fn section_label(label: SharedString, cx: &App) -> AnyElement {
    let theme = cx.theme();
    div()
        .text_size(theme.text_size(TextSize::Sm))
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(theme.colors.fg_muted)
        .child(label)
        .into_any_element()
}

fn card(action: StartAction, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let colors = &theme.colors;
    let id = action.id.clone();
    let selector = action.id.clone();
    let label = action.label.clone();
    let run = action.run;
    let border = if action.primary { colors.accent } else { colors.border };
    let tint = if action.primary { colors.accent } else { colors.fg_muted };
    let mut tile = div()
        .id(id)
        .debug_selector(move || selector.to_string())
        .role(Role::Button)
        .aria_label(label.clone())
        .tab_index(0)
        .focus_ring(cx)
        .w(px(164.0))
        .min_h(px(104.0))
        .p_4()
        .rounded_lg()
        .border_1()
        .border_color(border)
        .bg(colors.surface)
        .hover(|style| style.bg(colors.hover))
        .cursor_pointer()
        .flex()
        .flex_col()
        .gap_2()
        .child(Icon::new(action.icon).size(IconSize::Lg).color(tint))
        .child(
            div()
                .text_size(theme.text_size(TextSize::Sm))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(colors.fg)
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(label),
        );
    if !action.detail.is_empty() {
        tile = tile.child(
            div()
                .text_size(theme.text_size(TextSize::Xs))
                .text_color(colors.fg_muted)
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(action.detail),
        );
    }
    tile.on_click(move |_, window, cx| run(window, cx)).into_any_element()
}
