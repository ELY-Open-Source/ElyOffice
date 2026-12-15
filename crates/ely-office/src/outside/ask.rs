//! A clicked file link: checked in the background, asked, opened.

use std::path::PathBuf;

use ely_gpui_component::primitives::Severity;
use gpui::{AppContext as _, Context};

use super::{Shut, file_link};
use crate::dialogs::{Dialog, Dialogs as _};
use crate::{Host, Tabs as _, text};

/// Whether `link` is a `file:` link, without reading the disk.
pub fn is_file_link(link: &str) -> bool {
    link.get(..5)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("file:"))
}

/// Checks in the background, then asks or says why not.
pub(crate) fn follow<H: Host>(link: String, cx: &mut Context<H>) {
    cx.spawn(async move |host, cx| {
        let found = {
            let link = link.clone();
            cx.background_spawn(async move { file_link(&link) }).await
        };
        host.update(cx, |host, cx| match found {
            Some(Ok(path)) => host.ask_outside(link, path, cx),
            Some(Err(shut)) => say(host, &shut, cx),
            None => {}
        })
        .ok();
    })
    .detach();
}

/// Opens an answered link if it still names that file.
pub(crate) fn open<H: Host>(host: &H, link: String, asked: PathBuf, cx: &mut Context<H>) {
    let opener = host.core().opener;
    let name = crate::files::file_name(&asked).to_string();
    cx.spawn(async move |host, cx| {
        let opened = cx
            .background_spawn(async move {
                match file_link(&link) {
                    Some(Ok(path)) if path == asked => match opener(&path) {
                        Ok(()) => {
                            log::info!("office: a linked file opened in its own app");
                            Ok(())
                        }
                        Err(error) => {
                            log::warn!("office: a linked file did not open: {:?}", error.kind());
                            Err(None)
                        }
                    },
                    Some(Err(shut)) => Err(Some(shut)),
                    _ => {
                        log::warn!("office: a linked file changed after the question");
                        Err(None)
                    }
                }
            })
            .await;
        let Err(shut) = opened else {
            return;
        };
        host.update(cx, |host, cx| match shut {
            Some(shut) => say(host, &shut, cx),
            None => {
                let said = text(cx, "office.link.failed", &[("name", &name)]);
                host.toast_unlogged(said, Severity::Danger, cx)
            }
        })
        .ok();
    })
    .detach();
}

/// Toasts why a link stays shut; names stay unlogged.
fn say<H: Host>(host: &H, shut: &Shut, cx: &mut Context<H>) {
    let (key, name) = shut.notice();
    let name = name.map(|name| ("name", name));
    host.toast_unlogged(text(cx, key, name.as_slice()), Severity::Danger, cx)
}

impl Dialog {
    /// The linked file a dialog asks about, if any.
    pub fn outside(&self) -> Option<&PathBuf> {
        match self {
            Dialog::Outside { path, .. } => Some(path),
            _ => None,
        }
    }
}
