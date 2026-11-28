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
    AnyElement, App, Context, Hsla, IntoElement as _, ParentElement as _,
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

const CORNERS: [Corner; 4] = [Corner::TopLeft, Corner::TopRight, Corner::BottomLeft, Corner::BottomRight];

/// What goes on every master.
#[derive(Clone)]
pub enum Mark {
    /// The picture's URL and its pixels.
    Logo(String, (u32, u32)),
    Text(String),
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

    /// Left and top of a `w` by `h` box on the slide.
    fn place(self, (w, h): (i64, i64), (slide_w, slide_h): (i64, i64)) -> (i64, i64) {
        let margin = slide_h * 3 / 100;
        let x = if self.right() { slide_w - w - margin } else { margin };
        let top = matches!(self, Corner::TopLeft | Corner::TopRight);
        let y = if top { margin } else { slide_h - h - margin };
        (x, y)
    }
}

/// A logo's size: an eighth wide, a fifth tall at most.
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

/// Puts `mark` on the shown page.
// All direct: typed keys land after later commands.
fn stamp(worker: &mut Worker, doc: &Doc, mark: &Mark, corner: Corner, slide: (i64, i64)) -> io::Result<()> {
    let size = match mark {
        Mark::Logo(url, pixels) => {
            worker.run(doc, "image.insert", &[url])?;
            let (w, h) = logo_size(*pixels, slide);
            worker.run(doc, "object.width", &[&twips(w).to_string()])?;
            worker.run(doc, "object.height", &[&twips(h).to_string()])?;
            (w, h)
        }
        Mark::Text(text) => {
            // A paste with nothing marked makes a fitted box.
            worker.paste(doc, "text/plain;charset=utf-8", text.as_bytes())?;
            let read = show::objects(&worker.values(doc, show::OBJECTS)?)?;
            let made = read.selection.ok_or_else(|| io::Error::other("the pasted text made no box"))?;
            (made.rect.2, made.rect.3)
        }
    };
    let (x, y) = corner.place(size, slide);
    worker.run(doc, "object.move", &[&twips(x).to_string(), &twips(y).to_string()])
}

impl Deck {
    /// Runs `each` on every master, from either view.
    fn on_masters(
        &mut self,
        each: impl Fn(&mut Worker, &Doc) -> io::Result<()> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let Some(count) = tab.extra.design.as_ref().map(|design| design.masters.len()) else {
            return log::warn!("show: tab {} has no design read; masters unchanged", tab.id);
        };
        let (id, inside, shown) = (tab.id, tab.extra.masters, tab.extra.slides.current);
        log::info!("show: changes {count} masters");
        let write = move |worker: &mut Worker, doc: &Doc| {
            if !inside {
                worker.run(doc, "master.edit", &[])?;
            }
            let done = (0..count).try_for_each(|part| {
                doc.show_sheet(worker, part)?;
                each(worker, doc)
            });
            let back = match inside {
                true => doc.show_sheet(worker, shown),
                false => worker.run(doc, "master.close", &[]).and_then(|()| doc.show_sheet(worker, shown)),
            };
            done.and(back)
        };
        let then = move |deck: &mut Self, done: io::Result<()>, _: &mut Window, cx: &mut Context<Self>| {
            if let Err(error) = done {
                deck.engine_failed(&error.to_string(), cx);
            }
            deck.redrawn(id, cx);
        };
        self.write_in(id, write, then, cx);
    }

    /// Reads again; fills and masters leave no undo step.
    fn redrawn(&mut self, id: u64, cx: &mut Context<Self>) {
        self.force_reread(id, cx);
        self.repaint_all(id, cx);
    }

    /// One background on every master; slides inherit it.
    pub fn style_masters(&mut self, color: u32, cx: &mut Context<Self>) {
        // Masters keep a fill only as a picture.
        let picture = match swatch(color) {
            Ok(picture) => picture,
            Err(error) => {
                log::warn!("show: no picture for the style: {error}");
                return self.engine_failed(&error.to_string(), cx);
            }
        };
        let fill = move |worker: &mut Worker, doc: &Doc| {
            worker.run(doc, "master.background", &[&ely_lok::file_url(picture.path())])
        };
        self.on_masters(fill, cx);
    }

