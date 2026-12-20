//! The show's windows: the audience's page, the presenter's view.

use std::{cell::Cell, rc::Rc, sync::LazyLock, time::Duration};

use ely_gpui_component::{
    buttons::{Button, ToggleButton, ToggleItem},
    primitives::FocusScope,
    theme::{ActiveTheme as _, ControlSize, Palette, TextSize},
};
use gpui::{
    AnyElement, App, Bounds, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    MouseButton, MouseMoveEvent, ParentElement as _, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Task, Window, canvas, div, img,
};

use super::Present;
use crate::viewer::Viewer;
use ely_office::present::{clock, fit};

/// The laser dot's width as a share of the page.
const DOT: f32 = 0.012;

// The audience sees one show, whatever the presenter's theme.
static DARK: LazyLock<Palette> = LazyLock::new(|| Palette::dark(false));

pub struct Screen {
    present: Entity<Present>,
    presenter: bool,
    pub focus: FocusHandle,
    /// Where the current page was last drawn.
    shown_at: Rc<Cell<Bounds<Pixels>>>,
    _tick: Option<Task<()>>,
}

impl Screen {
    pub fn new(present: Entity<Present>, presenter: bool, cx: &mut Context<Self>) -> Self {
        cx.observe(&present, |_, _, cx| cx.notify()).detach();
        // The presenter's clock moves once a second.
        let tick = presenter.then(|| {
            cx.spawn(async |this, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_secs(1)).await;
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            })
        });
        Screen {
            present,
            presenter,
            focus: cx.focus_handle(),
            shown_at: Rc::default(),
            _tick: tick,
        }
    }
}

/// Page `page` at `size`; `notes` shows its right half.
fn page(
    present: &Present,
    (page, notes): (usize, bool),
    size: (Pixels, Pixels),
    label: SharedString,
    cx: &App,
) -> AnyElement {
    let frame = div()
        .id(("pdf-show-page", page * 2 + usize::from(notes)))
        .role(Role::Image)
        .aria_label(label)
        .relative()
        .w(size.0)
        .h(size.1)
        .overflow_hidden()
        .bg(gpui::black());
    let Some(picture) = present.picture(page) else {
        return frame.into_any_element();
    };
    let shown = match present.split(page, cx) {
        true => img(picture)
            .absolute()
            .top_0()
            .left(size.0 * -f32::from(u8::from(notes)))
            .w(size.0 * 2.0)
            .h(size.1),
        false => img(picture).size_full(),
    };
    frame.child(shown).into_any_element()
}

/// The page now; `seen` keeps where it lies.
fn stage(
    present: &Present,
    size: (Pixels, Pixels),
    label: SharedString,
    seen: &Rc<Cell<Bounds<Pixels>>>,
    cx: &App,
) -> AnyElement {
    let shown = match present.black {
        true => div().size_full().bg(gpui::black()).into_any_element(),
        false => page(present, (present.page, false), size, label, cx),
    };
    let dot = (present.pointer)
        .filter(|_| present.laser && !present.black)
        .map(|(x, y)| {
            let side = size.0 * DOT;
            div()
                .absolute()
                .left(size.0 * x - side / 2.0)
                .top(size.1 * y - side / 2.0)
                .size(side)
                .rounded_full()
                .bg(DARK.danger)
        });
    let store = seen.clone();
    div()
        .relative()
        .flex_none()
        .w(size.0)
        .h(size.1)
        .child(shown)
        .child(
            canvas(move |bounds, _, _| store.set(bounds), |_, _, _, _| {})
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
        )
        .children(dot)
        .into_any_element()
}

/// "Page n of m", or the page being typed.
fn place(present: &Present, cx: &App) -> SharedString {
    match present.typed.is_empty() {
        false => Viewer::text(cx, "pdf.present.going", &[("number", &present.typed)]),
        true => Viewer::text(
            cx,
            "pdf.present.place",
            &[
                ("number", &(present.page + 1).to_string()),
                ("count", &present.count.to_string()),
            ],
        ),
    }
}

