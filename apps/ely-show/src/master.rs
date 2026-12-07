//! The slide master: its style, logo and text.

use std::{io, path::Path};

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::DescriptionList,
    forms::{Choice, ColorPalette, Input, Select, TextInput},
    primitives::Severity,
    theme::ControlSize,
};
use ely_lok::{Doc, Worker, show};
use ely_office::prelude::*;
use gpui::{
    AnyElement, App, AppContext as _, Context, Hsla, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, Window, div, rgb,
};

use crate::deck::Deck;
use crate::design::{Panel, on_deck};
use crate::object::twips;

/// Backgrounds; the kernel inks text to contrast.
const STYLES: [u32; 8] = [
    0xFFFFFF, 0xF5EFE0, 0xE3EEF8, 0x252525, 0x000000, 0x14213D, 0x1B4332, 0x5A1A2B,
];

/// Where a logo or a text goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Corner {
    TopLeft,
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
}

const CORNERS: [Corner; 4] = [
    Corner::TopLeft,
    Corner::TopRight,
    Corner::BottomLeft,
    Corner::BottomRight,
];

/// What goes on every master.
#[derive(Clone)]
pub enum Mark {
    /// The picture as PNG, and its pixels.
    Logo(Vec<u8>, (u32, u32)),
    Text(String),
    /// Each slide's own number.
    Number,
}

impl Corner {
    /// Its name in the menu's keys and values.
    fn word(self) -> &'static str {
        match self {
            Corner::TopLeft => "top_left",
            Corner::TopRight => "top_right",
            Corner::BottomLeft => "bottom_left",
            Corner::BottomRight => "bottom_right",
        }
    }

    fn right(self) -> bool {
        matches!(self, Corner::TopRight | Corner::BottomRight)
    }

    /// Left and top of a `w` by `h` box.
    fn place(self, (w, h): (i64, i64), (slide_w, slide_h): (i64, i64)) -> (i64, i64) {
        let margin = slide_h * 3 / 100;
        let x = if self.right() {
            slide_w - w - margin
        } else {
            margin
        };
        let top = matches!(self, Corner::TopLeft | Corner::TopRight);
        let y = if top { margin } else { slide_h - h - margin };
        (x, y)
    }
}

/// A logo: an eighth wide, a fifth tall at most.
fn logo_size((pixels_w, pixels_h): (u32, u32), (slide_w, slide_h): (i64, i64)) -> (i64, i64) {
    let (pw, ph) = (i64::from(pixels_w.max(1)), i64::from(pixels_h.max(1)));
    let wide = slide_w / 8;
    let tall = wide * ph / pw;
    let most = slide_h / 5;
    match tall > most {
        true => ((most * pw / ph).max(1), most),
        false => (wide, tall.max(1)),
    }
}

/// Puts `mark` on the page; direct, as typed keys lag.
fn stamp(worker: &mut Worker, doc: &Doc, mark: &Mark, corner: Corner) -> io::Result<()> {
    // The size as this master has it now.
    let slide = crate::design::mm100(doc.size(worker)?);
    // An open text edit would take the mark.
    worker.run(doc, "object.deselect", &["false"])?;
    let size = match mark {
        Mark::Logo(png, pixels) => {
            // Bytes read once; the lock never waits on a disk.
            worker.paste(doc, "image/png", png)?;
            let (w, h) = logo_size(*pixels, slide);
            worker.run(doc, "object.width", &[&twips(w).to_string()])?;
            worker.run(doc, "object.height", &[&twips(h).to_string()])?;
            (w, h)
        }
        Mark::Text(text) => {
            // A paste with nothing marked makes a fitted box.
            worker.paste(doc, "text/plain;charset=utf-8", text.as_bytes())?;
            made(worker, doc)?
        }
        Mark::Number => {
            worker.run(doc, "slide.number", &[])?;
            made(worker, doc)?
        }
    };
    let (x, y) = corner.place(size, slide);
    worker.run(
        doc,
        "object.move",
        &[&twips(x).to_string(), &twips(y).to_string()],
    )
}

