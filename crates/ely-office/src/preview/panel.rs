//! What the preview's settings hold, and the order they make.

use std::{rc::Rc, sync::Arc};

use ely_gpui_component::{documents::DocPage, forms::TextInput};
use ely_platform::{
    print::{
        Abilities, Fate, Order, Printer,
        pages::{Subset, named},
        paper_for,
    },
    settings::Sides,
};
use gpui::{App, AppContext as _, Context, Entity, SharedString, WeakEntity, Window};

use super::{Copy, Pictures, close, send};
use crate::{Tabs, dialogs::Dialogs, text};

/// How the pages go to the printer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Straight,
    Dialog,
}

type Act = Rc<dyn Fn(&Entity<Panel>, Option<Way>, &mut Window, &mut App)>;

/// The preview: every page drawn, and the settings beside.
pub struct Panel {
    pub(super) copy: Rc<Copy>,
    _pictures: Pictures,
    pub(super) all: Vec<DocPage>,
    /// Each page in points, as the job reads it.
    pub(super) sizes: Vec<(f64, f64)>,
    /// None while they are read.
    pub(super) printers: Option<Result<Vec<Printer>, SharedString>>,
    pub(super) printer: Option<SharedString>,
    /// The chosen printer's; None while it is asked.
    pub(super) able: Option<Result<Abilities, SharedString>>,
    asked: u64,
    /// The printers are being read: none can be chosen.
    pub(super) listing: bool,
    /// The paper the printer was asked about.
    paper: (f64, f64),
    pub(super) copies: u32,
    sides: Sides,
    pub(super) subset: Subset,
    /// Whether the range typed counts.
    pub(super) ranged: bool,
    field: Option<Entity<TextInput>>,
    /// Why the last try did not print.
    pub(super) said: Option<SharedString>,
    /// A job is on its way: settings stay as sent.
    pub(super) sending: bool,
    fate: Arc<Fate>,
    /// Prints one way, or closes.
    pub(super) act: Act,
}

impl Drop for Panel {
    fn drop(&mut self) {
        self.leave();
    }
}

impl Panel {
    pub(super) fn new<H: Tabs + Dialogs>(
        (copy, pictures): (Rc<Copy>, Pictures),
        (all, sizes): (Vec<DocPage>, Vec<(f64, f64)>),
        sides: Sides,
        host: WeakEntity<H>,
        cx: &mut Context<Self>,
    ) -> Self {
        let act =
            move |panel: &Entity<Panel>, way: Option<Way>, window: &mut Window, cx: &mut App| {
                let Some(host) = host.upgrade() else { return };
                match way {
                    Some(way) => send::send(&host, panel, way, window, cx),
                    None => host.update(cx, |host, cx| close(host, panel, window, cx)),
                }
            };
        let paper = paper_for(&sizes).unwrap_or_default();
        let mut panel = Self {
            copy,
            _pictures: pictures,
            all,
            sizes,
            printers: None,
            printer: None,
            able: None,
            asked: 0,
            listing: false,
            paper,
            copies: 1,
            sides,
            subset: Subset::All,
            ranged: false,
            field: None,
            said: None,
            sending: false,
            fate: Default::default(),
            act: Rc::new(act),
        };
        panel.list(cx);
        panel
    }

    /// Reads the printers again; the one chosen stays while installed.
    pub(super) fn list(&mut self, cx: &mut Context<Self>) {
        // Nothing prints until the printer answers anew.
        self.able = None;
        self.asked += 1;
        self.listing = true;
        cx.spawn(async move |this, cx| {
            let read = ely_platform::print::printers().await;
            let shown = this.update(cx, |panel, cx| {
                let read = read.map_err(|error| SharedString::from(error.to_string()));
                let listed = read.as_deref().unwrap_or_default();
                let named = |name: &SharedString| listed.iter().any(|p| p.name == name.as_ref());
                let first = listed.iter().find(|p| p.default).or(listed.first());
                let chosen = match panel.printer.take().filter(named) {
                    Some(kept) => Some(kept),
                    None => first.map(|printer| printer.name.clone().into()),
                };
                panel.printers = Some(read);
                panel.listing = false;
                // Answers asked meanwhile are for the old list.
                panel.able = None;
                panel.asked += 1;
                if let Some(name) = chosen {
                    panel.choose(name, cx);
                }
                cx.notify();
            });
            if shown.is_err() {
                log::info!("office: the preview closed before its printers were read");
            }
        })
        .detach();
    }

