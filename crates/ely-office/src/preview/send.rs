//! Sends the preview's pages; it closes once they begin.

use ely_gpui_component::primitives::Severity;
use ely_platform::print::{Tie, print_dialog, print_with};
use futures::{FutureExt as _, channel::oneshot};
use gpui::{App, Entity, Window};

use super::{
    close,
    panel::{Panel, Way},
};
use crate::{Tabs, dialogs::Dialogs, text};

pub(super) fn send<H: Tabs + Dialogs>(
    host: &Entity<H>,
    panel: &Entity<Panel>,
    way: Way,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(order) = panel.read(cx).order(way, cx) else {
        return;
    };
    log::info!(
        "office: prints {} pages, {way:?}, {} copies, {:?}",
        order.pages.len(),
        order.copies,
        order.sides
    );
    let (copy, subset, fate) = panel.update(cx, |panel, cx| {
        panel.said = None;
        panel.hold(true, cx);
        (panel.copy.clone(), panel.subset, panel.fate())
    });
    let (begun, told) = oneshot::channel();
    let tie = Tie { begun, fate };
    let path = copy.0.clone();
    // Asked now: this window owns the dialog.
    let job = match way {
        Way::Straight => async move { print_with(&path, order, tie).await }.boxed_local(),
        Way::Dialog => print_dialog(&path, order, subset, tie).boxed_local(),
    };
    let (host, panel) = (host.downgrade(), panel.downgrade());
    // The dialog's modal loop calls back into GPUI.
    window
        .spawn(cx, async move |cx| {
            // The copy stays until its job ends.
            let _copy = copy;
            let closed = {
                let (host, panel, mut cx) = (host.clone(), panel.clone(), cx.clone());
                async move {
                    if told.await.is_err() {
                        return false;
                    }
                    let shown = cx.update(|window, cx| {
                        let told = host.update(cx, |host, cx| {
                            // It may have been cancelled just too late.
                            if let Some(panel) = panel.upgrade() {
                                close(host, &panel, window, cx);
                            }
                            let sent = text(cx, "office.print.sent", &[]);
                            host.toast_unlogged(sent, Severity::Success, cx);
                        });
                        if told.is_err() {
                            log::info!("office: the window closed as its print began");
                        }
                    });
                    if shown.is_err() {
                        log::info!("office: the window closed as its print began");
                    }
                    true
                }
            };
            let (printed, began) = futures::join!(job, closed);
            let error = match printed {
                Ok(printed) => {
                    log::info!("office: print done, printed {printed}");
                    None
                }
                Err(error) => Some(error.to_string()),
            };
            if began {
                let Some(error) = error else { return };
                if host
                    .update(cx, |host, cx| host.print_failed(&error, cx))
                    .is_err()
                {
                    log::error!("office: printing failed after its window closed: {error}");
                }
                return;
            }
            let stays = panel.update(cx, |panel, cx| {
                panel.hold(false, cx);
                if let Some(error) = &error {
                    log::warn!("office: the print did not begin");
                    let said = text(cx, "office.print.failed", &[("error", error)]);
                    panel.said = Some(said);
                    // The printer may be gone since.
                    panel.list(cx);
                }
                cx.notify();
            });
            if stays.is_err() {
                log::info!("office: the preview closed before its print began");
            }
        })
        .detach();
}
