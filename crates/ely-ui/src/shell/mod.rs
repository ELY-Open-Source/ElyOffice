use std::time::Instant;

use ely_gpui_component::{
    layout::AppShell,
    menus::MenuBar,
    motion,
    navigation::EditorTabs,
    primitives::FocusScope,
    shell::{ResizeBorder, StatusBar, TitleBar, Toolbar},
    theme::{ActiveTheme, TextSize},
};
use gpui::{
    AnyElement, AnyView, App, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, Styled, Window, div,
};

mod edge;
mod fit;
mod page;
mod panel;
mod root;
mod scene;
#[cfg(test)]
mod tests;

use page::Fade;
use panel::{Side, SidePanel};
pub use root::{Root, blank, document_root, root, set_document_menus, tool_root};
pub(crate) use scene::want as want_scene;
#[cfg(windows)]
pub(crate) use scene::{cloak, reveal};

/// The window frame; empty panels take no room.
#[derive(IntoElement)]
pub struct Shell {
    focus: FocusHandle,
    title: SharedString,
    tabs_leading: Option<AnyElement>,
    tabs: Option<EditorTabs>,
    left: Option<AnyView>,
    right: Option<AnyView>,
    status: Option<StatusBar>,
    toolbar: Option<Toolbar>,
    action: Option<AnyElement>,
    page: Option<ElementId>,
    main: bool,
    body: Vec<AnyElement>,
}

impl Shell {
    pub fn new(title: impl Into<SharedString>, focus: &FocusHandle) -> Self {
        Self {
            focus: focus.clone(),
            title: title.into(),
            tabs_leading: None,
            tabs: None,
            left: None,
            right: None,
            status: None,
            toolbar: None,
            action: None,
            page: None,
            main: true,
            body: Vec::new(),
        }
    }

    /// Beside the main window: no menus, no update banner.
    pub fn secondary(mut self) -> Self {
        self.main = false;
        self
    }

    /// Control placed before the tab strip.
    pub fn tabs_leading(mut self, leading: impl IntoElement) -> Self {
        self.tabs_leading = Some(leading.into_any_element());
        self
    }

    pub fn tabs(mut self, tabs: EditorTabs) -> Self {
        self.tabs = Some(tabs);
        self
    }

    /// Navigation: outline, pages, folders. None leaves no strip.
    pub fn left(mut self, view: Option<AnyView>) -> Self {
        self.left = view;
        self
    }

    /// The selection's properties. None leaves no strip.
    pub fn right(mut self, view: Option<AnyView>) -> Self {
        self.right = view;
        self
    }

    /// Document tools beneath the tabs, above both side panels.
    pub fn toolbar(mut self, bar: Option<Toolbar>) -> Self {
        self.toolbar = bar;
        self
    }

    /// A control at the title bar's right, before update offers.
    pub fn action(mut self, action: Option<impl IntoElement>) -> Self {
        self.action = action.map(IntoElement::into_any_element);
        self
    }

    pub fn status(mut self, bar: StatusBar) -> Self {
        self.status = Some(bar);
        self
    }

    /// The content fades in each time this key changes.
    pub fn page(mut self, key: impl Into<ElementId>) -> Self {
        self.page = Some(key.into());
        self
    }
}

#[cfg(target_os = "macos")]
fn menu_bar(_: &App) -> Option<MenuBar> {
    None
}

#[cfg(not(target_os = "macos"))]
fn menu_bar(cx: &App) -> Option<MenuBar> {
    cx.get_menus().map(|menus| MenuBar::new("menu-bar", menus))
}

