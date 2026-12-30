//! The properties panel (DOC-02 to 08).

mod bar;
#[cfg(test)]
pub(crate) mod bar_tests;
mod borders;
mod builtin;
#[cfg(test)]
mod chinese;
mod groups;
#[cfg(test)]
mod indent_tests;
#[cfg(test)]
mod layout_tests;
pub(crate) mod levels;
#[cfg(test)]
mod levels_tests;
mod object;
#[cfg(test)]
mod object_tests;
mod page;
mod pairs;
mod paragraph;
mod sheet;
mod styles;
mod table;
#[cfg(test)]
mod table_tests;
#[cfg(test)]
mod tests;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use ely_gpui_component::{
    data_display::PropertyGrid, forms::TextInput, layout::ScrollArea, overlays::PromptDialog,
};
use ely_lok::{Doc, LokError, LokView, Reported, Worker};
use ely_office::panel::Panel as _;
use gpui::{
    App, Context, Entity, EventEmitter, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, Window, div,
};

use crate::docs::Docs;
pub use bar::Bar;

/// How long edits rest before used styles are read.
const EDITS_PAUSE: std::time::Duration = std::time::Duration::from_millis(800);

/// The active document the panel edits.
struct Shown {
    view: Entity<LokView>,
    doc: Doc,
    paragraph: Vec<SharedString>,
    /// Read only while the pickers show the styles in use.
    used_styles: Vec<SharedString>,
    character: Vec<SharedString>,
    pages: Vec<SharedString>,
    tables: Vec<SharedString>,
    _observe: Subscription,
    _errors: Subscription,
}

pub struct Props {
    worker: Arc<Mutex<Worker>>,
    shown: Option<Shown>,
    fonts: Vec<SharedString>,
    /// What the font box last showed but a listed name.
    unlisted: Option<String>,
    /// Re-read the styles once input lands.
    reload: bool,
    /// The edits seen; the read of used styles after.
    edited: u64,
    counting: Option<gpui::Task<()>>,
    /// The family a new style goes to: "1" or "2".
    naming: Option<&'static str>,
    /// The read-only original covers the document.
    locked: bool,
    /// Which paragraph styles the style pickers show.
    style_filter: styles::StyleFilter,
    /// The line the border buttons draw, paragraphs' and tables'.
    border_line: borders::Line,
    tab_at: f64,
    /// Two-value edits awaiting the kernel's echo.
    pending: HashMap<&'static str, pairs::Sent>,
    /// Page edits awaiting the kernel's echo.
    sheet_sent: Option<sheet::Sent>,
    /// Sizing keeps the ratio, until an object is let go.
    lock_ratio: bool,
}

impl EventEmitter<LokError> for Props {}

/// A command was asked for under the original.
pub struct Held;

impl EventEmitter<Held> for Props {}

impl Props {
    pub fn new(worker: Arc<Mutex<Worker>>) -> Self {
        Props {
            worker,
            shown: None,
            fonts: Vec::new(),
            unlisted: None,
            reload: false,
            edited: 0,
            counting: None,
            naming: None,
            locked: false,
            style_filter: styles::StyleFilter::Common,
            border_line: borders::Line::default(),
            tab_at: 1.0,
            pending: HashMap::new(),
            sheet_sent: None,
            lock_ratio: true,
        }
    }

    /// Whether the new-style prompt is open.
    pub(crate) fn naming(&self) -> bool {
        self.naming.is_some()
    }

    /// Greys every command while the original covers the document.
    pub fn lock(&mut self, locked: bool, cx: &mut Context<Self>) {
        if self.locked != locked {
            self.locked = locked;
            // Its prompt would name a style of the hidden document.
            self.naming = None;
            cx.notify();
        }
    }

    /// Follows the active tab; reads the kernel lists on change.
    pub fn show(&mut self, tab: Option<(&Entity<LokView>, &Doc)>, cx: &mut Context<Self>) {
        let id = tab.map(|(view, _)| view.entity_id());
        if self.shown.as_ref().map(|shown| shown.view.entity_id()) == id {
            return;
        }
        self.shown = None;
        self.naming = None;
        self.lock_ratio = true;
        self.pending.clear();
        self.sheet_sent = None;
        let Some((view, doc)) = tab else {
            return;
        };
        self.edited = view.read(cx).edited();
        self.counting = None;
        let observe = cx.subscribe(view, |props, view, _: &Reported, cx| {
            props.count_later(view.read(cx).edited(), cx);
            if props.reload && view.read(cx).settled() {
                props.reload = false;
                props.read_styles(cx);
            }
            props.track_pairs(cx);
            props.track_sheet(cx);
            props.note_unlisted(cx);
            props.lock_ratio |= !props.on_object(cx);
            cx.notify();
        });
        let errors = cx.subscribe(view, |props, _, _: &LokError, _| {
            props.pending.clear();
            props.sheet_sent = None;
        });
        self.shown = Some(Shown {
            view: view.clone(),
            doc: doc.clone(),
            paragraph: Vec::new(),
            used_styles: Vec::new(),
            character: Vec::new(),
            pages: Vec::new(),
            tables: Vec::new(),
            _observe: observe,
            _errors: errors,
        });
        if self.fonts.is_empty() {
            self.read_fonts(doc, cx);
        }
        self.read_styles(cx);
    }

