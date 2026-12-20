//! The title bar's button while a release is offered.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::IconName,
    shell::{Hosted, UpdateDialog, UpdateState},
    theme::ControlSize,
};
use gpui::{
    App, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Render, Window,
    WindowHandle, div,
};

use super::{Dialog, Phase, Updates};
use crate::opener::Unopened;

impl Render for Updates {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some((_, phase)) = self.offer.as_ref().filter(|_| !self.dismissed) else {
            return div().into_any_element();
        };
        let label = match phase {
            Phase::Offered => crate::i18n::text(cx, "updates.button", &[]),
            Phase::Fetching(done) => format!("{}%", (done * 100.0).round()).into(),
            Phase::Fetched(_) => ely_gpui_component::i18n::text(cx, "update.restart", &[]),
        };
        let this = cx.entity();
        let button = Button::new("update-button", label)
            .icon(IconName::Download)
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(move |_, _, cx| open(&this, cx));
        div()
            .debug_selector(|| "update-button".into())
            .child(button)
            .into_any_element()
    }
}

/// The offer, its download and restart, in a dialog.
pub(super) fn open(this: &Entity<Updates>, cx: &mut App) {
    // One dialog: a second click brings it forward.
    if let Some(shown) = this.read(cx).dialog.as_ref().map(|dialog| dialog.shown)
        && shown
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        return log::info!("updates: the open dialog comes forward");
    }
    if let Some(joined) = crate::opener::join(KEY, cx) {
        return joined.detach();
    }
    let updates = this.read(cx);
    let Some((release, phase)) = updates.offer.clone() else {
        return log::info!("updates: the offer went before its dialog");
    };
    let (name, version) = (updates.app.name(), release.version.to_string());
    let state = state_of(&phase);
    let (later, put_off) = (this.clone(), release.clone());
    let mut dialog = UpdateDialog::new(name, env!("CARGO_PKG_VERSION"), version.clone(), state)
        .on_later(move |window, cx| {
            later.update(cx, |updates, cx| updates.later(&put_off, cx));
            window.remove_window();
        });
    // A package manager installs it; Ely names the command.
    if let Some(command) = updates.command() {
        let args = [
            ("app", name),
            ("version", version.as_str()),
            ("command", command.as_str()),
        ];
        dialog = dialog.note(crate::i18n::text(cx, "updates.package", &args));
    } else {
        // Its buttons act on the release it shows.
        let (download, restart) = (this.clone(), this.clone());
        let (fetch, install) = (release.clone(), release.clone());
        dialog = dialog
            .on_download(move |window, cx| {
                download.update(cx, |updates, cx| updates.download(&fetch, cx));
                window.remove_window();
            })
            .on_restart(move |_, cx| {
                restart.update(cx, |updates, cx| updates.restart(&install, cx))
            });
    }
    log::info!("updates: the dialog opens for {name} {version}");
    let this = this.clone();
    let done = move |opened: Result<WindowHandle<Hosted<UpdateDialog>>, Unopened>, cx: &mut App| {
        let handle = match opened {
            Ok(handle) => handle,
            Err(Unopened::Closed) => return,
            Err(Unopened::Failed(error)) => {
                return this.update(cx, |_, cx| {
                    cx.emit(super::UpdateNews::Failed(error.to_string()))
                });
            }
        };
        let following = cx.observe(&this, move |this, cx| follow(&this, handle, cx));
        this.update(cx, |updates, _| {
            updates.dialog = Some(Dialog {
                shown: handle,
                release,
                _follow: following,
            })
        });
        // The offer may have moved while it opened.
        follow(&this, handle, cx);
    };
    crate::opener::open(
        Some(KEY),
        |cx| dialog.open(crate::theme::rem_size(cx), cx),
        done,
        cx,
    )
    .detach();
}

/// The update dialog's opening key.
const KEY: &str = "update";

fn state_of(phase: &Phase) -> UpdateState {
    match phase {
        Phase::Offered => UpdateState::Available,
        Phase::Fetching(done) => UpdateState::Downloading(*done),
        Phase::Fetched(_) => UpdateState::Ready,
    }
}

/// The dialog shows the offer now, or closes with it.
fn follow(this: &Entity<Updates>, handle: WindowHandle<Hosted<UpdateDialog>>, cx: &mut App) {
    let updates = this.read(cx);
    let shown = (updates.dialog.as_ref())
        .filter(|dialog| dialog.shown == handle)
        .map(|dialog| &dialog.release);
    let state = updates
        .offer
        .as_ref()
        .filter(|(release, _)| !updates.dismissed && Some(release) == shown)
        .map(|(_, phase)| state_of(phase));
    let followed = handle.update(cx, |hosted, window, cx| match state {
        Some(state) => {
            hosted.content = hosted.content.clone().state(state);
            cx.notify();
        }
        None => window.remove_window(),
    });
    // A closed dialog stops following.
    if followed.is_err() || state.is_none() {
        log::info!("updates: the dialog no longer follows the offer");
        let this = this.clone();
        cx.defer(move |cx| {
            this.update(cx, |updates, _| {
                if updates
                    .dialog
                    .as_ref()
                    .is_some_and(|dialog| dialog.shown == handle)
                {
                    updates.dialog = None;
                }
            })
        });
    }
}

/// An offered release, for window tests.
#[cfg(test)]
pub(crate) fn offer_for_tests(cx: &mut gpui::App) {
    use gpui::AppContext as _;
    let release = ely_platform::update::Release {
        version: semver::Version::new(9, 0, 0),
        url: "https://example.test/9.dmg".into(),
        sha256: String::new(),
    };
    let updates = cx.new(|_| Updates {
        app: ely_platform::AppId::Mark,
        installed: ely_platform::install::Installed::Bundle(Default::default()),
        offer: Some((release, Phase::Offered)),
        dismissed: false,
        pending: None,
        checked: None,
        note: None,
        dialog: None,
    });
    cx.set_global(super::Updater(updates));
}

/// Puts the test offer off, as "Later" does.
#[cfg(all(test, not(target_os = "macos")))]
pub(crate) fn withdraw_for_tests(cx: &mut gpui::App) {
    let updates = super::updater(cx).expect("an offer to withdraw");
    updates.update(cx, |updates, cx| {
        let shown = updates.offer.clone().expect("an offer").0;
        updates.later(&shown, cx)
    });
}
