//! The right-click menu, laid out as Word's (DOC-02, DOC-07, DOC-12).

use ely_gpui_component::{
    forms,
    menus::{ContextMenu, Menu, MenuItem},
    primitives::Severity,
};
use ely_lok::{
    LokView,
    menu::{Offered, Target},
};
use ely_office::menu::{self, Entry};
use ely_ui::menu::Offer;
use gpui::{App, Context, Div, Entity, Window, actions};

use crate::docs::Docs;
use crate::numbering::Numbered;
use crate::refs::{InsertCaption, InsertComment, InsertLink};
use ely_office::prelude::*;

actions!(
    doc,
    [EditCut, EditCopy, EditPaste, EditPasteText, EditSelectAll]
);

/// ElyDoc's Edit menu; `pages` of any kind are on screen.
pub(crate) fn edit_menu(undo: (bool, bool), pages: bool, cx: &App) -> gpui::Menu {
    let label = |key: &str| Docs::text(cx, key, &[]);
    let [undo_item, redo_item] = ely_office::undo_items(undo, cx);
    gpui::Menu::new(label("menu.edit")).items([
        undo_item,
        redo_item,
        gpui::MenuItem::separator(),
        gpui::MenuItem::action(label("office.menu.cut"), EditCut).disabled(!pages),
        gpui::MenuItem::action(label("office.menu.copy"), EditCopy).disabled(!pages),
        gpui::MenuItem::action(label("office.menu.paste"), EditPaste).disabled(!pages),
        gpui::MenuItem::action(label("office.menu.paste_text"), EditPasteText).disabled(!pages),
        gpui::MenuItem::separator(),
        gpui::MenuItem::action(label("office.menu.select_all"), EditSelectAll).disabled(!pages),
        gpui::MenuItem::separator(),
        gpui::MenuItem::action(label("office.find.open"), ely_office::FindReplace).disabled(!pages),
        gpui::MenuItem::action(label("office.find.replace"), ely_office::OpenReplace)
            .disabled(!pages),
    ])
}

/// Binds the Edit menu, for the page or a field.
pub(crate) fn bind_edit(root: Div, cx: &mut Context<Docs>) -> Div {
    let root = menu::on_edit::<EditCut, _, _>(
        root,
        forms::Cut,
        |docs: &mut Docs, cx| docs.clipboard(Pick::Cut, cx),
        cx,
    );
    let root = menu::on_edit::<EditCopy, _, _>(
        root,
        forms::Copy,
        |docs: &mut Docs, cx| docs.clipboard(Pick::Copy, cx),
        cx,
    );
    let root = menu::on_edit::<EditPaste, _, _>(
        root,
        forms::Paste,
        |docs: &mut Docs, cx| docs.clipboard(Pick::Paste, cx),
        cx,
    );
    let root = menu::on_edit::<EditPasteText, _, _>(
        root,
        forms::Paste,
        |docs: &mut Docs, cx| docs.clipboard(Pick::PasteText, cx),
        cx,
    );
    menu::on_edit::<EditSelectAll, _, _>(root, forms::SelectAll, Docs::select_all, cx)
}

/// One thing the menu does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pick {
    Cut,
    Copy,
    Paste,
    PasteText,
    Link,
    RemoveLink,
    Comment,
    ColumnLeft,
    ColumnRight,
    RowAbove,
    RowBelow,
    DeleteRows,
    DeleteColumns,
    DeleteTable,
    Merge,
    SplitColumns,
    SplitRows,
    EvenRows,
    EvenColumns,
    FitRows,
    FitColumns,
    Inline,
    Square,
    TopBottom,
    Behind,
    InFront,
    Front,
    Forward,
    Back,
    Backward,
    Caption,
    Crop,
}