/// The new box's size; it ends marked alone.
fn made(worker: &mut Worker, doc: &Doc) -> io::Result<(i64, i64)> {
    let read = show::objects(&worker.values(doc, show::OBJECTS)?)?;
    match read.selection {
        Some(made) if made.count == 1 && !made.editing => Ok((made.rect.2, made.rect.3)),
        marked => Err(io::Error::other(format!(
            "the mark made no box of its own: {marked:?}"
        ))),
    }
}

/// Runs `each` on every master, as the kernel stands now.
fn each_master(
    worker: &mut Worker,
    doc: &Doc,
    each: impl Fn(&mut Worker, &Doc) -> io::Result<()>,
) -> io::Result<()> {
    // Queued work may change the view or masters first.
    let design = show::design(&worker.values(doc, show::DESIGN)?)?;
    let (inside, count) = (design.master_view, design.masters.len());
    let shown = doc.sheets(worker)?.current;
    log::info!("show: changes {count} masters, in the master view {inside}");
    if !inside {
        worker.run(doc, "master.edit", &[])?;
    }
    let done = (0..count).try_for_each(|part| {
        doc.show_sheet(worker, part)?;
        each(worker, doc)
    });
    let back = match inside {
        true => doc.show_sheet(worker, shown).map(drop),
        false => worker
            .run(doc, "master.close", &[])
            .and_then(|()| doc.show_sheet(worker, shown).map(drop)),
    };
    done.and(back)
}

impl Deck {
    /// Runs `each` on each master of tab `id`, either view.
    fn on_masters(
        &mut self,
        id: u64,
        each: impl Fn(&mut Worker, &Doc) -> io::Result<()> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let write = move |worker: &mut Worker, doc: &Doc| each_master(worker, doc, each);
        let then =
            move |deck: &mut Self, done: io::Result<()>, _: &mut Window, cx: &mut Context<Self>| {
                if let Err(error) = done {
                    deck.engine_failed(&error.to_string(), cx);
                }
                deck.redrawn(id, cx);
            };
        self.write_in(id, write, ely_office::wrote, then, cx);
    }

    /// Reads again; a master's change repaints every slide.
    fn redrawn(&mut self, id: u64, cx: &mut Context<Self>) {
        self.force_reread(id, cx);
        self.repaint_all(id, cx);
    }

