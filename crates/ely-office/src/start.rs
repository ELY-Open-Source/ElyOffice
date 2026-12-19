//! Start panel: create a document or open a recent file.

use std::{io, path::PathBuf};

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    feedback::{EmptyState, ErrorView},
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
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, rems,
};

use crate::{Chrome as _, Host, Recent as _, Stopping as _, Tabs as _, files::file_name, text};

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
                el.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(theme.tab_indicator())
                        .bg(colors.accent),
                )
            })
            .when(!on, |el| el.hover(|style| style.text_color(colors.fg)))
            .text_size(theme.text_size(TextSize::Sm))
            .text_color(fg)
            .cursor_pointer()
            .child(Icon::new(IconName::House).size(IconSize::Sm).color(fg))
            .child(label)
            .on_click(move |_, window, cx| {
                this.update(cx, |host, cx| host.toggle_home(window, cx))
                    .ok();
            })
            .into_any_element()
    }

    /// A failed open: logged, toasted, kept on an empty window.
    fn failed_open(&mut self, name: &str, error: &io::Error, cx: &mut gpui::App) {
        let text = self.failure(name, error, cx);
        self.toast_unlogged(text, ely_gpui_component::primitives::Severity::Danger, cx);
    }

    /// Logs a failed open; an empty window shows its sentence.
    fn failure(&mut self, name: &str, error: &io::Error, cx: &mut gpui::App) -> gpui::SharedString {
        log::error!(
            "{}: a file did not open: {}, os error {:?}",
            Self::KIND.app.slug(),
            ely_ipc::Worded::logged(error),
            error.raw_os_error()
        );
        ely_platform::startup::document_shown("the file did not open");
        cx.refresh_windows();
        let inner = error.get_ref();
        let error = match inner.and_then(|inner| inner.downcast_ref::<crate::files::NotPackage>()) {
            Some(crate::files::NotPackage(ext)) => {
                text(cx, "office.error.not_package", &[("ext", ext)]).to_string()
            }
            None if inner.is_some_and(|inner| inner.is::<ely_lok::Damaged>()) => {
                text(cx, "office.error.damaged", &[]).to_string()
            }
            None => ely_ui::i18n::error(cx, error).to_string(),
        };
        let text = text(
            cx,
            "office.error.open",
            &[("name", name), ("error", &error)],
        );
        // A window with a document keeps it in front.
        if self.core().tabs.is_empty() {
            self.core_mut().open_failed = Some(text.clone());
        }
        text
    }

    /// A failed open, shown where the page would be.
    fn failed_page(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let core = self.core();
        if !core.tabs.is_empty() || !core.loading.is_empty() {
            return None;
        }
        let why = core.open_failed.clone()?;
        let open = Button::new("office-failed-open", text(cx, "office.start.open", &[]))
            .variant(ButtonVariant::Primary)
            .on_click(|_, window, cx| window.dispatch_action(Box::new(commands::Open), cx));
        let this = cx.weak_entity();
        let dismiss = Button::new(
            "office-failed-dismiss",
            text(cx, "office.start.failed.dismiss", &[]),
        )
        .on_click(move |_, _, cx| {
            this.update(cx, |host, cx| {
                host.core_mut().open_failed = None;
                cx.notify();
            })
            .ok();
        });
        let page = ErrorView::new("office-open-failed", IconName::CircleAlert, why)
            .action(open)
            .action(dismiss);
        Some(
            div()
                .debug_selector(|| "office-open-failed".into())
                .size_full()
                .child(page)
                .into_any_element(),
        )
    }

    /// Switches between the start panel and the active document.
    fn toggle_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.core().tabs.is_empty() && self.core().loading.is_empty() {
            return;
        }
        self.core_mut().recent_offer = None;
        match self.core().home {
            true => self.leave_home(window, cx),
            false => {
                let before = self.core().active();
                self.core_mut().home = true;
                self.core_mut().turned(before);
                log::info!("{}: start panel shown", Self::KIND.app.slug());
                cx.notify();
            }
        }
    }

    /// Back to the covered tab, as picking it does.
    fn leave_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let before = self.core().active();
        self.core_mut().home = false;
        self.core_mut().turned(before);
        log::info!("{}: start panel closed", Self::KIND.app.slug());
        // Its keys held while it loaded come with it.
        match self.core().active() {
            Some(id) => self.show_tab(id, window, cx),
            None => cx.notify(),
        }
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
        if let Some(page) = self.failed_page(cx) {
            return page;
        }
        if !self.core().showing_home() {
            return self.empty_body(id, icon, cx);
        }
        let bg = cx.theme().colors.bg;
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
            .max_w(rems(860.0 / 16.0))
            .mx_auto()
            .px_8()
            .py_6()
            .flex()
            .flex_col()
            .gap_6()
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
        let files = self.recent_files();
        let open = div().debug_selector(|| "office-start-open".into()).child(
            Button::new("office-start-open", text(cx, "office.start.open", &[]))
                .size(ControlSize::Sm)
                .on_click(|_, window, cx| window.dispatch_action(Box::new(commands::Open), cx)),
        );
        if files.is_empty() {
            let none = text(cx, "office.start.recent.none", &[]);
            return EmptyState::new("office-no-recent", IconName::History, none)
                .action(open)
                .into_any_element();
        }
        let clearer = cx.weak_entity();
        let clear = Button::new(
            "office-clear-recent",
            text(cx, "office.start.recent.clear", &[]),
        )
        .variant(ButtonVariant::Ghost)
        .size(ControlSize::Sm)
        .on_click(move |_, _, cx| {
            clearer.update(cx, |host, cx| host.clear_recent(cx)).ok();
        });
        let head = div()
            .flex()
            .items_center()
            .justify_between()
            .child(section_label(text(cx, "office.start.recent", &[]), cx))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .debug_selector(|| "office-clear-recent".into())
                            .child(clear),
                    )
                    .child(open),
            );
        let muted = cx.theme().colors.fg_muted;
        let (opener, asker) = (cx.weak_entity(), cx.weak_entity());
        let list = files
            .iter()
            .fold(
                SelectableList::new("office-recent").label(text(cx, "office.start.recent", &[])),
                |list, path| {
                    let key: SharedString = path.to_string_lossy().into_owned().into();
                    let dir = path
                        .parent()
                        .map(|dir| dir.display().to_string())
                        .unwrap_or_default();
                    let (asker, file) = (asker.clone(), path.clone());
                    let item = ListItem::new(key.clone(), file_name(path))
                        .leading(Icon::new(icon).size(IconSize::Sm).color(muted))
                        .description(dir)
                        .on_secondary(move |at, _, cx| {
                            asker
                                .update(cx, |host, cx| {
                                    let last = host.core().recent_offer.as_ref();
                                    host.core_mut().recent_offer =
                                        Some(Offer::new(last, 0, file.clone(), at));
                                    cx.notify();
                                })
                                .ok();
                        });
                    list.row(key, item)
                },
            )
            .on_activate(move |key, _, cx| {
                let path = PathBuf::from(key.as_ref());
                opener
                    .update(cx, |host, cx| host.open_recent_path(path, cx))
                    .ok();
            });
        let body = div()
            .debug_selector(|| "office-recent-list".into())
            .child(self.recent_menu(cx).child(list));
        div()
            .flex()
            .flex_col()
            .gap_2p5()
            .child(head)
            .child(body)
            .into_any_element()
    }

    /// Right-click menu for a recent file row.
    fn recent_menu(&self, cx: &mut Context<Self>) -> ContextMenu {
        let Some(offer) = &self.core().recent_offer else {
            return ContextMenu::new("office-recent-menu", Menu::new()).manual(None);
        };
        let (host, path) = (cx.weak_entity(), offer.what.clone());
        let remove =
            MenuItem::new(text(cx, "office.start.recent.remove", &[])).on_click(move |_, cx| {
                host.update(cx, |host, cx| {
                    host.core_mut().recent_offer = None;
                    host.forget_recent(&path, |_, _, _| {}, cx);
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
    let (selector, named) = (action.id.clone(), action.id.clone());
    let label = action.label.clone();
    let run = action.run;
    let border = if action.primary {
        colors.accent
    } else {
        colors.border
    };
    let tint = if action.primary {
        colors.accent
    } else {
        colors.fg_muted
    };
    let mut tile = div()
        .id(id)
        .debug_selector(move || selector.to_string())
        .role(Role::Button)
        .aria_label(label.clone())
        .tab_index(0)
        .focus_ring(cx)
        // Long names wrap; the card grows.
        .w(rems(164.0 / 16.0))
        .min_h(rems(104.0 / 16.0))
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
                .debug_selector(move || format!("{named}-label"))
                .text_size(theme.text_size(TextSize::Sm))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(colors.fg)
                .child(label),
        );
    if !action.detail.is_empty() {
        tile = tile.child(
            div()
                .text_size(theme.text_size(TextSize::Xs))
                .text_color(colors.fg_muted)
                .child(action.detail),
        );
    }
    tile.on_click(move |_, window, cx| run(window, cx))
        .into_any_element()
}
