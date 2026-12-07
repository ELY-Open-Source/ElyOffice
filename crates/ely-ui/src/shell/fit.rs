//! Whether the menus fit beside the title bar controls.

use ely_gpui_component::{menus::MenuBar, theme::ActiveTheme as _};
use gpui::{
    AnyElement, App, Bounds, Entity, InteractiveElement, IntoElement, ParentElement, Pixels,
    Styled, Window, canvas, div, prelude::FluentBuilder as _, px, rems,
};

/// The bar's start padding before the menus (`pl_3`).
const LEAD: f32 = 0.75;
/// The bar's two gaps around its title (`gap_2` each).
const GAPS: f32 = 1.0;

/// Widths learned from drawn frames; none are guessed.
#[derive(Default)]
pub(super) struct Fit {
    /// The menu row's own width.
    menus: Option<Pixels>,
    /// Right edge of their room in the title bar.
    right: Option<Pixels>,
    /// From the bar's actions to the window's right edge.
    end: Option<Pixels>,
    /// The narrowest width an overflow showed was needed.
    floor: Pixels,
    /// Menu width and end the last split frame measured.
    split: Option<(Option<Pixels>, Pixels)>,
}

impl Fit {
    /// Shared only once both sides were measured.
    fn shared(&self, width: Pixels, rem: Pixels) -> bool {
        let (Some(menus), Some(end)) = (self.menus, self.end) else {
            return false;
        };
        let need = rems(LEAD + GAPS).to_pixels(rem) + menus + end;
        width >= need.max(self.floor)
    }
}

/// The menus' title bar room, their row, the action slot.
pub(super) struct Placed {
    pub title: Option<AnyElement>,
    pub row: Option<AnyElement>,
    pub action: Option<AnyElement>,
}

pub(super) fn place(
    menus: Option<MenuBar>,
    action: Option<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> Placed {
    // Windows without menus need no measuring.
    let Some(menus) = menus else {
        return Placed {
            title: None,
            row: None,
            action,
        };
    };
    let fit = window.use_keyed_state("title-fit", cx, |_, _| Fit::default());
    let (width, rem) = (window.viewport_size().width, window.rem_size());
    let shared = fit.read(cx).shared(width, rem);
    let height = cx.theme().titlebar_height();
    let probe = fit.clone();
    // One place in the tree keeps an open menu open.
    let menus = div()
        .id("title-menus")
        .debug_selector(|| "title-menus".into())
        .flex_none()
        // Presses on the menus never drag the window.
        .occlude()
        .when(shared, |menus| {
            menus
                .absolute()
                .left(rems(LEAD))
                .bottom_0()
                .h(height)
                .flex()
                .items_center()
        })
        .child(menus)
        .child(measure(move |bounds, window, cx| {
            let seen = Some(bounds.size.width);
            learn(&probe, window, cx, |fit| {
                std::mem::replace(&mut fit.menus, seen) != seen
            })
        }));
    let row = div()
        .flex()
        .when(shared, |row| row.h_0())
        .child(menus)
        .into_any_element();
    let room = fit.read(cx).menus.filter(|_| shared).map(|menus| {
        let probe = fit.clone();
        div()
            .flex_none()
            .relative()
            .w(menus)
            .child(measure(move |bounds, window, cx| {
                let seen = Some(bounds.right());
                learn(&probe, window, cx, |fit| {
                    std::mem::replace(&mut fit.right, seen) != seen
                })
            }))
            .into_any_element()
    });
    let probe = fit.clone();
    let action = div()
        .relative()
        .children(action)
        .child(measure(move |bounds, window, cx| {
            let (width, rem) = (window.viewport_size().width, window.rem_size());
            let end = width - bounds.left();
            learn(&probe, window, cx, |fit| match (shared, fit.right) {
                // No title left: the controls were pushed out.
                (true, Some(right))
                    if bounds.left() <= right + rems(GAPS).to_pixels(rem) + px(0.5) =>
                {
                    fit.floor = width + px(1.0);
                    log::info!("title bar: menus left the title row at {width:?}");
                    true
                }
                (true, _) => fit.end.replace(end) != Some(end),
                (false, _) => {
                    let seen = Some((fit.menus, end));
                    // New content makes an old overflow's floor stale.
                    let changed = std::mem::replace(&mut fit.split, seen) != seen;
                    if changed {
                        fit.floor = px(0.0);
                        fit.end = Some(end);
                    }
                    changed
                }
            })
        }))
        .into_any_element();
    Placed {
        title: room,
        row: Some(row),
        action: Some(action),
    }
}

/// A probe filling its parent, reporting the parent's bounds.
fn measure(
    report: impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    canvas(report, |_, _, _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

/// Applies a drawn change; redraws only when it changed.
fn learn(
    fit: &Entity<Fit>,
    window: &mut Window,
    cx: &mut App,
    change: impl FnOnce(&mut Fit) -> bool,
) {
    if fit.update(cx, |fit, _| change(fit)) {
        window.request_animation_frame();
    }
}
