//! A right-click on a highlight: delete (#188), recolour (#212).

use ely_gpui_component::menus::{ContextMenu, Menu, MenuItem};
use ely_ui::menu::Offer;
use gpui::{Context, Pixels, Point};

use crate::view::{Failed, PdfView};
use crate::viewer::Viewer;

/// The highlight right-clicked: page, object, edit version.
pub type Pointed = (usize, u64, u64);

impl PdfView {
    /// Opens the menu if a highlight lies under `at`.
    pub fn point_menu(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let hit = self.page_at(at).and_then(|(page, point)| {
            let marks = self.notes.get(&page)?;
            let annot = marks.annots.iter().rev().find(|a| {
                a.kind == "Highlight"
                    && a.quads
                        .iter()
                        .any(|line| ely_pdf_engine::in_quad(line, point))
            })?;
            Some((page, annot.id))
        });
        let Some((page, id)) = hit else {
            self.offer = None;
            return cx.notify();
        };
        log::info!("pdf: a menu on highlight {id} of page {page}");
        self.offer = Some(Offer::new(
            self.offer.as_ref(),
            0,
            (page, id, self.version),
            at,
        ));
        cx.notify();
    }

    /// The highlight's menu, while one is offered.
    pub(crate) fn annot_menu(&self, cx: &mut Context<Self>) -> Option<ContextMenu> {
        let offer = self.offer.as_ref()?;
        let pointed = offer.what;
        let this = cx.entity().downgrade();
        let delete = MenuItem::new(Viewer::text(cx, "pdf.annot.delete_highlight", &[])).on_click(
            move |_, cx| {
                if let Err(error) = this.update(cx, |view, cx| view.delete_pointed(pointed, cx)) {
                    log::warn!("pdf: a highlight menu without its view: {error}");
                }
            },
        );
        let this = cx.entity().downgrade();
        let recolor = MenuItem::new(Viewer::text(cx, "pdf.annot.change_color", &[])).on_click(
            move |_, cx| {
                if let Err(error) = this.update(cx, |view, cx| view.recolor_pointed(pointed, cx)) {
                    log::warn!("pdf: a highlight menu without its view: {error}");
                }
            },
        );
        Some(offer.host("pdf-annot-menu", Menu::new().item(recolor).item(delete)))
    }

    /// Picks the pointed highlight into the panel's palette.
    pub fn recolor_pointed(&mut self, (page, id, version): Pointed, cx: &mut Context<Self>) {
        self.offer = None;
        if self.version != version {
            let text = Viewer::text(cx, "pdf.object.changed", &[]);
            return cx.emit(Failed(text.to_string()));
        }
        self.pick_note(page, id, cx);
        cx.notify();
    }

    /// Deletes the pointed highlight if nothing changed since.
    pub fn delete_pointed(&mut self, (page, id, version): Pointed, cx: &mut Context<Self>) {
        self.offer = None;
        if self.version != version {
            let text = Viewer::text(cx, "pdf.object.changed", &[]);
            return cx.emit(Failed(text.to_string()));
        }
        self.edit(
            "pdf.doing.delete_annot",
            move |w, doc| w.delete_annot(doc, page, id),
            cx,
        );
    }
}
