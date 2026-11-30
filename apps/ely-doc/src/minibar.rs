//! Floating mini-toolbar shown near selected text.

use ely_gpui_component::{
    buttons::{IconButton, ToggleButton, ToggleItem},
    forms::surface,
    primitives::{IconName, raise},
    theme::{ActiveTheme as _, ControlSize},
};
use ely_lok::{LokView, Rect, show::Paint};
use ely_office::panel::{Panel as _, color_state};
use ely_office::prelude::*;
use gpui::{
    AnyElement, App, Bounds, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseButton, ParentElement as _, Pixels, Point, Render, Styled as _,
    Subscription, WeakEntity, Window, anchored, div, point, px, size,
};

use crate::docs::Docs;
use crate::props::Props;
use crate::refs::{InsertComment, InsertLink};

/// Default yellow highlight (0xFFFF00) sent to LOK.
const HIGHLIGHT_YELLOW: &str = "16776960";
const BAR_WIDTH: f32 = 248.0;
const BAR_HEIGHT: f32 = 34.0;
const PAD: f32 = 8.0;

struct Watched {
    view: Entity<LokView>,
    _observe: Subscription,
}

/// Floating selection toolbar tracking the active document view.
pub struct MiniBar {
    docs: WeakEntity<Docs>,
    watched: Option<Watched>,
    /// Held while a tool has the keys.
    focus: FocusHandle,
    /// The selection Escape put the bar away for.
    dismissed: Option<Vec<Rect>>,
    /// The highlight input until the kernel reaches it.
    highlighting: Option<u64>,
    _docs: Subscription,
}

impl MiniBar {
    pub fn new(docs: &Entity<Docs>, cx: &mut Context<Self>) -> Self {
        let _docs = cx.observe(docs, |_, _, cx| cx.notify());
        MiniBar {
            docs: docs.downgrade(),
            watched: None,
            focus: cx.focus_handle(),
            dismissed: None,
            highlighting: None,
            _docs,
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
            _observe: cx.observe(view, |_, _, cx| cx.notify()),
        });
        (self.dismissed, self.highlighting) = (None, None);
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
    fn anchor(&self, window: &Window, cx: &App) -> Option<(Entity<LokView>, Entity<Props>, Point<Pixels>)> {
        let docs = self.docs.upgrade()?;
        let docs = docs.read(cx);
        let view_entity = self.watched.as_ref()?.view.clone();
        let view = view_entity.read(cx);
        // Like FloatingToolbar: only while page or tool has keys.
        let keys = view.focus_handle().is_focused(window) || self.focus.contains_focused(window, cx);
        let put_away = self.dismissed.as_deref() == Some(view.selection());
        if !keys || put_away || !can_show(docs, cx) || view.is_dragging() || view.graphic().is_some() {
            return None;
        }
        let visible: Vec<Bounds<Pixels>> = (view.selection().iter().copied())
            .filter(|rect| view.is_visible(*rect))
            .map(|rect| view.screen_rect(rect))
            .collect();
        let bounds = union_bounds(&visible)?;
        let (vw, vh) = view.viewport();
        let viewport = Bounds::new(view.origin(), size(px(vw), px(vh)));
        let gap = f32::from(cx.theme().float_gap().to_pixels(window.rem_size()));
        let at = anchor_point(bounds, viewport, (BAR_WIDTH, BAR_HEIGHT), gap);
        Some((view_entity.clone(), docs.props.clone(), at))
    }

    fn toolbar(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (view, props, at) = self.anchor(window, cx)?;
        // Lit and run as the toolbar above the page.
        let marks = props.update(cx, |props, cx| props.selection_marks(cx));
        let highlight = self.highlight_toggle((&view, &props), cx);
        let link = action_button("mini-link", IconName::Link, "doc.menu.link", InsertLink, cx);
        let comment = action_button("mini-comment", IconName::MessageSquare, "doc.menu.comment", InsertComment, cx);
        let border = cx.theme().colors.border;
        let sep = || div().w(px(1.0)).h(px(16.0)).mx_0p5().bg(border);
        // The library card that FloatingToolbar draws on.
        let card = surface("doc-selection-bar", cx)
            .debug_selector(|| "doc-selection-bar".into())
            .track_focus(&self.focus)
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_key_down(cx.listener(|bar, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    bar.dismiss(window, cx);
                }
            }))
            .block_mouse_except_scroll()
            .flex()
            .items_center()
            .gap_0p5()
            .p_1()
            .children(marks)
            .child(sep())
            .child(highlight)
            .child(sep())
            .child(link)
            .child(comment);
        let place = anchored().position(at).snap_to_window().child(card);
        Some(raise("doc-selection-bar", place).into_any_element())
    }

    /// Yellow on, off when lit; one press per report.
    fn highlight_toggle(&self, (view, props): (&Entity<LokView>, &Entity<Props>), cx: &mut Context<Self>) -> AnyElement {
        let paint = color_state(props.read(cx), ".uno:CharBackColor", cx);
        let disabled = props.read(cx).state(".uno:CharBackColor", cx).as_deref() == Some("disabled");
        let waiting = self.highlighting.is_some_and(|seq| !view.read(cx).reached(seq));
        let tip = Docs::text(cx, if disabled { "doc.why.selection" } else { "doc.props.highlight" }, &[]);
        let mut item = ToggleItem::new("mini-highlight").icon(IconName::PenLine).tooltip(tip);
        if paint == Paint::Mixed {
            item = item.label(Docs::text(cx, "office.props.mixed", &[]));
        }
        let on = matches!(paint, Paint::Color(_));
        let (this, view, props) = (cx.entity(), view.clone(), props.clone());
        let selector = format!("doc-mini format.highlight {:?}", (paint, waiting));
        let toggle = ToggleButton::new("mini-highlight", item, on)
            .size(ControlSize::Sm)
            .disabled(disabled || waiting)
            .on_toggle(move |_, _, cx| {
                let color = if on { "-1" } else { HIGHLIGHT_YELLOW };
                props.update(cx, |props, cx| props.run("format.highlight", &[color], cx));
                let seq = view.read(cx).sent();
                this.update(cx, |bar, cx| {
                    bar.highlighting = Some(seq);
                    cx.notify();
                });
            });
        div().debug_selector(move || selector).child(toggle).into_any_element()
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
    Some(Bounds::from_corners(point(px(left), px(top)), point(px(right), px(bottom))))
}

/// Positions the toolbar above `selection`, flipping below near the top.
pub(crate) fn anchor_point(
    selection: Bounds<Pixels>,
    viewport: Bounds<Pixels>,
    (bar_w, bar_h): (f32, f32),
    gap: f32,
) -> Point<Pixels> {
    let min_x = f32::from(viewport.left()) + PAD;
    let max_x = (f32::from(viewport.right()) - bar_w - PAD).max(min_x);
    let x = (f32::from(selection.center().x) - bar_w / 2.0).clamp(min_x, max_x);
    let min_y = f32::from(viewport.top()) + PAD;
    let max_y = (f32::from(viewport.bottom()) - bar_h - PAD).max(min_y);
    let above = f32::from(selection.top()) - bar_h - gap;
    let y = if above >= min_y {
        above
    } else {
        (f32::from(selection.bottom()) + gap).clamp(min_y, max_y)
    };
    point(px(x), px(y))
}

#[cfg(test)]
mod tests;
