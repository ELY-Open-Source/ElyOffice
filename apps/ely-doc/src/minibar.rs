//! Floating mini-toolbar shown near selected text.

use ely_gpui_component::{
    buttons::{IconButton, ToggleButton, ToggleItem},
    forms::surface,
    primitives::{IconName, raise},
    theme::{ActiveTheme as _, ControlSize},
};
use ely_lok::LokView;
use ely_office::prelude::*;
use gpui::{
    AnyElement, App, Bounds, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Point, Render, SharedString, Styled as _, Subscription,
    WeakEntity, Window, anchored, div, point, px, size,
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(bar) = self.toolbar(window, cx) else {
            return div().into_any_element();
        };
        bar
    }
}

impl MiniBar {
    fn toolbar(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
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
        let gap = f32::from(cx.theme().float_gap().to_pixels(window.rem_size()));
        let at = anchor_point(bounds, viewport, (BAR_WIDTH, BAR_HEIGHT), gap);
        let props = docs.props.clone();
        let bold = format_toggle((&view_entity, &props), ("mini-bold", "format.bold", ".uno:Bold"), IconName::Bold, "doc.props.bold", cx);
        let italic = format_toggle((&view_entity, &props), ("mini-italic", "format.italic", ".uno:Italic"), IconName::Italic, "doc.props.italic", cx);
        let underline = format_toggle((&view_entity, &props), ("mini-underline", "format.underline", ".uno:Underline"), IconName::Underline, "doc.props.underline", cx);
        let strike = format_toggle((&view_entity, &props), ("mini-strike", "format.strikeout", ".uno:Strikeout"), IconName::Strikethrough, "doc.props.strikeout", cx);
        let highlight = highlight_toggle((&view_entity, &props), cx);
        let link = action_button("mini-link", IconName::Link, "doc.menu.link", InsertLink, cx);
        let comment = action_button("mini-comment", IconName::MessageSquare, "doc.menu.comment", InsertComment, cx);
        let border = cx.theme().colors.border;
        let sep = || div().w(px(1.0)).h(px(16.0)).mx_0p5().bg(border);
        // The library card that FloatingToolbar draws on.
        let card = surface("doc-selection-bar", cx)
            .debug_selector(|| "doc-selection-bar".into())
            .block_mouse_except_scroll()
            .flex()
            .items_center()
            .gap_0p5()
            .p_1()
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
    (view, props): (&Entity<LokView>, &Entity<Props>),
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
    let (target, props) = (view.clone(), props.clone());
    ToggleButton::new(SharedString::from(id), item, active)
        .size(ControlSize::Sm)
        .disabled(disabled)
        .on_toggle(move |_, window, cx| {
            run_keep_focus((&target, &props), command, &[], window, cx);
        })
        .into_any_element()
}

fn highlight_toggle((view, props): (&Entity<LokView>, &Entity<Props>), cx: &App) -> AnyElement {
    let state = view.read(cx).state(".uno:CharBackColor");
    let active = state.and_then(|s| s.parse::<u32>().ok()).is_some();
    let disabled = state == Some("disabled");
    let item = ToggleItem::new("mini-highlight")
        .icon(IconName::PenLine)
        .tooltip(Docs::text(cx, "doc.props.highlight", &[]));
    let (target, props) = (view.clone(), props.clone());
    ToggleButton::new("mini-highlight", item, active)
        .size(ControlSize::Sm)
        .disabled(disabled)
        .on_toggle(move |_, window, cx| {
            let color = if active { "-1" } else { HIGHLIGHT_YELLOW };
            run_keep_focus((&target, &props), "format.highlight", &[color], window, cx);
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

/// Runs `command` as the panel does; the page keeps focus.
fn run_keep_focus(
    (view, props): (&Entity<LokView>, &Entity<Props>),
    command: &str,
    values: &[&str],
    window: &mut Window,
    cx: &mut App,
) {
    log::info!("doc: selection bar runs {command}");
    let focus = view.read(cx).focus_handle().clone();
    props.update(cx, |props, cx| props.run(command, values, cx));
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
mod tests {
    use super::*;
    use crate::tests::{docs, settle, settled, with_window};

    /// The page with the bar over it.
    struct Page(Entity<LokView>, Entity<MiniBar>);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().relative().child(self.0.clone()).child(self.1.clone())
        }
    }

    #[test]
    fn the_bar_shows_over_a_selection_and_hides_for_a_drag_or_a_dialog() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = gpui::TestAppContext::single();
        let Some(docs) = docs(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let file = dir.path().join("report.fodt");
        std::fs::write(&file, cx.update(|app| crate::files::Template::Report.fodt(app))).expect("the file writes");
        with_window(&mut cx, &docs, |docs, _, cx| docs.open_file(file, cx));
        settle(&cx, |app| docs.read(app).core.tabs.len() == 1);
        settled(&cx, &docs);
        let (view, bar) = cx.update(|app| {
            ely_gpui_component::init_for_tests(app);
            ely_ui::install_theme(app);
            let docs = docs.read(app);
            (docs.active_tab().expect("a tab").view.clone(), docs.minibar.clone())
        });
        cx.update(|app| bar.update(app, |bar, cx| bar.follow(Some(&view), cx)));
        let (_, shown) = cx.add_window_view(|_, _| Page(view.clone(), bar.clone()));
        shown.simulate_resize(size(px(800.0), px(600.0)));
        let frame = |shown: &mut gpui::VisualTestContext| {
            shown.update(|window, _| window.refresh());
            shown.run_until_parked();
        };
        frame(shown);
        assert!(shown.debug_bounds("doc-selection-bar").is_none(), "no selection, no bar");
        let select_all = |shown: &mut gpui::VisualTestContext| {
            shown.update(|_, app| view.update(app, |view, _| view.run("edit.select_all", &[]).expect("select all")));
            settle(shown, |app| !view.read(app).selection().is_empty());
            frame(shown);
        };
        select_all(shown);
        assert!(shown.debug_bounds("doc-selection-bar").is_some(), "a selection shows the bar");
        shown.simulate_mouse_down(point(px(400.0), px(300.0)), gpui::MouseButton::Left, gpui::Modifiers::default());
        frame(shown);
        assert!(shown.debug_bounds("doc-selection-bar").is_none(), "a drag hides it");
        shown.simulate_mouse_up(point(px(400.0), px(300.0)), gpui::MouseButton::Left, gpui::Modifiers::default());
        select_all(shown);
        assert!(shown.debug_bounds("doc-selection-bar").is_some(), "selected again, it shows");
        shown.update(|_, app| docs.update(app, |docs, cx| {
            docs.dialog = Some(crate::actions::Dialog::Templates);
            cx.notify();
        }));
        frame(shown);
        assert!(shown.debug_bounds("doc-selection-bar").is_none(), "a dialog hides it");
    }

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
        let above = anchor_point(mid, viewport, (200.0, 34.0), 8.0);
        assert_eq!(above, point(px(350.0), px(258.0)));

        let top = Bounds::new(point(px(110.0), px(90.0)), size(px(40.0), px(20.0)));
        let below = anchor_point(top, viewport, (200.0, 34.0), 8.0);
        assert_eq!(below.x, px(108.0));
        assert_eq!(below.y, px(118.0));

        let right = Bounds::new(point(px(860.0), px(300.0)), size(px(30.0), px(20.0)));
        let clamped = anchor_point(right, viewport, (200.0, 34.0), 8.0);
        assert_eq!(clamped.x, px(692.0));
    }
}