const TABLE: &[Entry<Pick>] = &[
    Entry::Line,
    Entry::Sub(
        "doc.menu.insert",
        &[
            Pick::ColumnLeft,
            Pick::ColumnRight,
            Pick::RowAbove,
            Pick::RowBelow,
        ],
    ),
    Entry::Sub(
        "doc.menu.delete",
        &[Pick::DeleteRows, Pick::DeleteColumns, Pick::DeleteTable],
    ),
    Entry::Row(Pick::Merge),
    Entry::Sub("doc.menu.split", &[Pick::SplitColumns, Pick::SplitRows]),
    Entry::Row(Pick::EvenRows),
    Entry::Row(Pick::EvenColumns),
    Entry::Row(Pick::FitRows),
    Entry::Row(Pick::FitColumns),
];

const FRAME: &[Entry<Pick>] = &[
    Entry::Line,
    Entry::Sub(
        "doc.menu.wrap",
        &[
            Pick::Inline,
            Pick::Square,
            Pick::TopBottom,
            Pick::Behind,
            Pick::InFront,
        ],
    ),
    Entry::Sub("office.menu.front", &[Pick::Front, Pick::Forward]),
    Entry::Sub("office.menu.back", &[Pick::Back, Pick::Backward]),
    Entry::Line,
    Entry::Row(Pick::Crop),
    Entry::Row(Pick::Caption),
    Entry::Row(Pick::Comment),
];

impl menu::Pick for Pick {
    fn row(self) -> (&'static str, &'static str) {
        match self {
            Pick::Cut => ("office.menu.cut", ".uno:Cut"),
            Pick::Copy => ("office.menu.copy", ".uno:Copy"),
            Pick::Paste => ("office.menu.paste", ".uno:Paste"),
            Pick::PasteText => ("office.menu.paste_text", ".uno:Paste"),
            Pick::Link => ("doc.menu.link", ".uno:InsertHyperlink"),
            Pick::RemoveLink => ("doc.menu.remove_link", ".uno:RemoveHyperlink"),
            Pick::Comment => ("doc.menu.comment", ".uno:InsertAnnotation"),
            Pick::ColumnLeft => ("doc.menu.column_left", ".uno:InsertColumnsBefore"),
            Pick::ColumnRight => ("doc.menu.column_right", ".uno:InsertColumnsAfter"),
            Pick::RowAbove => ("doc.menu.row_above", ".uno:InsertRowsBefore"),
            Pick::RowBelow => ("doc.menu.row_below", ".uno:InsertRowsAfter"),
            Pick::DeleteRows => ("doc.menu.delete_rows", ".uno:DeleteRows"),
            Pick::DeleteColumns => ("doc.menu.delete_columns", ".uno:DeleteColumns"),
            Pick::DeleteTable => ("doc.menu.delete_table", ".uno:DeleteTable"),
            Pick::Merge => ("doc.menu.merge", ".uno:MergeCells"),
            Pick::SplitColumns => ("doc.menu.split_columns", ".uno:SplitCell"),
            Pick::SplitRows => ("doc.menu.split_rows", ".uno:SplitCell"),
            Pick::EvenRows => ("doc.menu.even_rows", ".uno:DistributeRows"),
            Pick::EvenColumns => ("doc.menu.even_columns", ".uno:DistributeColumns"),
            Pick::FitRows => ("doc.menu.fit_rows", ".uno:SetOptimalRowHeight"),
            Pick::FitColumns => ("doc.menu.fit_columns", ".uno:SetOptimalColumnWidth"),
            Pick::Inline => ("doc.menu.inline", ".uno:SetAnchorToChar"),
            Pick::Square => ("doc.menu.square", ".uno:WrapOn"),
            Pick::TopBottom => ("doc.menu.top_bottom", ".uno:WrapOff"),
            Pick::Behind => ("doc.menu.behind", ".uno:WrapThroughTransparent"),
            Pick::InFront => ("doc.menu.in_front", ".uno:WrapThrough"),
            Pick::Front => ("office.menu.front", ".uno:BringToFront"),
            Pick::Forward => ("office.menu.forward", ".uno:ObjectForwardOne"),
            Pick::Back => ("office.menu.back", ".uno:SendToBack"),
            Pick::Backward => ("office.menu.backward", ".uno:ObjectBackOne"),
            Pick::Caption => ("doc.menu.caption", ".uno:InsertCaptionDialog"),
            Pick::Crop => ("doc.props.crop", ".uno:Crop"),
        }
    }
}