fn button(
    present: &Entity<Present>,
    (id, label): (&'static str, SharedString),
    act: fn(&mut Present, &mut Context<Present>),
) -> Button {
    let present = present.clone();
    Button::new(id, label)
        .size(ControlSize::Sm)
        .on_click(move |_, _, cx| present.update(cx, act))
}

fn toggle(
    present: &Entity<Present>,
    (id, label, on): (&'static str, SharedString, bool),
    act: fn(&mut Present, &mut Context<Present>),
) -> ToggleButton {
    let present = present.clone();
    ToggleButton::new(id, ToggleItem::new(id).label(label), on)
        .size(ControlSize::Sm)
        .on_toggle(move |_, _, cx| present.update(cx, act))
}

impl Screen {
    /// Points at the page; off it, the dot goes.
    fn moves(&self) -> impl Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static {
        let (seen, present) = (self.shown_at.clone(), self.present.clone());
        move |event, _, cx| {
            let (at, bounds) = (event.position, seen.get());
            let x = (at.x - bounds.origin.x) / bounds.size.width;
            let y = (at.y - bounds.origin.y) / bounds.size.height;
            let inside = (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y);
            present.update(cx, |present, cx| {
                present.point(inside.then_some((x, y)), cx)
            })
        }
    }

    fn bar(&self, cx: &App) -> impl IntoElement {
        let present = self.present.read(cx);
        let label = |key: &str| Viewer::text(cx, key, &[]);
        let now = jiff::Zoned::now().strftime("%H:%M").to_string();
        let row = || div().flex().items_center().gap_2();
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                row()
                    .child(button(
                        &self.present,
                        ("pdf-show-back", label("pdf.present.back")),
                        Present::previous,
                    ))
                    .child(button(
                        &self.present,
                        ("pdf-show-next", label("pdf.present.next")),
                        Present::next,
                    ))
                    .child(place(present, cx)),
            )
            .child(
                row()
                    .child(clock(present.began.elapsed().as_secs()))
                    .child(button(
                        &self.present,
                        ("pdf-show-reset", label("pdf.present.reset")),
                        Present::reset_timer,
                    ))
                    .child(div().text_color(cx.theme().palette().fg_muted).child(now)),
            )
            .child(
                row()
                    .child(toggle(
                        &self.present,
                        ("pdf-show-black", label("pdf.present.black"), present.black),
                        Present::toggle_black,
                    ))
                    .child(toggle(
                        &self.present,
                        ("pdf-show-laser", label("pdf.present.laser"), present.laser),
                        Present::toggle_laser,
                    ))
                    .child(button(
                        &self.present,
                        ("pdf-show-end", label("pdf.present.end")),
                        Present::close,
                    )),
            )
    }

    fn audience(&self, window: &Window, cx: &App) -> AnyElement {
        let present = self.present.read(cx);
        let room = window.viewport_size();
        let size = fit(present.seen(present.page, cx), (room.width, room.height));
        let (click, back) = (self.present.clone(), self.present.clone());
        div()
            .id("pdf-show-audience")
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui::black())
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                click.update(cx, |present, cx| present.next(cx))
            })
            .on_mouse_down(MouseButton::Right, move |_, _, cx| {
                back.update(cx, |present, cx| present.previous(cx))
            })
            .on_mouse_move(self.moves())
            .child(stage(present, size, place(present, cx), &self.shown_at, cx))
            .into_any_element()
    }

    fn presenter(&self, window: &Window, cx: &App) -> AnyElement {
        let present = self.present.read(cx);
        let theme = cx.theme();
        let room = window.viewport_size();
        let big = fit(
            present.seen(present.page, cx),
            (room.width * 0.6, room.height * 0.8),
        );
        let current = Viewer::text(cx, "pdf.present.current", &[]);
        let notes = present.split(present.page, cx).then(|| {
            let size = fit(
                present.seen(present.page, cx),
                (room.width * 0.3, room.height * 0.4),
            );
            let label = Viewer::text(cx, "pdf.present.notes", &[]);
            page(present, (present.page, true), size, label, cx)
        });
        let next = match present.upcoming() {
            Some(at) => {
                let small = fit(present.seen(at, cx), (room.width * 0.3, room.height * 0.35));
                page(
                    present,
                    (at, false),
                    small,
                    Viewer::text(cx, "pdf.present.upcoming", &[]),
                    cx,
                )
            }
            None => div()
                .text_color(theme.palette().fg_muted)
                .child(Viewer::text(cx, "pdf.present.last", &[]))
                .into_any_element(),
        };
        div()
            .id("pdf-show-presenter")
            .size_full()
            .on_mouse_move(self.moves())
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .bg(theme.palette().surface)
            .text_color(theme.palette().fg)
            .text_size(theme.text_size(TextSize::Lg))
            .child(self.bar(cx))
            .child(
                div()
                    .flex()
                    .gap_6()
                    .flex_1()
                    .min_h_0()
                    .child(stage(present, big, current, &self.shown_at, cx))
                    .child(div().flex().flex_col().gap_2().child(next).children(notes)),
            )
            .into_any_element()
    }
}

impl Render for Screen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let which = usize::from(self.presenter);
        self.present
            .update(cx, |present, _| present.free(which, window));
        let shown = match self.presenter {
            true => self.presenter(window, cx),
            false => self.audience(window, cx),
        };
        let keys = self.present.clone();
        // Keys reach ancestors of the focused scope.
        div()
            .size_full()
            .font_family(cx.theme().font_family.clone())
            .on_key_down(move |event, _, cx| {
                if keys.update(cx, |present, cx| present.key(&event.keystroke, cx)) {
                    cx.stop_propagation();
                }
            })
            .child(FocusScope::new(&self.focus).root().size_full().child(shown))
    }
}
