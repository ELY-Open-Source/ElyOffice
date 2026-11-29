//! Status bar page indicator, Go to Page, and fit zoom actions.

use ely_gpui_component::{
    forms::TextInput,
    overlays::PromptDialog,
    primitives::IconName,
    shell::StatusBarItem,
};
use ely_lok::LokView;
use ely_office::prelude::*;
use gpui::{App, AppContext as _, Context, Entity, Window, actions};

use crate::actions::Dialog;
use crate::docs::Docs;

actions!(doc, [GoToPage, FitWidth, FitPage]);

impl Docs {
    /// The view on screen, including the original review view.
    fn displayed_view(&self, cx: &App) -> Option<Entity<LokView>> {
        let tab = self.active_tab()?;
        Some(self.review.read(cx).original_view().unwrap_or_else(|| tab.view.clone()))
    }

    /// Current page and total pages for the displayed view.
    pub(crate) fn page_position(&self, cx: &App) -> Option<(usize, usize)> {
        let view = self.displayed_view(cx)?;
        let view = view.read(cx);
        let total = view.pages().len();
        let current = view.active_page()? + 1;
        Some((current, total))
    }

    /// Clickable `Page X of Y` item opening Go to Page.
    pub(crate) fn page_item(&self, cx: &mut Context<Self>) -> Option<StatusBarItem> {
        let (current, total) = self.page_position(cx)?;
        let label = Self::text(
            cx,
            "doc.status.page",
            &[("current", &current.to_string()), ("total", &total.to_string())],
        );
        let tip = Self::text(cx, "doc.goto.open", &[]);
        Some(
            StatusBarItem::new("doc-page")
                .icon(IconName::FileText)
                .label(label)
                .tooltip(tip)
                .on_click(|_, window, cx| window.dispatch_action(Box::new(GoToPage), cx)),
        )
    }

    /// Quick Fit Width and Fit Page status bar buttons.
    pub(crate) fn fit_items(&self, cx: &mut Context<Self>) -> Option<[StatusBarItem; 2]> {
        self.displayed_view(cx)?;
        let this = cx.entity().downgrade();
        let width_this = this.clone();
        let fit_width = StatusBarItem::new("doc-fit-width")
            .label(Self::text(cx, "doc.zoom.fit_width", &[]))
            .tooltip(Self::text(cx, "doc.zoom.fit_width", &[]))
            .on_click(move |_, _, cx| {
                let _ = width_this.update(cx, |docs, cx| docs.fit_width(cx));
            });
        let fit_page = StatusBarItem::new("doc-fit-page")
            .label(Self::text(cx, "doc.zoom.fit_page", &[]))
            .tooltip(Self::text(cx, "doc.zoom.fit_page", &[]))
            .on_click(move |_, _, cx| {
                let _ = this.update(cx, |docs, cx| docs.fit_page(cx));
            });
        Some([fit_width, fit_page])
    }

    /// Opens the Go to Page prompt.
    pub fn on_go_to_page(&mut self, _: &GoToPage, window: &mut Window, cx: &mut Context<Self>) {
        let Some((current, _)) = self.page_position(cx) else {
            return;
        };
        let field = cx.new(|cx| TextInput::new(window, cx));
        field.update(cx, |field, cx| field.set_text(current.to_string(), cx));
        self.dialog = Some(Dialog::GoToPage { field });
        cx.notify();
    }

    /// Jumps to a 1-based page number and closes the dialog.
    pub(crate) fn go_to_page(&mut self, page: usize, cx: &mut Context<Self>) {
        self.dialog = None;
        let Some(view) = self.displayed_view(cx) else {
            return;
        };
        let Some(&(x, y, w, h)) = view.read(cx).pages().get(page.saturating_sub(1)) else {
            return;
        };
        if self.review.read(cx).original_view().is_some() {
            view.update(cx, |view, cx| view.show((x, y, w, h), cx));
        } else {
            self.jump((x, y, 0, 0), cx);
        }
        cx.notify();
    }

    pub fn on_fit_width(&mut self, _: &FitWidth, _: &mut Window, cx: &mut Context<Self>) {
        self.fit_width(cx);
    }

    pub fn on_fit_page(&mut self, _: &FitPage, _: &mut Window, cx: &mut Context<Self>) {
        self.fit_page(cx);
    }

    fn fit_width(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.displayed_view(cx) else {
            return;
        };
        view.update(cx, |view, cx| view.fit_width(cx));
        cx.notify();
    }

    fn fit_page(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.displayed_view(cx) else {
            return;
        };
        view.update(cx, |view, cx| view.fit_one_page(cx));
        cx.notify();
    }
}

/// Prompt dialog asking for a 1-based page number.
pub fn goto_dialog(
    this: Entity<Docs>,
    field: &Entity<TextInput>,
    total: usize,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> PromptDialog {
    let invalid = Docs::text(cx, "doc.goto.invalid", &[("total", &total.to_string())]);
    PromptDialog::new("doc-goto", Docs::text(cx, "doc.goto.title", &[]), field, dismiss)
        .label(Docs::text(cx, "doc.goto.label", &[]))
        .submit(Docs::text(cx, "doc.goto.go", &[]))
        .check(move |value| parse_page(value, total).map(|_| ()).map_err(|_| invalid.clone()))
        .on_submit(move |value, _, cx| {
            if let Ok(page) = parse_page(value, total) {
                this.update(cx, |docs, cx| docs.go_to_page(page, cx));
            }
        })
}

/// Parses a 1-based page number within `1..=total`.
pub(crate) fn parse_page(raw: &str, total: usize) -> Result<usize, ()> {
    let page = raw.trim().parse::<usize>().map_err(|_| ())?;
    if page >= 1 && page <= total { Ok(page) } else { Err(()) }
}

#[cfg(test)]
mod tests {
    use super::parse_page;

    #[test]
    fn parse_page_accepts_only_in_range_positive_numbers() {
        assert_eq!(parse_page("1", 5), Ok(1));
        assert_eq!(parse_page(" 5 ", 5), Ok(5));
        assert_eq!(parse_page("0", 5), Err(()));
        assert_eq!(parse_page("6", 5), Err(()));
        assert_eq!(parse_page("-2", 5), Err(()));
        assert_eq!(parse_page("abc", 5), Err(()));
        assert_eq!(parse_page("", 5), Err(()));
        assert_eq!(parse_page("1", 0), Err(()));
    }
}