    /// Logs when the font box stops showing a name.
    fn note_unlisted(&mut self, cx: &App) {
        if self.fonts.is_empty() || self.shown.is_none() {
            return;
        }
        let shown = match self.state(".uno:CharFontName", cx) {
            None => Some("no font state".to_string()),
            Some(name) if name.is_empty() => Some("an empty font state".to_string()),
            Some(name) if name.as_ref() == ely_lok::MIXED => Some("a mixed font state".to_string()),
            Some(_) => None,
        };
        if shown != self.unlisted {
            if shown.is_some() {
                // The name is the document's: not logged.
                log::warn!("doc: the font box shows no name");
            }
            self.unlisted = shown;
        }
    }

    /// The kernel's fonts, once read.
    pub(crate) fn fonts(&self) -> &[SharedString] {
        &self.fonts
    }

    /// The installed fonts, read off the window thread.
    fn read_fonts(&mut self, doc: &Doc, cx: &mut Context<Self>) {
        ely_lok::read_off(
            &self.worker,
            doc,
            |worker, doc| {
                ely_lok::commands::fonts(&worker.values(doc, ely_lok::commands::FONTS_NOW)?)
            },
            |props: &mut Props, read, cx| match read {
                Ok(fonts) => {
                    props.fonts = fonts.into_iter().map(Into::into).collect();
                    props.note_unlisted(cx);
                    cx.notify();
                }
                Err(error) => cx.emit(LokError(format!("the font list is unreadable: {error}"))),
            },
            cx,
        );
    }

    /// The shown document's style lists, read off the window thread.
    fn read_styles(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = self.shown.as_ref() else {
            return;
        };
        let view = shown.view.entity_id();
        // The whole body is read: long documents take a while.
        let in_use = self.style_filter == styles::StyleFilter::InUse;
        ely_lok::read_off(
            &self.worker,
            &shown.doc,
            move |worker, doc| {
                let json = worker.values(doc, ".uno:StyleApply")?;
                let list = |family| -> std::io::Result<Vec<SharedString>> {
                    let names = ely_lok::commands::styles(&json, family)?;
                    Ok(names.into_iter().map(Into::into).collect())
                };
                let used = if in_use {
                    let body = worker.values(doc, ely_lok::review::BODY)?;
                    styles::used_from_body(&ely_lok::review::body(&body)?)
                } else {
                    Vec::new()
                };
                Ok((list("2")?, used, list("1")?, list("8")?, list("32")?))
            },
            move |props: &mut Props, read, cx| {
                // Another tab shown since: its own read follows.
                let Some(shown) = props
                    .shown
                    .as_mut()
                    .filter(|shown| shown.view.entity_id() == view)
                else {
                    return;
                };
                match read {
                    Ok((paragraph, used_styles, character, pages, tables)) => {
                        shown.paragraph = paragraph;
                        shown.used_styles = used_styles;
                        shown.character = character;
                        shown.pages = pages;
                        shown.tables = tables;
                        cx.notify();
                    }
                    Err(error) => {
                        cx.emit(LokError(format!("the style list is unreadable: {error}")))
                    }
                }
            },
            cx,
        );
    }

    /// Re-reads the style lists once queued input lands.
    pub fn refresh_lists(&mut self) {
        self.reload = true;
    }

    /// Re-reads the styles in use after one was applied.
    pub fn style_applied(&mut self) {
        self.reload |= self.style_filter == styles::StyleFilter::InUse;
    }