impl Pick {
    /// The kernel offers it and it runs now.
    pub(crate) fn on(self, offered: &Offered) -> bool {
        offered.allows(menu::Pick::row(self).1)
    }
}

impl Docs {
    /// Turns the kernel's context menu into Ely's.
    pub(crate) fn offer_menu(&mut self, id: u64, view: &Entity<LokView>, cx: &mut Context<Self>) {
        let (offered, at) = match menu::take(view, cx) {
            None => return,
            Some(Ok(taken)) => taken,
            Some(Err(error)) => {
                let text = Docs::text(cx, "office.error.engine", &[("error", &error.to_string())]);
                return self.toast(text, Severity::Danger, cx);
            }
        };
        if matches!(
            offered.target,
            Target::Cell | Target::Object | Target::Picture | Target::Slide
        ) {
            let error = format!("a {:?} menu in a text document", offered.target);
            let text = Docs::text(cx, "office.error.engine", &[("error", &error)]);
            return self.toast(text, Severity::Danger, cx);
        }
        let suggestions = offered
            .spelling
            .as_ref()
            .map_or(0, |spelling| spelling.suggestions.len());
        log::info!("doc: {suggestions} suggestions");
        self.offer = Some(Offer::new(self.offer.as_ref(), id, offered, at));
        cx.notify();
    }

    /// The menu's host, for the active tab.
    pub(crate) fn context_menu(&self, cx: &mut Context<Self>) -> Option<ContextMenu> {
        let offer = self
            .offer
            .as_ref()
            .filter(|offer| Some(offer.tab) == self.core.active())?;
        let numbered = self.numbered(cx);
        let this = cx.entity();
        let styles = self.props.read(cx).table_style_menu(&this, cx);
        let menu = menu_of(&this, &offer.what, numbered, styles, cx);
        Some(offer.host("doc-menu", menu))
    }

    /// Runs one menu row.
    pub(crate) fn choose(&mut self, pick: Pick, window: &mut Window, cx: &mut Context<Self>) {
        log::info!("doc: the menu picks {pick:?}");
        let (id, values): (&str, &[&str]) = match pick {
            Pick::Cut | Pick::Copy | Pick::Paste | Pick::PasteText => {
                return self.clipboard(pick, cx);
            }
            Pick::Link => return self.on_link(&InsertLink, window, cx),
            Pick::RemoveLink => ("link.remove", &[]),
            Pick::Comment => return self.on_comment(&InsertComment, window, cx),
            Pick::Caption => return self.on_caption(&InsertCaption, window, cx),
            Pick::ColumnLeft => ("table.column_left", &[]),
            Pick::ColumnRight => ("table.column_right", &[]),
            Pick::RowAbove => ("table.row_above", &[]),
            Pick::RowBelow => ("table.row_below", &[]),
            Pick::DeleteRows => ("table.delete_rows", &[]),
            Pick::DeleteColumns => ("table.delete_columns", &[]),
            Pick::DeleteTable => ("table.delete", &[]),
            Pick::Merge => ("table.merge", &[]),
            Pick::SplitColumns => ("table.split", &["2", "false"]),
            Pick::SplitRows => ("table.split", &["2", "true"]),
            Pick::EvenRows => ("table.even_rows", &[]),
            Pick::EvenColumns => ("table.even_columns", &[]),
            Pick::FitRows => ("table.optimal_height", &[]),
            Pick::FitColumns => ("table.optimal_width", &[]),
            Pick::Inline => ("image.anchor_as_char", &[]),
            Pick::Square => ("image.wrap_on", &[]),
            Pick::TopBottom => ("image.wrap_off", &[]),
            Pick::Behind => ("image.wrap_behind", &[]),
            Pick::InFront => ("image.wrap_through", &[]),
            Pick::Front => ("image.front", &[]),
            Pick::Forward => ("image.forward", &[]),
            Pick::Back => ("image.back", &[]),
            Pick::Backward => ("image.backward", &[]),
            Pick::Crop => ("image.crop", &[]),
        };
        self.run_active(id, values, cx);
    }

