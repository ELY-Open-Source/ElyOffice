//! New, and ElyDoc's own dialogs (DOC-01).

use std::rc::Rc;

use ely_gpui_component::{
    buttons::Button,
    documents::{Template as Pick, TemplatePicker},
    forms::TextInput,
    overlays::Dialog as Card,
};
use ely_office::prelude::*;
use ely_ui::commands::New;
use gpui::{AnyElement, App, Context, Entity, IntoElement, ParentElement as _, Window};

use crate::docs::Docs;
use crate::files::TEMPLATES;
use crate::refs::Ask;

/// The tab and view a dialog was asked over.
#[derive(Clone)]
pub struct Over {
    pub tab: u64,
    pub view: Entity<ely_lok::LokView>,
    /// This opening's number: a later dialog never shares it.
    pub opened: u64,
    /// The front changes counted when it opened.
    pub turns: u64,
}

pub enum Dialog {
    Templates,
    Table {
        columns: f64,
        rows: f64,
        over: Over,
    },
    Section {
        over: Over,
    },
    /// Asks before deleting every comment (#148).
    DeleteComments {
        count: usize,
    },
    Symbols {
        query: Entity<TextInput>,
        group: crate::symbols::Group,
        over: Over,
    },
    Ask {
        ask: Ask,
        field: Entity<TextInput>,
        over: Over,
    },
    Formula {
        /// It replaces the selected formula.
        edits: bool,
        /// Its text is LaTeX, not StarMath.
        latex: bool,
        /// The syntax and text the kernel did not take.
        refused: Option<(bool, String)>,
        field: Entity<TextInput>,
        over: Over,
    },
    Watermark {
        field: Entity<TextInput>,
        font: gpui::SharedString,
        angle: i32,
        transparency: i32,
        color: u32,
        over: Over,
    },
    /// Asked over tab `tab`; another tab in front drops it.
    Link {
        tab: u64,
        /// The page shown, its cursor moves and selection then.
        view: Entity<ely_lok::LokView>,
        seen: (u64, Vec<ely_lok::Rect>),
        text: Entity<TextInput>,
        url: Entity<TextInput>,
        /// The selection's text, as read.
        selected: String,
    },
    Reference {
        marks: Vec<String>,
        mark: String,
        show: &'static str,
        over: Over,
    },
    Output {
        tab: u64,
        print: bool,
        format: crate::output::Format,
        all: bool,
        pdf: ely_lok::Pdf,
    },
    /// Asked over tab `tab`; another tab in front drops it.
    GoToPage {
        field: Entity<TextInput>,
        tab: u64,
        view: Entity<ely_lok::LokView>,
    },
    /// Word and character counts for tab `tab`.
    WordCount {
        tab: u64,
        view: Entity<ely_lok::LokView>,
    },
    /// What draws the fonts tab `tab` lacks (#264).
    Fonts {
        tab: u64,
        view: Entity<ely_lok::LokView>,
    },
    /// The reading colour being picked (#189).
    Tint {
        color: gpui::Hsla,
    },
}

impl Dialog {
    /// What a callback rendered for this dialog matches.
    pub fn key(&self) -> (std::mem::Discriminant<Dialog>, Option<u64>) {
        let at = match self {
            Dialog::GoToPage { tab, .. }
            | Dialog::WordCount { tab, .. }
            | Dialog::Fonts { tab, .. }
            | Dialog::Link { tab, .. }
            | Dialog::Output { tab, .. } => Some(*tab),
            _ => self.opened(),
        };
        (std::mem::discriminant(self), at)
    }

    /// The opening's number, for dialogs asked over a tab.
    pub fn opened(&self) -> Option<u64> {
        self.asked().map(|over| over.opened)
    }

    /// The tab a dialog asked over holds.
    pub fn asked(&self) -> Option<&Over> {
        match self {
            Dialog::Table { over, .. }
            | Dialog::Section { over }
            | Dialog::Symbols { over, .. }
            | Dialog::Ask { over, .. }
            | Dialog::Formula { over, .. }
            | Dialog::Watermark { over, .. }
            | Dialog::Reference { over, .. } => Some(over),
            _ => None,
        }
    }

    /// The tab and view it serves.
    pub fn over(&self) -> Option<(u64, &Entity<ely_lok::LokView>)> {
        match self {
            Dialog::GoToPage { tab, view, .. }
            | Dialog::WordCount { tab, view }
            | Dialog::Fonts { tab, view }
            | Dialog::Link { tab, view, .. } => Some((*tab, view)),
            Dialog::Table { over, .. }
            | Dialog::Section { over }
            | Dialog::Symbols { over, .. }
            | Dialog::Ask { over, .. }
            | Dialog::Formula { over, .. }
            | Dialog::Watermark { over, .. }
            | Dialog::Reference { over, .. } => Some((over.tab, &over.view)),
            Dialog::Templates
            | Dialog::DeleteComments { .. }
            | Dialog::Output { .. }
            | Dialog::Tint { .. } => None,
        }
    }
}

impl Docs {
    pub fn on_new(&mut self, _: &New, _: &mut Window, cx: &mut Context<Self>) {
        self.dialog = Some(Dialog::Templates);
        cx.notify();
    }

