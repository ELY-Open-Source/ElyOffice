//! Whether web pictures load: always, on asking, never (#230).

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use ely_gpui_component::{buttons::SegmentedControl, settings::SettingsRow};
use ely_platform::settings::Store as Settings;
use gpui::{AnyElement, App, Context, IntoElement, WeakEntity};
use serde_json::Value;

use crate::mail::{Mail, text};

const KEY: &str = "remote_pictures";

/// What happens to a letter's web pictures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Policy {
    /// Every letter's load; trackers never do.
    Always,
    /// Asked per letter or sender, as before.
    #[default]
    Ask,
    /// None load, trusted senders' included.
    Never,
}

const WORDS: [(Policy, &str); 3] = [
    (Policy::Always, "always"),
    (Policy::Ask, "ask"),
    (Policy::Never, "never"),
];

/// The policy read, and its latest change.
#[derive(Default)]
pub struct Remote {
    /// None until read; a bad saved value says why.
    pub read: Option<Result<Policy, String>>,
    turn: Arc<AtomicU64>,
    /// Counts turns to Never; a fetch started before stops.
    pub(crate) era: Arc<AtomicU64>,
}

/// Absent is Ask; else one of the three words.
pub fn parse(saved: Option<&Value>) -> Result<Policy, String> {
    match saved {
        None => Ok(Policy::Ask),
        Some(Value::String(word)) => (WORDS.iter())
            .find(|(_, known)| known == word)
            .map(|(policy, _)| *policy)
            .ok_or_else(|| format!("{KEY} cannot be {word:?}")),
        Some(other) => Err(format!("{KEY} cannot be {other}")),
    }
}

fn word(policy: Policy) -> &'static str {
    WORDS
        .iter()
        .find(|(known, _)| *known == policy)
        .map_or("ask", |(_, word)| word)
}

/// Every settings window shows mail's own choices.
pub fn install(mail: WeakEntity<Mail>, cx: &mut App) {
    let rows = move |cx: &App| {
        mail.upgrade().map_or_else(Vec::new, |entity| {
            let read = entity.read(cx);
            let login = read.login_row(&mail, cx);
            std::iter::once(read.remote_row(&mail, cx))
                .chain(login)
                .collect()
        })
    };
    ely_ui::settings::add_mail_rows(std::rc::Rc::new(rows), cx);
}

impl Mail {
    /// The policy in force: None until read; unreadable is Ask.
    pub fn policy(&self) -> Option<Policy> {
        match &self.remote.read {
            None => None,
            Some(Ok(policy)) => Some(*policy),
            Some(Err(_)) => Some(Policy::Ask),
        }
    }

    /// Whether a letter's pictures load as it opens.
    pub fn loads(&self, trusted: bool) -> bool {
        match self.policy() {
            Some(Policy::Always) => true,
            Some(Policy::Ask) => trusted,
            Some(Policy::Never) | None => false,
        }
    }

    /// Reads the saved policy off the window thread.
    pub(crate) fn read_remote(&mut self, cx: &mut Context<Self>) {
        let settings = Settings::at(self.settings.clone());
        let (latest, turn) = (
            self.remote.turn.clone(),
            self.remote.turn.load(Ordering::SeqCst),
        );
        let read = cx.background_executor().spawn(async move {
            settings
                .read()
                .map_err(|error| error.to_string())
                .and_then(|saved| parse(saved.get(KEY)))
        });
        cx.spawn(async move |this, cx| {
            let policy = read.await;
            match &policy {
                Ok(policy) => log::info!("mail: web pictures: {policy:?}"),
                Err(error) => log::error!("mail: the web picture choice is unreadable: {error}"),
            }
            // A choice made meanwhile stands.
            if latest.load(Ordering::SeqCst) != turn {
                return;
            }
            this.update(cx, |mail, cx| {
                mail.remote.read = Some(policy);
                mail.policy_taken(cx);
            })
            .ok();
        })
        .detach();
    }

    /// Takes a policy and writes the latest.
    pub(crate) fn set_policy(&mut self, policy: Policy, cx: &mut Context<Self>) {
        log::info!("mail: web pictures now {policy:?}");
        if policy == Policy::Never {
            self.remote.era.fetch_add(1, Ordering::SeqCst);
        }
        self.remote.read = Some(Ok(policy));
        let turn = self.remote.turn.fetch_add(1, Ordering::SeqCst) + 1;
        let (latest, settings) = (
            self.remote.turn.clone(),
            Settings::at(self.settings.clone()),
        );
        let value = Value::from(word(policy));
        // Only the latest choice is written.
        let written = cx.background_executor().spawn(async move {
            settings.set_if(KEY, value, || latest.load(Ordering::SeqCst) == turn)
        });
        let latest = self.remote.turn.clone();
        cx.spawn(async move |this, cx| {
            let written = written.await;
            this.update(cx, |mail, cx| match written {
                Err(error) if latest.load(Ordering::SeqCst) == turn => {
                    mail.failed("settings.remote.unsaved", &error.to_string(), cx)
                }
                Err(_) => log::info!("mail: an older picture choice failed to save"),
                Ok(_) => {}
            })
            .ok();
        })
        .detach();
        self.policy_taken(cx);
    }

    /// Shown letters follow the policy now; loaded pictures stay.
    pub(crate) fn policy_taken(&mut self, cx: &mut Context<Self>) {
        let shown: Vec<_> = (self.letters_mut().iter())
            .filter_map(|each| Some((each.stored.id, each.open.as_ref().ok()?.trusted)))
            .collect();
        for (id, trusted) in shown {
            if self.loads(trusted) {
                self.load_pictures(id, cx);
            }
        }
        cx.refresh_windows();
    }

    pub(crate) fn remote_row(&self, this: &WeakEntity<Mail>, cx: &App) -> AnyElement {
        let row = SettingsRow::new(text(cx, "settings.remote", &[]));
        let policy = match &self.remote.read {
            None => return row.into_any_element(),
            Some(Err(error)) => {
                let words = text(cx, "settings.remote.unread", &[("error", error)]);
                return row.description(words).into_any_element();
            }
            Some(Ok(policy)) => *policy,
        };
        let this = this.clone();
        let control = WORDS
            .iter()
            .fold(
                SegmentedControl::new("settings-remote", word(policy)),
                |control, (_, word)| {
                    let label = text(cx, &format!("settings.remote.{word}"), &[]);
                    control.segment(*word, label, None)
                },
            )
            .on_change(move |picked, _, cx| {
                let Ok(policy) = parse(Some(&Value::from(picked.to_string()))) else {
                    return log::error!("mail: no web picture choice {picked}");
                };
                this.update(cx, |mail, cx| mail.set_policy(policy, cx)).ok();
            });
        row.description(text(cx, "settings.remote.hint", &[]))
            .control(control)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Policy, parse};

    #[test]
    fn a_picture_choice_reads_strictly_and_absent_asks() {
        assert_eq!(parse(None), Ok(Policy::Ask));
        assert_eq!(parse(Some(&json!("always"))), Ok(Policy::Always));
        assert_eq!(parse(Some(&json!("never"))), Ok(Policy::Never));
        for bad in [json!("Always"), json!(true), json!(null), json!(1)] {
            assert!(parse(Some(&bad)).is_err(), "{bad}");
        }
    }
}
