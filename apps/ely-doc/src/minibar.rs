//! Floating mini-toolbar shown near selected text.

use ely_gpui_component::{
    buttons::{IconButton, ToggleButton, ToggleItem},
    primitives::{IconName, raise},
    theme::{ActiveTheme as _, ControlSize, Elevation, Radius},
};
use ely_lok::LokView;
use ely_office::prelude::*;
use gpui::{
    AnyElement, App, Bounds, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Point, Render, SharedString, Styled as _, Subscription,
    WeakEntity, Window, anchored, div, point, px, size,
};

use crate::docs::Docs;
use crate::refs::{InsertComment, InsertLink};

/// Default yellow highlight (0xFFFF00) sent to LOK.
const HIGHLIGHT_YELLOW: &str = "16776960";
const BAR_WIDTH: f32 = 248.0;
const BAR_HEIGHT: f32 = 34.0;
const GAP: f32 = 8.0;
const PAD: f32 = 8.0;

struct Watched {
    view: Entity<LokView>,
    _observe: Subscription,
}

/// Floating selection toolbar tracking the active document view.
pub struct MiniBar {
    docs: WeakEntity<Docs>,
    watched: Option<Watched>,
    _docs: Subscription,
}

impl MiniBar {
    pub fn new(docs: &Entity<Docs>, cx: &mut Context<Self>) -> Self {
        let _docs = cx.observe(docs, |_, _, cx| cx.notify());
        MiniBar {
            docs: docs.downgrade(),
            watched: None,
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
        cx.notify();
    }
}

impl Render for MiniBar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(bar) = self.toolbar(cx) else {
            return div().into_any_element();
        };
        bar
    }
}

impl MiniBar {
    fn toolbar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let docs_entity = self.docs.upgrade()?;
        let docs = docs_entity.read(cx);
        if !can_show(docs, cx) {
            return None;
        }
        let view_entity = self.watched.as_ref()?.view.clone();
        let view = view_entity.read(cx);
        if view.is_dragging() || view.graphic().is_some() {
            return None;
        }
        let visible: Vec<Bounds<Pixels>> = view
            .selection()
            .iter()
            .copied()
            .filter(|rect| view.is_visible(*rect))
            .map(|rect| view.screen_rect(rect))
            .collect();
        let bounds = union_bounds(&visible)?;
        let (vw, vh) = view.viewport();
        let viewport = Bounds::new(view.origin(), size(px(vw), px(vh)));
        let at = anchor_point(bounds, viewport, (BAR_WIDTH, BAR_HEIGHT));
        let bold = format_toggle(&view_entity, ("mini-bold", "format.bold", ".uno:Bold"), IconName::Bold, "doc.props.bold", cx);
        let italic = format_toggle(&view_entity, ("mini-italic", "format.italic", ".uno:Italic"), IconName::Italic, "doc.props.italic", cx);
        let underline = format_toggle(&view_entity, ("mini-underline", "format.underline", ".uno:Underline"), IconName::Underline, "doc.props.underline", cx);
        let strike = format_toggle(&view_entity, ("mini-strike", "format.strikeout", ".uno:Strikeout"), IconName::Strikethrough, "doc.props.strikeout", cx);
        let highlight = highlight_toggle(&view_entity, cx);
        let link = action_button("mini-link", IconName::Link, "doc.menu.link", InsertLink, cx);
        let comment = action_button("mini-comment", IconName::MessageSquare, "doc.menu.comment", InsertComment, cx);
        let theme = cx.theme();
        let colors = theme.colors.clone();
        let sep = || div().w(px(1.0)).h(px(16.0)).mx_0p5().bg(colors.border);
        let card = div()
            .id("doc-selection-bar")
            .debug_selector(|| "doc-selection-bar".into())
            .block_mouse_except_scroll()
            .flex()
            .items_center()
            .gap_0p5()
            .px_1p5()
            .py_1()
            .rounded(theme.radius(Radius::Md))
            .border_1()
            .border_color(colors.border)
            .bg(colors.overlay)
            .shadow(theme.elevation(Elevation::Floating))
            .child(bold)
            .child(italic)
            .child(underline)
            .child(strike)
            .child(sep())
            .child(highlight)
            .child(sep())
            .child(link)
            .child(comment);
        let place = anchored().position(at).snap_to_window().child(card);
        Some(raise("doc-selection-bar", place).into_any_element())
    }
}