    /// A logo or a text on every master.
    pub fn stamp_masters(&mut self, mark: Mark, corner: Corner, cx: &mut Context<Self>) {
        let Some(slide) = self.active_tab().filter(|tab| tab.extra.masters).map(|tab| tab.extra.shown_size()) else {
            return;
        };
        self.on_masters(move |worker, doc| stamp(worker, doc, &mark, corner, slide), cx);
    }

    /// Picks a logo and puts it on every master.
    fn pick_logo(&mut self, corner: Corner, cx: &mut Context<Self>) {
        self.pick(false, cx, move |deck, path: std::path::PathBuf, cx| {
            match pixels(&path) {
                Ok(pixels) => {
                    let mark = Mark::Logo(ely_lok::file_url(&path), pixels);
                    deck.stamp_masters(mark, corner, cx)
                }
                Err(error) => {
                    log::warn!("show: no logo from the picked file: {error}");
                    let error = error.to_string();
                    let text = Deck::text(cx, "show.master.bad_logo", &[("error", &error)]);
                    deck.toast(text, Severity::Danger, cx)
                }
            }
        });
    }

    /// The shown slide's own background.
    pub fn fill_slide(&mut self, color: u32, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return;
        };
        self.run_in(Some(id), "page.fill", &[&color.to_string()], cx);
        self.redrawn(id, cx);
    }

    /// Hides, or shows, the master's objects on this slide.
    pub fn toggle_master_objects(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return;
        };
        self.run_in(Some(id), "slide.master_objects", &[], cx);
        self.redrawn(id, cx);
    }
}

/// A one-color picture, gone when dropped.
fn swatch(color: u32) -> io::Result<tempfile::NamedTempFile> {
    let [_, red, green, blue] = color.to_be_bytes();
    let picture = tempfile::Builder::new().prefix("ely-style-").suffix(".png").tempfile()?;
    image::RgbImage::from_pixel(16, 9, image::Rgb([red, green, blue]))
        .save(picture.path())
        .map_err(io::Error::other)?;
    Ok(picture)
}

fn pixels(path: &Path) -> Result<(u32, u32), image::ImageError> {
    image::image_dimensions(path)
}

/// The style swatches; `pick` takes the chosen color.
fn styles(
    id: &'static str,
    deck: &gpui::WeakEntity<Deck>,
    pick: fn(&mut Deck, u32, &mut Context<Deck>),
) -> ColorPalette {
    let swatches = STYLES.map(|color| (format!("#{color:06X}"), Hsla::from(rgb(color))));
    let deck = deck.clone();
    ColorPalette::new(id, swatches.clone()).columns(8).on_change(move |color, _, cx| {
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
        DescriptionList::new()
            .stacked()
            .item(label("show.master.style"), styles("show-all-fill", &self.deck, Deck::style_masters))
            .item(label("show.slide.background"), styles("show-slide-fill", &self.deck, Deck::fill_slide))
            .item(label("show.slide.master"), div().flex().child(hide))
            .into_any_element()
    }

    /// What every slide takes from the master view.
    pub(crate) fn master_view(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let name = Deck::text(cx, "show.master.text", &[]);
        let key = SharedString::from("show-master-text");
        let input = window.use_keyed_state(key, cx, |window, cx| TextInput::new(window, cx).label(name));
        let label = |key: &str| Deck::text(cx, key, &[]);
        let corners = CORNERS.map(|at| Choice::new(at.word(), label(&format!("show.master.{}", at.word()))));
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
                    on_deck(&deck, cx, |deck, cx| deck.stamp_masters(Mark::Text(text), corner, cx))
                }
            });
        let field = Input::new(&input);
        DescriptionList::new()
            .stacked()
            .item(label("show.master.style"), styles("show-master-fill", &self.deck, Deck::style_masters))
            .item(label("show.master.position"), div().w_full().max_w_48().child(place))
            .item(label("show.master.logo_title"), div().flex().child(logo))
            .item(
                label("show.master.text"),
                div().flex().flex_col().gap_2().items_start().child(div().w_full().child(field)).child(words),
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
        assert_eq!(Corner::BottomRight.place((1000, 500), slide), (26_528, 14_778));
    }

    #[test]
    fn a_logo_keeps_its_shape_and_stays_small() {
        let slide = (28_000, 15_750);
        assert_eq!(logo_size((400, 200), slide), (3500, 1750));
        assert_eq!(logo_size((100, 400), slide), (787, 3150));
    }
}
