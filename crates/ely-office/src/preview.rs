//! Windows: the pages before they print, and how they do.

mod draw;
mod panel;
mod send;
#[cfg(test)]
mod tests;

use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

use ely_gpui_component::{documents::DocPage, overlays::Dialog as Card};
use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _,
    Styled as _, Window, div,
};

use crate::{Dialog, Tabs, dialogs::Dialogs, text};

pub use panel::Panel;

/// The print copy, removed with its last holder.
struct Copy(PathBuf);

impl Drop for Copy {
    fn drop(&mut self) {
        // The copy may hold what a password guarded.
        gone(&self.0, "copy", std::fs::remove_file(&self.0));
    }
}

/// The folder of page pictures, removed with the preview.
struct Pictures(PathBuf);

impl Drop for Pictures {
    fn drop(&mut self) {
        gone(&self.0, "pictures", std::fs::remove_dir_all(&self.0));
    }
}

fn gone(path: &Path, what: &str, removed: std::io::Result<()>) {
    if let Err(error) = removed
        && error.kind() != std::io::ErrorKind::NotFound
    {
        log::error!(
            "office: the print {what} {} stay: {}",
            path.display(),
            ely_lok::logged(&error)
        );
    }
}

/// Draws the print copy's pages, then shows them.
pub(crate) fn show<H: Tabs + Dialogs>(pdf: PathBuf, cx: &mut Context<H>) {
    let pictures = Pictures(pdf.with_extension("pages"));
    let copy = Rc::new(Copy(pdf));
    cx.spawn(async move |this, cx| {
        let drawn = ely_platform::print::preview_pages(&copy.0, &pictures.0).await;
        let shown = this.update(cx, |host, cx| {
            let sheets = match drawn {
                Ok(sheets) => sheets,
                Err(error) => return host.print_failed(&error.to_string(), cx),
            };
            if host.core().dialog.is_some() {
                return host.print_failed("another dialog is open", cx);
            }
            let sizes = sheets.iter().map(|sheet| sheet.size).collect();
            let pages = sheets
                .into_iter()
                .map(|sheet| DocPage {
                    source: sheet.picture.to_string_lossy().into_owned().into(),
                    width: sheet.size.0 as f32,
                    height: sheet.size.1 as f32,
                })
                .collect();
            let sides = ely_ui::settings::current(cx).two_sided;
            let host_view = cx.weak_entity();
            let panel =
                cx.new(|cx| Panel::new((copy, pictures), (pages, sizes), sides, host_view, cx));
            host.core_mut().dialog = Some(Dialog::Print { panel });
            cx.notify();
        });
        if shown.is_err() {
            log::info!("office: the window closed before the print preview");
        }
    })
    .detach();
}

/// Closes `panel`'s preview; a job not begun never begins.
fn close<H: Tabs + Dialogs>(
    host: &mut H,
    panel: &Entity<Panel>,
    window: &mut Window,
    cx: &mut Context<H>,
) {
    panel.read(cx).leave();
    if matches!(&host.core().dialog, Some(Dialog::Print { panel: shown }) if shown == panel) {
        host.dialog_done(window, cx);
    }
}

/// The full-window preview.
pub(crate) fn card<H: Tabs + Dialogs>(
    this: Entity<H>,
    panel: &Entity<Panel>,
    cx: &App,
) -> AnyElement {
    let closed = {
        let panel = panel.clone();
        move |window: &mut Window, cx: &mut App| {
            log::info!("office: the print preview was cancelled");
            this.update(cx, |host, cx| close(host, &panel, window, cx));
        }
    };
    Card::new(
        "office-print-preview",
        text(cx, "office.print.preview", &[]),
        closed,
    )
    .fullscreen()
    .child(div().size_full().child(panel.clone()))
    .into_any_element()
}