/// False while dialogs, menus, find, or read-only views show.
fn can_show(docs: &Docs, cx: &App) -> bool {
    docs.active_tab().is_some()
        && docs.dialog.is_none()
        && docs.core.dialog.is_none()
        && docs.offer.is_none()
        && docs.core.finder.is_none()
        && docs.review.read(cx).original_view().is_none()
}

fn format_toggle(
    view: &Entity<LokView>,
    (id, command, uno): (&'static str, &'static str, &'static str),
    icon: IconName,
    tip: &str,
    cx: &App,
) -> AnyElement {
    let state = view.read(cx).state(uno);
    let active = state == Some("true");
    let disabled = state == Some("disabled");
    let item = ToggleItem::new(id)
        .icon(icon)
        .tooltip(Docs::text(cx, tip, &[]));
    let target = view.clone();
    ToggleButton::new(SharedString::from(id), item, active)
        .size(ControlSize::Sm)
        .disabled(disabled)
        .on_toggle(move |_, window, cx| {
            run_keep_focus(&target, command, &[], window, cx);
        })
        .into_any_element()
}

fn highlight_toggle(view: &Entity<LokView>, cx: &App) -> AnyElement {
    let state = view.read(cx).state(".uno:CharBackColor");
    let active = state.and_then(|s| s.parse::<u32>().ok()).is_some();
    let disabled = state == Some("disabled");
    let item = ToggleItem::new("mini-highlight")
        .icon(IconName::PenLine)
        .tooltip(Docs::text(cx, "doc.props.highlight", &[]));
    let target = view.clone();
    ToggleButton::new("mini-highlight", item, active)
        .size(ControlSize::Sm)
        .disabled(disabled)
        .on_toggle(move |_, window, cx| {
            let color = if active { "-1" } else { HIGHLIGHT_YELLOW };
            run_keep_focus(&target, "format.highlight", &[color], window, cx);
        })
        .into_any_element()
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

fn run_keep_focus(
    view: &Entity<LokView>,
    command: &str,
    values: &[&str],
    window: &mut Window,
    cx: &mut App,
) {
    let focus = view.read(cx).focus_handle().clone();
    view.update(cx, |view, _| {
        if let Err(error) = view.run(command, values) {
            log::warn!("doc: minibar {command} failed: {error}");
        }
    });
    window.focus(&focus, cx);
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
) -> Point<Pixels> {
    let min_x = f32::from(viewport.left()) + PAD;
    let max_x = (f32::from(viewport.right()) - bar_w - PAD).max(min_x);
    let x = (f32::from(selection.center().x) - bar_w / 2.0).clamp(min_x, max_x);
    let min_y = f32::from(viewport.top()) + PAD;
    let max_y = (f32::from(viewport.bottom()) - bar_h - PAD).max(min_y);
    let above = f32::from(selection.top()) - bar_h - GAP;
    let y = if above >= min_y {
        above
    } else {
        (f32::from(selection.bottom()) + GAP).clamp(min_y, max_y)
    };
    point(px(x), px(y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn union_bounds_merges_multiline_selection() {
        assert_eq!(union_bounds(&[]), None);
        let a = Bounds::new(point(px(120.0), px(200.0)), size(px(180.0), px(20.0)));
        let b = Bounds::new(point(px(80.0), px(220.0)), size(px(140.0), px(20.0)));
        let merged = union_bounds(&[a, b]).expect("merged");
        assert_eq!(merged.left(), px(80.0));
        assert_eq!(merged.top(), px(200.0));
        assert_eq!(merged.right(), px(300.0));
        assert_eq!(merged.bottom(), px(240.0));
    }

    #[test]
    fn anchor_places_above_flips_below_near_top_and_clamps_sides() {
        let viewport = Bounds::new(point(px(100.0), px(80.0)), size(px(800.0), px(600.0)));
        let mid = Bounds::new(point(px(400.0), px(300.0)), size(px(100.0), px(20.0)));
        let above = anchor_point(mid, viewport, (200.0, 34.0));
        assert_eq!(above, point(px(350.0), px(258.0)));

        let top = Bounds::new(point(px(110.0), px(90.0)), size(px(40.0), px(20.0)));
        let below = anchor_point(top, viewport, (200.0, 34.0));
        assert_eq!(below.x, px(108.0));
        assert_eq!(below.y, px(118.0));

        let right = Bounds::new(point(px(860.0), px(300.0)), size(px(30.0), px(20.0)));
        let clamped = anchor_point(right, viewport, (200.0, 34.0));
        assert_eq!(clamped.x, px(692.0));
    }
}
