//! An app's on-off choices, each kept in its settings file.

use std::{
    collections::HashMap,
    io,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use ely_platform::{AppId, settings::Store};
use gpui::{App, AsyncApp, Global};
use serde_json::Value;

/// One choice: its key, and what absent means.
#[derive(Clone, Copy)]
pub struct Choice {
    pub key: &'static str,
    default: bool,
}

/// Ordinary files save on their own (§6.2).
pub const AUTOSAVE: Choice = Choice {
    key: "autosave",
    default: false,
};
/// New mail shows a system notification (MAIL-15).
pub const NOTIFY: Choice = Choice {
    key: "notifications",
    default: true,
};
/// ElyMail starts at login (#229).
pub const AUTOSTART: Choice = Choice {
    key: "autostart",
    default: false,
};
/// Tracked deletions stay struck in the text (#143).
pub const STRUCK: Choice = Choice {
    key: "deletions_struck",
    default: false,
};
/// Tracked changes coloured by kind, not reviser (#209).
pub const BY_KIND: Choice = Choice {
    key: "changes_by_kind",
    default: false,
};
const ALL: [Choice; 5] = [AUTOSAVE, NOTIFY, AUTOSTART, STRUCK, BY_KIND];

/// Each choice and its latest switch.
struct Switches {
    store: Option<Store>,
    on: HashMap<&'static str, (bool, Arc<AtomicU64>)>,
}

impl Global for Switches {}

/// Reads `app`'s choices; a bad one is reported, then defaulted.
pub(super) fn install(app: AppId, cx: &mut App) {
    let store = Store::app(app);
    let saved = store
        .as_ref()
        .map_err(|error| io::Error::new(error.kind(), error.to_string()))
        .and_then(|store| store.read());
    let mut on = HashMap::new();
    for choice in ALL {
        let read = saved
            .as_ref()
            .map_err(|error| io::Error::new(error.kind(), error.to_string()))
            .and_then(|fields| parse(choice, fields.get(choice.key)));
        let value = read.unwrap_or_else(|error| {
            log::error!("settings: {} unreadable: {error}", choice.key);
            cx.global_mut::<super::Current>()
                .app_error
                .insert(choice.key, error.to_string().into());
            choice.default
        });
        on.insert(choice.key, (value, Arc::default()));
    }
    cx.set_global(Switches {
        store: store.ok(),
        on,
    });
}

/// Absent is the default; else a boolean.
fn parse(choice: Choice, saved: Option<&Value>) -> io::Result<bool> {
    match saved {
        None => Ok(choice.default),
        Some(Value::Bool(on)) => Ok(*on),
        Some(other) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("settings: {} cannot be {other}", choice.key),
        )),
    }
}

/// Defaults without reading the file: for tests.
#[cfg(any(test, feature = "test-support"))]
pub(super) fn install_defaults(cx: &mut App) {
    let on = ALL
        .iter()
        .map(|choice| (choice.key, (choice.default, Arc::default())))
        .collect();
    cx.set_global(Switches { store: None, on });
}

/// Whether `choice` is on.
pub fn on(choice: Choice, cx: &App) -> bool {
    cx.global::<Switches>().on[choice.key].0
}

/// Takes the switch now; the latest one is written.
pub fn set(choice: Choice, on: bool, cx: &mut App) {
    let switches = cx.global_mut::<Switches>();
    let entry = switches
        .on
        .get_mut(choice.key)
        .expect("every choice is read");
    entry.0 = on;
    let latest = entry.1.clone();
    let turn = latest.fetch_add(1, Ordering::SeqCst) + 1;
    let Some(store) = switches.store.clone() else {
        return super::unsaved(choice.key, Some("no settings file for this app".into()), cx);
    };
    // In the settings' queue: a quit waits for it.
    let write = super::writes::in_turn(
        move || {
            let written = save(&store, choice, on, turn, &latest);
            // Logged here: the app may have gone when it ends.
            if let Err(error) = &written {
                log::error!("settings: {} not saved: {error}", choice.key);
            }
            written
        },
        cx,
    );
    cx.spawn(async move |cx: &mut AsyncApp| {
        let Some(written) = write.await else {
            return log::info!("settings: {}'s write gave no answer", choice.key);
        };
        cx.update(|cx| {
            super::unsaved(
                choice.key,
                written.err().map(|error| error.to_string().into()),
                cx,
            )
        });
    })
    .detach();
}

/// Writes switch `turn` unless a later one came first.
fn save(
    store: &Store,
    choice: Choice,
    on: bool,
    turn: u64,
    latest: &AtomicU64,
) -> io::Result<bool> {
    store.set_if(choice.key, Value::Bool(on), || {
        latest.load(Ordering::SeqCst) == turn
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use std::sync::atomic::AtomicU64;

    use ely_platform::settings::Store;

    use super::{AUTOSAVE, AUTOSTART, NOTIFY, STRUCK, parse, save};

    #[test]
    fn a_switch_reads_strictly_and_absent_is_its_default() {
        assert!(!parse(AUTOSAVE, None).unwrap());
        assert!(parse(NOTIFY, None).unwrap());
        assert!(!parse(AUTOSTART, None).unwrap());
        assert!(parse(AUTOSAVE, Some(&json!(true))).unwrap());
        assert!(!parse(NOTIFY, Some(&json!(false))).unwrap());
        for bad in [json!("yes"), json!(1), json!(null)] {
            assert!(parse(AUTOSAVE, Some(&bad)).is_err(), "{bad}");
        }
    }

    #[gpui::test]
    fn a_switch_flipped_as_the_app_quits_reads_back(cx: &mut gpui::TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("settings.json"));
        cx.update(|cx| {
            crate::settings::install_defaults(cx);
            cx.global_mut::<super::Switches>().store = Some(store.clone());
        });
        let go = crate::settings::writes::gate(cx);
        cx.update(|cx| {
            super::set(STRUCK, true, cx);
            crate::draining::quit(cx);
        });
        cx.run_until_parked();
        assert_eq!(cx.quit_requests(), 0, "the quit waits for the switch");
        assert!(
            store.read().unwrap().get(STRUCK.key).is_none(),
            "not yet written"
        );
        go.send(()).expect("the gate waits");
        cx.run_until_parked();
        assert_eq!(cx.quit_requests(), 1, "then the app quits");
        let kept = store.read().unwrap();
        assert!(
            parse(STRUCK, kept.get(STRUCK.key)).unwrap(),
            "the restart reads it"
        );
    }

    #[test]
    fn an_earlier_switch_saved_late_leaves_the_latest() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("settings.json"));
        let latest = AtomicU64::new(2);
        // On, then off: the later save runs first.
        assert!(save(&store, NOTIFY, false, 2, &latest).unwrap());
        assert!(
            !save(&store, NOTIFY, true, 1, &latest).unwrap(),
            "the earlier switch is dropped"
        );
        assert_eq!(store.read().unwrap()["notifications"], json!(false));
    }
}