    /// Closes the dialog `key` names, if it is still open.
    pub(crate) fn close_dialog(
        &mut self,
        key: (std::mem::Discriminant<Dialog>, Option<u64>),
        cx: &mut Context<Self>,
    ) {
        if self.dialog.as_ref().is_some_and(|open| open.key() == key) {
            self.dismissed = self.dialog.take().and_then(|closed| closed.opened());
            // Good only for a confirm in this same event.
            let (this, closed) = (cx.entity().downgrade(), self.dismissed);
            cx.defer(move |cx| {
                let _ = this.update(cx, |docs, _| {
                    docs.dismissed = docs.dismissed.filter(|was| Some(*was) != closed)
                });
            });
            cx.notify();
        }
    }

    /// The open dialog, if any.
    pub fn dialog_element(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let this = cx.entity();
        let dismiss = {
            let (this, key) = (this.clone(), self.dialog.as_ref()?.key());
            // A late close leaves a newer dialog open.
            move |_: &mut Window, cx: &mut App| {
                this.update(cx, |docs, cx| docs.close_dialog(key, cx))
            }
        };
        let card = match self.dialog.as_ref()? {
            Dialog::Templates => templates(this, dismiss, cx),
            Dialog::Section { over } => {
                return Some(
                    crate::insert::section_dialog(this, over, dismiss, cx).into_any_element(),
                );
            }
            Dialog::DeleteComments { count } => {
                return Some(
                    crate::review::delete_comments_dialog(this, *count, dismiss, cx)
                        .into_any_element(),
                );
            }
            Dialog::Fonts { view, .. } => {
                crate::stand_ins::dialog(this, (view, &self.props), dismiss, cx)
            }
            Dialog::Tint { color } => crate::tint::tint_dialog(this, *color, dismiss, cx),
            Dialog::Symbols { query, group, over } => crate::symbols::symbol_dialog(
                this,
                (query, *group, &self.recent_symbols, over),
                dismiss,
                cx,
            ),
            Dialog::Ask { ask, field, over } => {
                let prompt = crate::refs::ask_dialog(this, (ask, field, over), dismiss, cx);
                return Some(prompt.into_any_element());
            }
            Dialog::Formula {
                edits,
                latex,
                refused,
                field,
                over,
            } => {
                // Gone once the text or its syntax changes.
                let refused = (refused.as_ref())
                    .is_some_and(|(was, text)| was == latex && text == field.read(cx).text());
                crate::refs::formula_dialog(
                    this,
                    (*edits, *latex, refused),
                    (field, over),
                    dismiss,
                    cx,
                )
            }
            Dialog::Watermark {
                field,
                font,
                angle,
                transparency,
                color,
                over,
            } => crate::refs::watermark_dialog(
                this,
                crate::refs::WatermarkFields {
                    field,
                    font,
                    angle: *angle,
                    transparency: *transparency,
                    color: *color,
                    over,
                    fonts: self.props.read(cx).fonts(),
                },
                dismiss,
                cx,
            ),
            Dialog::Link { text, url, .. } => {
                crate::refs::link_dialog(this, (text, url), dismiss, cx)
            }
            Dialog::Reference {
                marks,
                mark,
                show,
                over,
            } => crate::refs::reference_dialog(this, (marks, mark, show, over), dismiss, cx),
            Dialog::Output {
                tab,
                print,
                format,
                all,
                pdf,
            } => {
                let last = self
                    .tab(*tab)
                    .expect("a modal keeps its tab")
                    .view
                    .read(cx)
                    .pages()
                    .len();
                let last = u32::try_from(last).expect("a page count");
                crate::output::output_dialog(this, (*print, *format, *all, *pdf, last), dismiss, cx)
            }
            Dialog::Table {
                columns,
                rows,
                over,
            } => crate::insert::table_dialog(this, (*columns, *rows, over), dismiss, cx),
            Dialog::GoToPage { field, tab, view } => {
                let total = view.read(cx).pages().len();
                let prompt = crate::status::goto_dialog(this, field, (*tab, total), dismiss, cx);
                return Some(prompt.into_any_element());
            }
            Dialog::WordCount { tab, view } => {
                let pages = view.read(cx).pages().len();
                let counts = self.tab(*tab).and_then(|tab| tab.extra.counts);
                crate::status::word_count_dialog(pages, counts, dismiss, cx)
            }
        };
        Some(card.into_any_element())
    }
}

/// The New dialog: bundled templates and a local file (DOC-01).
fn templates(
    this: Entity<Docs>,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &mut Context<Docs>,
) -> Card {
    let picks: Vec<Pick> = TEMPLATES
        .iter()
        .map(|template| Pick {
            name: Docs::text(cx, &format!("doc.template.{}", template.key()), &[]),
            icon: "▤".into(),
            category: Docs::text(cx, "doc.template.category", &[]),
            description: Docs::text(cx, &format!("doc.template.{}.about", template.key()), &[]),
            markdown: template.preview(cx).into(),
        })
        .collect();
    let used = this.clone();
    let picker = TemplatePicker::new("doc-templates", Rc::new(picks)).on_use(move |ix, _, cx| {
        used.update(cx, |docs, cx| {
            docs.dialog = None;
            docs.new_from(TEMPLATES[ix], cx);
        })
    });
    let label = Docs::text(cx, "doc.new.from_file", &[]);
    Card::new("doc-new", Docs::text(cx, "doc.new.title", &[]), dismiss)
        .child(picker)
        .action(move |close| {
            Button::new("doc-new-file", label).on_click(move |_, window, cx| {
                close(window, cx);
                this.update(cx, |docs, cx| {
                    docs.pick(false, cx, |docs, path, cx| docs.new_from_file(&path, cx))
                });
            })
        })
}
