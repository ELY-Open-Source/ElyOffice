//! Floating mini-toolbar shown near selected text.

use ely_gpui_component::{
    buttons::{IconButton, ToggleButton, ToggleItem},
    overlays::FloatingToolbar,
    primitives::IconName,
    theme::{ActiveTheme as _, ControlSize},
};
use ely_lok::{LokView, Rect, show::Paint};
use ely_office::panel::{Panel as _, color_state};
use ely_office::prelude::*;
use gpui::{
    AnyElement, App, Bounds, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseButton, ParentElement as _, Pixels, Point, Render, Styled as _,
    Subscription, WeakEntity, Window, div, point, px, size,
};

use crate::docs::Docs;
use crate::props::Props;
use crate::refs::{InsertComment, InsertLink};

/// Default yellow highlight (0xFFFF00) sent to LOK.
const HIGHLIGHT_YELLOW: &str = "16776960";
const PAD: f32 = 8.0;
/// Tools, then the two separators between their groups.
const TOOLS: f32 = 7.0;
const SEPARATORS: f32 = 2.0;

struct Watched {
    view: Entity<LokView>,
    _observe: Subscription,
    _failed: Subscription,
}

/// Floating selection toolbar tracking the active document view.
pub struct MiniBar {
    docs: WeakEntity<Docs>,
    watched: Option<Watched>,
    /// Held while a tool has the keys.
    focus: FocusHandle,
    /// The selection Escape put the bar away for.
    dismissed: Option<Vec<Rect>>,
    /// The highlight asked for, its input, and its selection.
    target: Option<(bool, u64, Vec<Rect>)>,
    /// A native app menu is open over the page.
    menu_open: bool,
    _docs: Subscription,
    _menu: Subscription,
}

impl MiniBar {
    pub fn new(docs: &Entity<Docs>, cx: &mut Context<Self>) -> Self {
        let _docs = cx.observe(docs, |_, _, cx| cx.notify());
        let bar = cx.entity().downgrade();
        let _menu = cx.on_app_menu(move |open, cx| {
            log::info!("doc: app menu {}", if open { "open" } else { "closed" });
            let seen = bar.update(cx, |bar, cx| {
                bar.menu_open = open;
                cx.notify();
            });
            if let Err(error) = seen {
                log::error!("doc: selection bar gone before its menu subscription: {error}");
            }
        });
        MiniBar {
            docs: docs.downgrade(),
            watched: None,
            focus: cx.focus_handle(),
            dismissed: None,
            target: None,
            menu_open: false,
            _docs,
            _menu,
        }
    }

    /// Follows the active view so selection changes repaint immediately.
    pub fn follow(&mut self, view: Option<&Entity<LokView>>, cx: &mut Context<Self>) {
        let id = view.map(Entity::entity_id);
        if self.watched.as_ref().map(|w| w.view.entity_id()) == id {
            return;
        }
        self.watched = view.map(|view| Watched {
            view: view.clone(),
            _observe: cx.observe(view, |bar, view, cx| bar.seen(&view, cx)),
            // A refused command: the real state shows again.
            _failed: cx.subscribe(view, |bar, _, _: &ely_lok::LokError, cx| {
                if bar.target.take().is_some() {
                    log::info!("doc: selection bar highlight refused");
                    cx.notify();
                }
            }),
        });
        (self.dismissed, self.target) = (None, None);
        cx.notify();
    }

    /// A moved selection or landed highlight clears what waited.
    fn seen(&mut self, view: &Entity<LokView>, cx: &mut Context<Self>) {
        let view = view.read(cx);
        if self
            .dismissed
            .as_deref()
            .is_some_and(|put_away| put_away != view.selection())
        {
            self.dismissed = None;
        }
        // Done once landed and the colour shows it.
        if let Some((want, seq, at)) = &self.target {
            let lit = view
                .state(".uno:CharBackColor")
                .is_some_and(|state| state.parse::<u32>().is_ok());
            if (view.reported(*seq) && lit == *want) || at.as_slice() != view.selection() {
                self.target = None;
            }
        }
        cx.notify();
    }