    /// One background on every master; slides inherit it.
    pub fn style_masters(&mut self, color: u32, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return;
        };
        // A master's color is its background style (0186).
        let fill = move |worker: &mut Worker, doc: &Doc| {
            worker.run(doc, "page.fill", &[&color.to_string()])
        };
        self.on_masters(id, fill, cx);
    }

    /// A logo or text on every master of tab `id`.
    pub fn stamp_masters(&mut self, id: u64, mark: Mark, corner: Corner, cx: &mut Context<Self>) {
        self.on_masters(id, move |worker, doc| stamp(worker, doc, &mark, corner), cx);
    }

    /// Picks a logo and puts it on every master.
    pub(crate) fn pick_logo(&mut self, corner: Corner, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return;
        };
        self.pick(false, cx, move |deck, path: std::path::PathBuf, cx| {
            // Held till the insert is queued; the tab stays put.
            let Some(busy) = deck.tab(id).map(|tab| std::rc::Rc::clone(&tab.busy)) else {
                return log::warn!("show: tab {id} closed before its logo");
            };
            // Read here; other tabs never wait on a far disk.
            let read = cx.background_spawn(async move { logo(&path) });
            cx.spawn(async move |deck, cx| {
                let read = read.await;
                let done = deck.update(cx, |deck, cx| match read {
                    Ok((png, pixels)) => {
                        deck.stamp_masters(id, Mark::Logo(png, pixels), corner, cx)
                    }
                    Err(error) => {
                        log::warn!("show: no logo from the picked file: {error}");
                        let error = error.to_string();
                        let text = Deck::text(cx, "show.master.bad_logo", &[("error", &error)]);
                        deck.toast(text, Severity::Danger, cx)
                    }
                });
                drop(busy);
                if let Err(error) = done {
                    log::warn!("show: the window closed before the logo: {error}");
                }
            })
            .detach();
        });
    }

    /// Runs slide-only `command`, unless the masters show by then.
    pub(crate) fn on_slide(
        &mut self,
        command: &'static str,
        values: Vec<String>,
        after: fn(&mut Self, u64, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.core.active() else {
            return;
        };
        let write = move |worker: &mut Worker, doc: &Doc| -> io::Result<bool> {
            if show::design(&worker.values(doc, show::DESIGN)?)?.master_view {
                return Ok(false);
            }
            let values: Vec<&str> = values.iter().map(String::as_str).collect();
            worker.run(doc, command, &values)?;
            Ok(true)
        };
        let then = move |deck: &mut Self,
                         done: io::Result<bool>,
                         _: &mut Window,
                         cx: &mut Context<Self>| {
            match done {
                Ok(true) => {}
                Ok(false) => {
                    log::warn!("show: {command} skipped; the master view shows");
                    let text = Deck::text(cx, "show.slide.in_masters", &[]);
                    deck.toast(text, Severity::Warning, cx)
                }
                Err(error) => deck.engine_failed(&error.to_string(), cx),
            }
            after(deck, id, cx);
        };
        self.write_in(id, write, ely_office::wrote_if, then, cx);
    }

    /// The shown slide's own background.
    pub fn fill_slide(&mut self, color: u32, cx: &mut Context<Self>) {
        self.on_slide("page.fill", vec![color.to_string()], Self::redrawn, cx);
    }

    /// The shown slide drops its own background for the style.
    pub fn follow_style(&mut self, cx: &mut Context<Self>) {
        self.on_slide("page.follow", Vec::new(), Self::redrawn, cx);
    }

    /// Hides, or shows, the master's objects on this slide.
    pub fn toggle_master_objects(&mut self, cx: &mut Context<Self>) {
        self.on_slide("slide.master_objects", Vec::new(), Self::redrawn, cx);
    }

    /// Enters or leaves the masters, as the kernel stands then.
    pub fn toggle_masters(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return;
        };
        let write = |worker: &mut Worker, doc: &Doc| {
            let inside = show::design(&worker.values(doc, show::DESIGN)?)?.master_view;
            worker.run(
                doc,
                if inside {
                    "master.close"
                } else {
                    "master.edit"
                },
                &[],
            )
        };
        let then =
            move |deck: &mut Self, done: io::Result<()>, _: &mut Window, cx: &mut Context<Self>| {
                if let Err(error) = done {
                    deck.engine_failed(&error.to_string(), cx);
                }
                deck.force_reread(id, cx);
            };
        // A view change: the deck's content stays.
        self.write_in(id, write, |_| false, then, cx);
    }
}

/// The picture as PNG, and its pixels.
fn logo(path: &Path) -> Result<(Vec<u8>, (u32, u32)), image::ImageError> {
    let picture = image::ImageReader::open(path)?
        .with_guessed_format()?
        .decode()?;
    let mut png = io::Cursor::new(Vec::new());
    picture.write_to(&mut png, image::ImageFormat::Png)?;
    Ok((png.into_inner(), (picture.width(), picture.height())))
}

/// The style swatches; `pick` takes the chosen color.
fn styles(
    id: &'static str,
    deck: &gpui::WeakEntity<Deck>,
    pick: fn(&mut Deck, u32, &mut Context<Deck>),
) -> ColorPalette {
    let swatches = STYLES.map(|color| (format!("#{color:06X}"), Hsla::from(rgb(color))));
    let deck = deck.clone();
    ColorPalette::new(id, swatches.clone())
        .columns(8)
        .on_change(move |color, _, cx| {
            match swatches.iter().position(|(_, swatch)| *swatch == color) {
                Some(at) => on_deck(&deck, cx, |deck, cx| pick(deck, STYLES[at], cx)),
                None => log::error!("show: the palette gave a color it lacks"),
            }
        })
}

