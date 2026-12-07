//! ElyDoc's reading colour, kept in the app's settings file (#189).

use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use ely_platform::{AppId, settings::Store};
use gpui::{App, AsyncApp, Global};
use serde_json::Value;

const KEY: &str = "reading_color";

/// The tint, `#rrggbb`; none shows the file's colour.
struct Tint {
    store: Option<Store>,
    color: Option<String>,
    latest: Arc<AtomicU64>,
}

impl Global for Tint {}

/// Reads the tint; a bad one is reported, then none.
pub(super) fn install(app: AppId, cx: &mut App) {
    let store = Store::app(app);
    let read = store
        .as_ref()
        .map_err(|error| io::Error::new(error.kind(), error.to_string()))
        .and_then(|store| store.read())
        .and_then(|fields| parse(fields.get(KEY)));
    let color = read.unwrap_or_else(|error| {
        log::error!("settings: {KEY} unreadable: {error}");
        cx.global_mut::<super::Current>()
            .app_error
            .insert(KEY, error.to_string().into());
        None
    });
    cx.set_global(Tint {
        store: store.ok(),
        color,
        latest: Arc::default(),
    });
}

/// Absent or null is none; else `#rrggbb`.
fn parse(saved: Option<&Value>) -> io::Result<Option<String>> {
    match saved {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(color)) if hex(color) => Ok(Some(color.clone())),
        Some(other) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("settings: {KEY} cannot be {other}"),
        )),
    }
}

/// Whether `color` is `#` and six hex digits.
pub fn hex(color: &str) -> bool {
    color.len() == 7
        && color.starts_with('#')
        && color[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// None, for tests.
#[cfg(any(test, feature = "test-support"))]
pub(super) fn install_defaults(cx: &mut App) {
    cx.set_global(Tint {
        store: None,
        color: None,
        latest: Arc::default(),
    });
}

/// The reading colour in force.
pub fn current(cx: &App) -> Option<String> {
    cx.global::<Tint>().color.clone()
}

/// Takes the colour now; the latest one is written.
pub fn set(color: Option<String>, cx: &mut App) {
    let tint = cx.global_mut::<Tint>();
    tint.color = color.clone();
    let latest = tint.latest.clone();
    let turn = latest.fetch_add(1, Ordering::SeqCst) + 1;
    let Some(store) = tint.store.clone() else {
        return super::unsaved(KEY, Some("no settings file for this app".into()), cx);
    };
    cx.spawn(async move |cx: &mut AsyncApp| {
        let value = color.map_or(Value::Null, Value::String);
        let written = cx
            .background_executor()
            .spawn(
                async move { store.set_if(KEY, value, || latest.load(Ordering::SeqCst) == turn) },
            )
            .await;
        if let Err(error) = &written {
            log::error!("settings: {KEY} not saved: {error}");
        }
        cx.update(|cx| {
            // Only the latest choice's outcome shows.
            if cx.global::<Tint>().latest.load(Ordering::SeqCst) == turn {
                super::unsaved(KEY, written.err().map(|error| error.to_string().into()), cx);
            }
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::parse;

    #[test]
    fn a_tint_reads_strictly_and_absent_is_none() {
        assert_eq!(parse(None).unwrap(), None);
        assert_eq!(parse(Some(&json!(null))).unwrap(), None);
        assert_eq!(
            parse(Some(&json!("#c7edcc"))).unwrap().as_deref(),
            Some("#c7edcc")
        );
        for bad in [
            json!("green"),
            json!("#c7edc"),
            json!("#c7edcg"),
            json!(1),
            json!(true),
        ] {
            assert!(parse(Some(&bad)).is_err(), "{bad}");
        }
    }
}