    /// Flips from the last asked state, not a stale one.
    fn flip_highlight(
        &mut self,
        (view, props): (&Entity<LokView>, &Entity<Props>),
        cx: &mut Context<Self>,
    ) {
        let lit = matches!(
            color_state(props.read(cx), ".uno:CharBackColor", cx),
            Paint::Color(_)
        );
        let want = !self.target.as_ref().map_or(lit, |(lit, _, _)| *lit);
        log::info!(
            "doc: selection bar highlight {}",
            if want { "on" } else { "off" }
        );
        let color = if want { HIGHLIGHT_YELLOW } else { "-1" };
        let before = view.read(cx).sent();
        props.update(cx, |props, cx| props.run("format.highlight", &[color], cx));
        let view = view.read(cx);
        // Not sent: the panel reported it; the real state shows.
        self.target =
            (view.sent() > before).then(|| (want, view.sent(), view.selection().to_vec()));
        cx.notify();
    }

    /// Escape hides it for this selection; keys go back.
    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(view) = self.watched.as_ref().map(|watched| watched.view.clone()) else {
            return;
        };
        log::info!("doc: selection bar put away");
        self.dismissed = Some(view.read(cx).selection().to_vec());
        window.focus(&view.read(cx).focus_handle().clone(), cx);
        cx.notify();
    }
}

impl Render for MiniBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(bar) = self.toolbar(window, cx) else {
            return div().into_any_element();
        };
        bar
    }
}

impl MiniBar {
    /// Where the bar sits, when it shows.
    fn anchor(
        &self,
        window: &Window,
        cx: &App,
    ) -> Option<(Entity<LokView>, Entity<Props>, Point<Pixels>)> {
        let docs = self.docs.upgrade()?;
        let docs = docs.read(cx);
        let view_entity = self.watched.as_ref()?.view.clone();
        let view = view_entity.read(cx);
        // Like FloatingToolbar: only while page or tool has keys.
        let keys =
            view.focus_handle().is_focused(window) || self.focus.contains_focused(window, cx);
        let put_away = self.dismissed.as_deref() == Some(view.selection());
        if !keys
            || put_away
            || self.menu_open
            || !can_show(docs, cx)
            || view.is_dragging()
            || view.graphic().is_some()
        {
            return None;
        }
        let visible: Vec<Bounds<Pixels>> = (view.selection().iter().copied())
            .filter(|rect| view.is_visible(*rect))
            .map(|rect| view.screen_rect(rect))
            .collect();
        let bounds = union_bounds(&visible)?;
        let (vw, vh) = view.viewport();
        let viewport = Bounds::new(view.origin(), size(px(vw), px(vh)));
        let rem = f32::from(window.rem_size());
        let (gap, bar) = (
            f32::from(cx.theme().float_gap().to_pixels(window.rem_size())),
            bar_size(cx, rem),
        );
        // Too small a page shows none, not spilling over panels.
        if bar.0 + 2.0 * PAD > vw || bar.1 + 2.0 * PAD > vh {
            return None;
        }
        let at = FloatingToolbar::place(bounds, viewport, size(px(bar.0), px(bar.1)), px(gap));
        Some((view_entity.clone(), docs.props.clone(), at))
    }