impl Panel {
    /// The shown slide's own changes over its master.
    pub(crate) fn own_view(&self, cx: &App) -> AnyElement {
        let label = |key: &str| Deck::text(cx, key, &[]);
        let deck = self.deck.clone();
        let hide = Button::new("show-master-objects", label("show.slide.master_objects"))
            .size(ControlSize::Sm)
            .on_click(move |_, _, cx| on_deck(&deck, cx, Deck::toggle_master_objects));
        let deck = self.deck.clone();
        let follow = Button::new("show-slide-follow", label("show.slide.follow"))
            .size(ControlSize::Sm)
            .on_click(move |_, _, cx| on_deck(&deck, cx, Deck::follow_style));
        DescriptionList::new()
            .stacked()
            .item(
                label("show.master.style"),
                styles("show-all-fill", &self.deck, Deck::style_masters),
            )
            .item(
                label("show.slide.background"),
                styles("show-slide-fill", &self.deck, Deck::fill_slide),
            )
            .item(
                label("show.slide.master"),
                div().flex().flex_wrap().gap_2().child(hide).child(follow),
            )
            .into_any_element()
    }

    /// What every slide takes from the master view.
    pub(crate) fn master_view(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let name = Deck::text(cx, "show.master.text", &[]);
        let key = SharedString::from("show-master-text");
        let input =
            window.use_keyed_state(key, cx, |window, cx| TextInput::new(window, cx).label(name));
        let label = |key: &str| Deck::text(cx, key, &[]);
        let corners =
            CORNERS.map(|at| Choice::new(at.word(), label(&format!("show.master.{}", at.word()))));
        let panel = cx.weak_entity();
        let place = Select::new("show-master-corner", corners)
            .label(label("show.master.position"))
            .selected(self.corner.word())
            .on_change(move |value, _, cx| {
                let picked = CORNERS.into_iter().find(|at| at.word() == value.as_ref());
                if let (Some(corner), Some(panel)) = (picked, panel.upgrade()) {
                    panel.update(cx, |panel, cx| {
                        panel.corner = corner;
                        cx.notify()
                    })
                }
            });
        let corner = self.corner;
        let deck = self.deck.clone();
        let logo = Button::new("show-master-logo", label("show.master.logo"))
            .size(ControlSize::Sm)
            .on_click(move |_, _, cx| on_deck(&deck, cx, |deck, cx| deck.pick_logo(corner, cx)));
        let (deck, typed) = (self.deck.clone(), input.clone());
        let words = Button::new("show-master-add-text", label("show.master.add_text"))
            .size(ControlSize::Sm)
            .variant(ButtonVariant::Secondary)
            .on_click(move |_, _, cx| {
                let text = typed.read(cx).text().trim().to_string();
                if !text.is_empty() {
                    on_deck(&deck, cx, |deck, cx| {
                        if let Some(id) = deck.core.active() {
                            deck.stamp_masters(id, Mark::Text(text), corner, cx)
                        }
                    })
                }
            });
        let deck = self.deck.clone();
        let number = Button::new("show-master-add-number", label("show.master.add_number"))
            .size(ControlSize::Sm)
            .variant(ButtonVariant::Secondary)
            .on_click(move |_, _, cx| {
                on_deck(&deck, cx, |deck, cx| {
                    if let Some(id) = deck.core.active() {
                        deck.stamp_masters(id, Mark::Number, corner, cx)
                    }
                })
            });
        let field = Input::new(&input);
        DescriptionList::new()
            .stacked()
            .item(
                label("show.master.style"),
                styles("show-master-fill", &self.deck, Deck::style_masters),
            )
            .item(
                label("show.master.position"),
                div().w_full().max_w_48().child(place),
            )
            .item(label("show.master.logo_title"), div().flex().child(logo))
            .item(
                label("show.master.text"),
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .items_start()
                    .child(div().w_full().child(field))
                    .child(div().flex().flex_wrap().gap_2().child(words).child(number)),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_stay_inside_their_corner() {
        let slide = (28_000, 15_750);
        assert_eq!(Corner::TopLeft.place((1000, 500), slide), (472, 472));
        assert_eq!(
            Corner::BottomRight.place((1000, 500), slide),
            (26_528, 14_778)
        );
    }

    #[test]
    fn a_logo_keeps_its_shape_and_stays_small() {
        let slide = (28_000, 15_750);
        assert_eq!(logo_size((400, 200), slide), (3500, 1750));
        assert_eq!(logo_size((100, 400), slide), (787, 3150));
    }
}