impl ParentElement for Shell {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl RenderOnce for Shell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let length = motion::duration(motion::BASE, cx);
        let content = div()
            .debug_selector(|| "shell-body".into())
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .children(self.body);
        let content = match self.page {
            Some(page) => {
                let now = Instant::now();
                let state =
                    window.use_keyed_state("page-fade", cx, |_, _| Fade::new(page.clone(), now));
                let (opacity, running) = state.update(cx, |fade, _| {
                    fade.show(&page, now);
                    (fade.opacity(now, length), fade.running(now, length))
                });
                if running {
                    window.request_animation_frame();
                }
                content.opacity(opacity).into_any_element()
            }
            None => content.into_any_element(),
        };
        let tab_row = self.tabs.map(|tabs| match self.tabs_leading {
            Some(leading) => div()
                .flex()
                .items_center()
                .bg(cx.theme().colors.sunken)
                .child(leading)
                .child(div().flex_1().min_w_0().child(tabs))
                .into_any_element(),
            None => tabs.into_any_element(),
        });
        let updates = self
            .main
            .then(|| crate::updates::updater(cx))
            .flatten()
            .map(|updates| updates.into_any_element());
        let menus = self.main.then(|| menu_bar(cx)).flatten();
        let actions = match (self.action, updates) {
            (Some(action), Some(updates)) => Some(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(action)
                    .child(updates)
                    .into_any_element(),
            ),
            (action, updates) => action.or(updates),
        };
        let placed = fit::place(menus, actions, window, cx);
        let bar = TitleBar::new("titlebar")
            .title(self.title)
            .children(placed.title);
        let bar = match placed.action {
            Some(action) => bar.action(action),
            None => bar,
        };
        let header = div()
            .flex()
            .flex_col()
            .child(div().debug_selector(|| "shell-title".into()).child(bar))
            .children(placed.row)
            .children(tab_row)
            .children(self.toolbar);
        let chosen = (
            crate::settings::panels::shown(true, cx),
            crate::settings::panels::shown(false, cx),
        );
        let hidden_right = self.right.is_some() && !chosen.1;
        let hidden_view = self.right.clone().filter(|_| !chosen.1);
        let (left_view, right_view) = (
            self.left.filter(|_| chosen.0),
            self.right.filter(|_| chosen.1),
        );
        // Panels give way so the content keeps its room.
        let (left, right) = (
            panel::fitted(Side::Left, window, cx),
            panel::fitted(Side::Right, window, cx),
        );
        let rem = window.rem_size();
        let (shown_left, shown_right) = panel::room(
            window.viewport_size().width,
            rem,
            left_view.as_ref().map(|_| left),
            right_view.as_ref().map(|_| right),
        );
        let (squeezed_left, squeezed_right) = (
            left_view.is_some() && shown_left.is_none(),
            right_view.is_some() && shown_right.is_none(),
        );
        // A hidden panel that would fit offers its way back.
        let back = hidden_right
            && panel::room(
                window.viewport_size().width,
                rem,
                left_view.as_ref().map(|_| left),
                Some(right),
            )
            .1
            .is_some();
        let mut drawn_left = panel::slide(
            Side::Left,
            left_view.filter(|_| shown_left.is_some()),
            shown_left.unwrap_or(left),
            squeezed_left,
            chosen.0,
            window,
            cx,
        );
        let mut drawn_right = panel::slide(
            Side::Right,
            right_view.filter(|_| shown_right.is_some()),
            shown_right.unwrap_or(right),
            squeezed_right,
            chosen.1,
            window,
            cx,
        );
        panel::budget(&mut drawn_left, &mut drawn_right, window, cx);
        let row = div()
            .flex_1()
            .min_h_0()
            .flex()
            .child(content)
            .children(
                hidden_view
                    .filter(|_| back && drawn_right.is_none())
                    .map(|view| edge::peek(view, right, window, cx)),
            )
            .child(SidePanel::new(Side::Right, drawn_right));
        let frame = AppShell::new()
            .title_bar(header)
            .sidebar(SidePanel::new(Side::Left, drawn_left))
            .child(row);
        let frame = match self.status {
            Some(bar) => frame.status_bar(bar),
            None => frame,
        };
        let theme = cx.theme();
        ResizeBorder::new().child(
            FocusScope::new(&self.focus)
                .root()
                .size_full()
                .font_family(theme.font_family.clone())
                .text_size(theme.text_size(TextSize::Base))
                .child(frame),
        )
    }
}