    fn toolbar(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (view, props, at) = self.anchor(window, cx)?;
        // Lit and run as the toolbar above the page.
        let marks = props.update(cx, |props, cx| props.selection_marks(cx));
        let highlight = self.highlight_toggle((&view, &props), cx);
        let link = action_button("mini-link", IconName::Link, "doc.menu.link", InsertLink, cx);
        let comment = action_button(
            "mini-comment",
            IconName::MessageSquare,
            "doc.menu.comment",
            InsertComment,
            cx,
        );
        let border = cx.theme().colors.border;
        let sep = || div().w(px(1.0)).h(gpui::rems(1.0)).mx_0p5().bg(border);
        // Keys and the pointer stay with the page's selection.
        let tools = div()
            .debug_selector(|| "doc-selection-bar".into())
            .track_focus(&self.focus)
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_key_down(cx.listener(|bar, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    bar.dismiss(window, cx);
                }
            }))
            .flex()
            .items_center()
            .gap_0p5()
            .children(marks)
            .child(sep())
            .child(highlight)
            .child(sep())
            .child(link)
            .child(comment);
        Some(
            FloatingToolbar::at("doc-selection-bar", at)
                .child(tools)
                .into_any_element(),
        )
    }

    /// Yellow on, off when lit, named as the panel's icons.
    fn highlight_toggle(
        &self,
        (view, props): (&Entity<LokView>, &Entity<Props>),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = color_state(props.read(cx), ".uno:CharBackColor", cx);
        let disabled =
            props.read(cx).state(".uno:CharBackColor", cx).as_deref() == Some("disabled");
        let action = Docs::text(cx, "doc.props.highlight", &[]);
        // Shown as asked until the kernel says otherwise.
        let on = self
            .target
            .as_ref()
            .map_or(matches!(paint, Paint::Color(_)), |(lit, _, _)| *lit);
        let mixed = paint == Paint::Mixed && self.target.is_none();
        let named = match disabled {
            true => Docs::text(
                cx,
                "office.props.disabled_named",
                &[
                    ("action", &action),
                    ("why", &Docs::text(cx, "doc.why.selection", &[])),
                ],
            ),
            false => action,
        };
        let item = ToggleItem::new("mini-highlight")
            .icon(IconName::PenLine)
            .tooltip(named.clone())
            .name(named);
        let (this, view, props) = (cx.entity(), view.clone(), props.clone());
        let selector = format!("doc-mini format.highlight {paint:?} {on}");
        let toggle = ToggleButton::new("mini-highlight", item, on)
            .mixed(mixed)
            .size(ControlSize::Sm)
            .disabled(disabled)
            .on_toggle(move |_, _, cx| {
                this.update(cx, |bar, cx| bar.flip_highlight((&view, &props), cx))
            });
        div()
            .debug_selector(move || selector)
            .child(toggle)
            .into_any_element()
    }
}

/// False under dialogs, this tab's find, or the original.
fn can_show(docs: &Docs, cx: &App) -> bool {
    docs.active_tab().is_some()
        && docs.dialog.is_none()
        && docs.core.dialog.is_none()
        && docs.here().is_none()
        && docs.review.read(cx).original_view().is_none()
}

fn action_button<A: gpui::Action + Clone>(
    id: &'static str,
    icon: IconName,
    tip: &str,
    action: A,
    cx: &App,
) -> AnyElement {
    IconButton::new(id, icon)
        .size(ControlSize::Sm)
        .tooltip(Docs::text(cx, tip, &[]))
        .on_click(move |_, window, cx| window.dispatch_action(Box::new(action.clone()), cx))
        .into_any_element()
}

/// The bar's width and height, from the theme's control sizes.
fn bar_size(cx: &App, rem: f32) -> (f32, f32) {
    let theme = cx.theme();
    let tool = f32::from(
        theme
            .control_height(ControlSize::Sm)
            .to_pixels(gpui::px(rem)),
    );
    // Gaps and padding in rems; borders and separators one pixel.
    let (gap, pad) = (0.125 * rem, 0.25 * rem);
    let across = TOOLS * tool
        + SEPARATORS * (1.0 + 2.0 * gap)
        + (TOOLS + SEPARATORS - 1.0) * gap
        + 2.0 * pad
        + 2.0;
    (across, tool + 2.0 * pad + 2.0)
}

/// Union bounding box of non-empty selection rectangles.
pub(crate) fn union_bounds(rects: &[Bounds<Pixels>]) -> Option<Bounds<Pixels>> {
    let mut iter = rects.iter().copied();
    let first = iter.next()?;
    let (mut left, mut top, mut right, mut bottom) = (
        f32::from(first.left()),
        f32::from(first.top()),
        f32::from(first.right()),
        f32::from(first.bottom()),
    );
    for rect in iter {
        left = left.min(f32::from(rect.left()));
        top = top.min(f32::from(rect.top()));
        right = right.max(f32::from(rect.right()));
        bottom = bottom.max(f32::from(rect.bottom()));
    }
    Some(Bounds::from_corners(
        point(px(left), px(top)),
        point(px(right), px(bottom)),
    ))
}

#[cfg(test)]
mod tests;
