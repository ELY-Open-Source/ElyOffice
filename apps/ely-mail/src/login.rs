//! Starting ElyMail at login, into the tray (#229).

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use ely_gpui_component::{forms::Switch, settings::SettingsRow};
use ely_platform::{AppId, login_start};
use gpui::{AnyElement, App, Context, IntoElement, WeakEntity};

use crate::mail::{Mail, text};

/// Whether ElyMail starts at login, as last read or set.
#[derive(Default)]
pub struct Login {
    /// None until read; an unreadable entry says why.
    pub read: Option<Result<bool, String>>,
    turn: Arc<AtomicU64>,
    /// One write at a time; each checks its turn inside.
    pub(crate) gate: Arc<tokio::sync::Mutex<()>>,
}

impl Mail {
    /// Reads the system's entry off the window thread.
    pub(crate) fn read_login(&mut self, cx: &mut Context<Self>) {
        let (latest, turn) = (
            self.login.turn.clone(),
            self.login.turn.load(Ordering::SeqCst),
        );
        let read = (cx.background_executor())
            .spawn(async { login_start::enabled(AppId::Mail).map_err(|error| error.to_string()) });
        cx.spawn(async move |this, cx| {
            let on = read.await;
            match &on {
                Ok(on) => log::info!("mail: starts at login: {on}"),
                Err(error) => log::error!("mail: the login entry is unreadable: {error}"),
            }
            // A choice made meanwhile stands.
            if latest.load(Ordering::SeqCst) != turn {
                return;
            }
            this.update(cx, |mail, cx| {
                mail.login.read = Some(on);
                cx.refresh_windows();
            })
            .ok();
        })
        .detach();
    }

    /// Writes the latest choice; a failure reads the entry again.
    pub(crate) fn set_login(&mut self, on: bool, cx: &mut Context<Self>) {
        self.login.read = Some(Ok(on));
        let turn = self.login.turn.fetch_add(1, Ordering::SeqCst) + 1;
        let (latest, gate) = (self.login.turn.clone(), self.login.gate.clone());
        // Only the latest choice is written.
        let written = cx.background_executor().spawn(async move {
            let _held = gate.lock().await;
            match latest.load(Ordering::SeqCst) == turn {
                true => login_start::set(AppId::Mail, on).map(|()| true),
                false => Ok(false),
            }
        });
        let latest = self.login.turn.clone();
        cx.spawn(async move |this, cx| {
            let written = written.await;
            this.update(cx, |mail, cx| match written {
                Err(error) if latest.load(Ordering::SeqCst) == turn => {
                    mail.failed("settings.login.unsaved", &error.to_string(), cx);
                    mail.read_login(cx);
                }
                Err(_) => log::info!("mail: an older login choice failed to save"),
                Ok(_) => {}
            })
            .ok();
        })
        .detach();
        cx.refresh_windows();
    }

    /// Shown only while a closed window leaves the tray.
    pub(crate) fn login_row(&self, this: &WeakEntity<Mail>, cx: &App) -> Option<AnyElement> {
        if !ely_ui::tray::kept(cx) {
            return None;
        }
        let row = SettingsRow::new(text(cx, "settings.login", &[]));
        let on = match &self.login.read {
            None => return Some(row.into_any_element()),
            Some(Err(error)) => {
                let words = text(cx, "settings.login.unread", &[("error", error)]);
                return Some(row.description(words).into_any_element());
            }
            Some(Ok(on)) => *on,
        };
        let this = this.clone();
        let switch = Switch::new("settings-login", on)
            .name(text(cx, "settings.login", &[]))
            .on_change(move |on, _, cx| {
                this.update(cx, |mail, cx| mail.set_login(on, cx)).ok();
            });
        let row = row.description(text(cx, "settings.login.hint", &[]));
        Some(row.control(switch).into_any_element())
    }
}