    /// Selects all on screen, the original included.
    fn select_all(&mut self, cx: &mut Context<Self>) {
        let Some(original) = self.review.read(cx).original_view() else {
            return self.run_active("edit.select_all", &[], cx);
        };
        let sent = original.update(cx, |view, _| view.run("edit.select_all", &[]));
        if let Err(error) = sent {
            self.engine_failed(&error.to_string(), cx);
        }
    }

    fn clipboard(&mut self, pick: Pick, cx: &mut Context<Self>) {
        if let Some(original) = self.review.read(cx).original_view() {
            return match pick {
                Pick::Copy => original.update(cx, |view, _| view.copy(false)),
                _ => self.no_document(cx),
            };
        }
        let Some(view) = self.active_tab().map(|tab| tab.view.clone()) else {
            log::warn!("doc: {pick:?} with no document");
            return;
        };
        view.update(cx, |view, _| match pick {
            Pick::Paste => view.paste(),
            Pick::PasteText => view.paste_text(),
            _ => view.copy(pick == Pick::Cut),
        });
    }
}

/// Spelling first, then the clipboard row, then the target's rows.
pub(crate) fn menu_of(
    this: &Entity<Docs>,
    offered: &Offered,
    numbered: Option<Numbered>,
    styles: MenuItem,
    cx: &App,
) -> Menu {
    let item = |pick: Pick| {
        let this = this.clone();
        MenuItem::new(Docs::text(cx, menu::Pick::row(pick).0, &[]))
            .disabled(!pick.on(offered))
            .on_click(move |window, cx| this.update(cx, |docs, cx| docs.choose(pick, window, cx)))
    };
    let mut menu = Menu::new();
    if let Some(spelling) = &offered.spelling {
        for (label, rule) in &spelling.suggestions {
            let (this, rule) = (this.clone(), rule.clone());
            menu = menu.item(MenuItem::new(label.clone()).on_click(move |_, cx| {
                this.update(cx, |docs, cx| docs.run_active("spell.apply", &[&rule], cx))
            }));
        }
        if spelling.suggestions.is_empty() {
            menu = menu.item(MenuItem::new(Docs::text(cx, "doc.spell.none", &[])).disabled(true));
        }
        let this = this.clone();
        let ignore =
            MenuItem::new(Docs::text(cx, "doc.spell.ignore_all", &[])).on_click(move |_, cx| {
                this.update(cx, |docs, cx| {
                    docs.run_active("spell.ignore_all", &["Spelling"], cx)
                })
            });
        menu = menu.item(ignore).separator();
    }
    let mut menu = menu::clipboard(menu, [Pick::Cut, Pick::Copy, Pick::Paste], item);
    menu = menu.item(item(Pick::PasteText));
    if offered.target == Target::Text
        && let Some(numbered) = numbered
    {
        menu = menu
            .separator()
            .item(crate::numbering::submenu(this, numbered, cx));
    }
    match offered.target {
        Target::Frame => menu::entries(menu, FRAME, cx, |pick| pick.on(offered), item),
        Target::Table | Target::Text => {
            let mut menu = match offered.target {
                Target::Table => {
                    menu::entries(menu, TABLE, cx, |pick| pick.on(offered), item).item(styles)
                }
                _ => menu,
            };
            menu = menu.separator().item(item(Pick::Link));
            if Pick::RemoveLink.on(offered) {
                menu = menu.item(item(Pick::RemoveLink));
            }
            menu.item(item(Pick::Comment))
        }
        Target::Cell | Target::Object | Target::Picture | Target::Slide => {
            unreachable!("offer_menu refuses them")
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