    /// Reads the styles in use again once edits pause.
    fn count_later(&mut self, edited: u64, cx: &mut Context<Self>) {
        if self.edited == edited {
            return;
        }
        self.edited = edited;
        if self.style_filter != styles::StyleFilter::InUse {
            return;
        }
        // The read takes the whole body: typing must not wait.
        self.counting = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(EDITS_PAUSE).await;
            this.update(cx, |props, cx| {
                let Some(shown) = &props.shown else {
                    return;
                };
                if shown.view.read(cx).settled() {
                    props.read_styles(cx);
                } else {
                    props.reload = true;
                }
            })
            .ok();
        }));
    }

    /// Sends one table command to the shown document.
    pub(crate) fn run(&mut self, id: &str, values: &[&str], cx: &mut Context<Self>) {
        self.sends(id, values, cx);
    }

    /// Runs `id`; false when it was refused unsent.
    pub(super) fn sends(&mut self, id: &str, values: &[&str], cx: &mut Context<Self>) -> bool {
        let Some(shown) = &self.shown else {
            return false;
        };
        let at = shown.view.read(cx).read_at();
        self.run_at(&at, id, values, cx)
    }

    /// Runs `id` at `at`, the document its numbers came from.
    pub(super) fn run_at(
        &mut self,
        at: &Doc,
        id: &str,
        values: &[&str],
        cx: &mut Context<Self>,
    ) -> bool {
        if self.locked {
            log::info!("doc: {id} waits while the original shows");
            cx.emit(Held);
            return false;
        }
        if id == "format.style" && values.get(1) == Some(&"ParagraphStyles") {
            self.style_applied();
        }
        let Some(shown) = &self.shown else {
            return false;
        };
        log::info!("doc: panel runs {id}");
        let sent = shown.view.update(cx, |view, _| view.run_at(at, id, values));
        if let Err(error) = &sent {
            cx.emit(LokError(format!("{id}: {error}")));
        }
        sent.is_ok()
    }

    /// A style from the selection; lists reload after.
    fn create_style(&mut self, name: &str, family: &'static str, cx: &mut Context<Self>) {
        self.naming = None;
        self.reload = true;
        self.run("style.new", &[name, family], cx);
        cx.notify();
    }

    /// The new-style prompt, while open.
    fn prompt(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<PromptDialog> {
        let (family, shown) = (self.naming?, self.shown.as_ref()?);
        let field = window.use_keyed_state("doc-style-name", cx, |window, cx| {
            TextInput::new(window, cx)
        });
        let taken = match family {
            "1" => shown.character.clone(),
            _ => shown.paragraph.clone(),
        };
        let title = match family {
            "1" => "doc.style.new_character",
            _ => "doc.style.new_paragraph",
        };
        let this = cx.entity();
        let close = {
            let this = this.clone();
            move |_: &mut Window, cx: &mut App| {
                this.update(cx, |props, cx| {
                    props.naming = None;
                    cx.notify();
                })
            }
        };
        let (empty, exists) = (
            Docs::text(cx, "doc.style.empty", &[]),
            Docs::text(cx, "doc.style.taken", &[]),
        );
        Some(
            PromptDialog::new("doc-style-new", Docs::text(cx, title, &[]), &field, close)
                .label(Docs::text(cx, "doc.style.name", &[]))
                .submit(Docs::text(cx, "doc.style.create", &[]))
                .check(move |text| {
                    let name = text.trim();
                    if name.is_empty() {
                        return Err(empty.clone());
                    }
                    if taken.iter().any(|style| style == name) {
                        return Err(exists.clone());
                    }
                    Ok(())
                })
                .on_submit(move |text, _, cx| {
                    let name = text.trim().to_string();
                    this.update(cx, |props, cx| props.create_style(&name, family, cx))
                }),
        )
    }
}

impl Props {
    /// Whether the panel is about a selected object.
    pub(crate) fn on_object(&self, cx: &App) -> bool {
        (self.shown.as_ref()).is_some_and(|shown| shown.view.read(cx).object())
    }
}

impl Render for Props {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.locked {
            let said = Docs::text(cx, "doc.review.view.read_only", &[]);
            return div().p_3().child(ely_office::panel::muted(said, cx));
        }
        let grid = PropertyGrid::new("doc-props");
        let grid = if self.on_object(cx) {
            grid.group(self.object_group(cx))
        } else {
            // In a table, its group leads, as in Word.
            let grid = match self.state(".uno:DeleteTable", cx).as_deref() {
                Some("enabled") => grid.group(self.table_group(cx)),
                _ => grid,
            };
            grid.group(self.text_group(window, cx))
                .group(self.paragraph_group(cx))
                .group(self.style_group(window, cx))
                .group(self.page_group(cx))
        };
        div()
            .size_full()
            .child(
                ScrollArea::new("doc-props-scroll")
                    .vertical()
                    .size_full()
                    .child(grid),
            )
            .children(self.prompt(window, cx))
    }
}