    /// Asks `printer` what it does; a later choice wins.
    pub(super) fn choose(&mut self, printer: SharedString, cx: &mut Context<Self>) {
        self.printer = Some(printer.clone());
        self.able = None;
        self.asked += 1;
        let (asked, paper) = (self.asked, self.paper);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let able = ely_platform::print::abilities(&printer, paper).await;
            let shown = this.update(cx, |panel, cx| {
                if panel.asked == asked {
                    panel.able = Some(able.map_err(|error| error.to_string().into()));
                    cx.notify();
                }
            });
            if shown.is_err() {
                log::info!("office: the preview closed before its printer answered");
            }
        })
        .detach();
    }

    /// Asks the printer again when the pages need other paper.
    pub(super) fn refit(&mut self, cx: &mut Context<Self>) {
        let picked = self.picked(cx);
        let sizes: Vec<_> = picked.iter().map(|&n| self.sizes[n as usize]).collect();
        let Some(paper) = paper_for(&sizes) else {
            return;
        };
        if paper == self.paper {
            return;
        }
        self.paper = paper;
        // A list being read asks its own printer.
        if !self.listing
            && let Some(printer) = self.printer.clone()
        {
            self.choose(printer, cx);
        }
    }

    /// The range's field, made when first shown.
    pub(super) fn field(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextInput> {
        if let Some(field) = &self.field {
            return field.clone();
        }
        let (label, hint) = (
            text(cx, "office.print.range", &[]),
            text(cx, "office.print.range.hint", &[]),
        );
        let field = cx.new(|cx| TextInput::new(window, cx).label(label).placeholder(hint));
        cx.observe(&field, |panel, _, cx| {
            panel.refit(cx);
            cx.notify();
        })
        .detach();
        self.field = Some(field.clone());
        field
    }

    pub(super) fn abilities(&self) -> Option<Abilities> {
        self.able.as_ref()?.as_ref().ok().copied()
    }

    /// The range's pages from zero; None when it is wrong.
    pub(super) fn range(&self, cx: &App) -> Option<Vec<u32>> {
        let count = self.all.len() as u32;
        if !self.ranged {
            return Some((0..count).collect());
        }
        named(self.field.as_ref()?.read(cx).text(), count)
    }

    /// The pages that print, from zero.
    pub fn picked(&self, cx: &App) -> Vec<u32> {
        let mut pages = self.range(cx).unwrap_or_default();
        pages.retain(|&n| self.subset.holds(n));
        pages
    }

    /// One side when odd, even or the printer asks it.
    pub(super) fn sides(&self) -> Sides {
        let able = self.abilities().is_none_or(|able| able.two_sided);
        match self.subset == Subset::All && able {
            true => self.sides,
            false => Sides::One,
        }
    }

    pub(super) fn set_sides(&mut self, sides: Sides) {
        self.sides = sides;
    }

    /// Whether two pages share a sheet.
    pub(super) fn both(&self) -> bool {
        match self.sides() {
            Sides::Printer => self.abilities().is_some_and(|able| able.both),
            Sides::One => false,
            Sides::Long | Sides::Short => true,
        }
    }

    pub(super) fn made(&self) -> u32 {
        let most = self.abilities().map_or(1, |able| able.copies);
        self.copies.min(most)
    }

    /// Whether it can print as set.
    pub fn ready(&self, cx: &App) -> bool {
        !self.sending
            && !self.listing
            && self.printer.is_some()
            && self.abilities().is_some()
            && !self.picked(cx).is_empty()
    }

    /// The job as set for `way`; None when not ready.
    pub(super) fn order(&self, way: Way, cx: &App) -> Option<Order> {
        self.ready(cx).then_some(())?;
        Some(Order {
            printer: self.printer.as_ref()?.to_string(),
            copies: self.made(),
            sides: self.sides(),
            pages: match way {
                Way::Straight => self.picked(cx),
                // The dialog may change the range; the subset comes after.
                Way::Dialog => self.range(cx)?,
            },
        })
    }

    /// Holds the settings while a job is on its way.
    pub(super) fn hold(&mut self, sending: bool, cx: &mut Context<Self>) {
        self.sending = sending;
        if let Some(field) = &self.field {
            field.update(cx, |field, cx| field.set_disabled(sending, cx));
        }
        cx.notify();
    }

    pub(super) fn fate(&self) -> Arc<Fate> {
        self.fate.clone()
    }

    /// A job already begun prints on.
    pub(super) fn leave(&self) {
        self.fate.leave();
    }
}
