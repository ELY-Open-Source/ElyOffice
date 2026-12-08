//! ElyPDF's highlight colour, kept in the app's settings file (#212).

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

const KEY: &str = "highlight_color";

/// The colour, `0xRRGGBB`; none keeps the app's first.
struct Highlight {
    store: Option<Store>,
    color: Option<u32>,
    latest: Arc<AtomicU64>,
}

impl Global for Highlight {}

/// Reads the colour; a bad one is reported, then none.
pub(super) fn install(app: AppId, cx: &mut App) {
    let store = Store::app(app);
    let read = store
        .as_ref()
        .map_err(|error| io::Error::new(error.kind(), error.to_string()))
        .and_then(load);
    let color = read.unwrap_or_else(|error| {
        log::error!("settings: {KEY} unreadable: {error}");
        cx.global_mut::<super::Current>()
            .app_error
            .insert(KEY, error.to_string().into());
        None
    });
    cx.set_global(Highlight {
        store: store.ok(),
        color,
        latest: Arc::default(),
    });
}

/// The colour `store` holds.
pub fn load(store: &Store) -> io::Result<Option<u32>> {
    parse(store.read()?.get(KEY))
}

/// Absent or null is none; else a colour.
fn parse(saved: Option<&Value>) -> io::Result<Option<u32>> {
    match saved {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) if n.as_u64().is_some_and(|n| n <= 0xFF_FFFF) => {
            Ok(n.as_u64().map(|n| n as u32))
        }
        Some(other) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("settings: {KEY} cannot be {other}"),
        )),
    }
}

/// None, for tests.
#[cfg(any(test, feature = "test-support"))]
pub(super) fn install_defaults(cx: &mut App) {
    cx.set_global(Highlight {
        store: None,
        color: None,
        latest: Arc::default(),
    });
}

/// Tests: keeps choices in `store`.
#[cfg(any(test, feature = "test-support"))]
pub fn keep_in(store: Store, cx: &mut App) {
    cx.global_mut::<Highlight>().store = Some(store);
}

/// The colour chosen, if any.
pub fn current(cx: &App) -> Option<u32> {
    cx.global::<Highlight>().color
}

/// Takes the colour now; the latest one is written.
pub fn set(color: u32, cx: &mut App) {
    let highlight = cx.global_mut::<Highlight>();
    highlight.color = Some(color);
    let latest = highlight.latest.clone();
    let turn = latest.fetch_add(1, Ordering::SeqCst) + 1;
    let Some(store) = highlight.store.clone() else {
        return super::unsaved(KEY, Some("no settings file for this app".into()), cx);
    };
    cx.spawn(async move |cx: &mut AsyncApp| {
        let written = cx
            .background_executor()
            .spawn(async move {
                store.set_if(KEY, Value::from(color), || {
                    latest.load(Ordering::SeqCst) == turn
                })
            })
            .await;
        if let Err(error) = &written {
            log::error!("settings: {KEY} not saved: {error}");
        }
        cx.update(|cx| {
            // Only the latest choice's outcome shows.
            if cx.global::<Highlight>().latest.load(Ordering::SeqCst) == turn {
                super::unsaved(KEY, written.err().map(|error| error.to_string().into()), cx);
            }
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use ely_platform::settings::Store;
    use serde_json::json;

    use super::{load, parse};

    #[test]
    fn a_colour_reads_strictly_and_absent_is_none() {
        assert_eq!(parse(None).unwrap(), None);
        assert_eq!(parse(Some(&json!(null))).unwrap(), None);
        assert_eq!(parse(Some(&json!(0xA6F06E))).unwrap(), Some(0xA6F06E));
        for bad in [
            json!("#A6F06E"),
            json!(0x100_0000),
            json!(-1),
            json!(1.5),
            json!(true),
        ] {
            assert!(parse(Some(&bad)).is_err(), "{bad}");
        }
    }

    #[gpui::test]
    fn a_chosen_colour_reads_back_after_a_restart(cx: &mut gpui::TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("settings.json"));
        cx.update(|cx| {
            crate::settings::install_defaults(cx);
            super::keep_in(store.clone(), cx);
            super::set(0xF9A8D4, cx);
            super::set(0x7FE3F5, cx);
        });
        cx.run_until_parked();
        assert_eq!(load(&store).unwrap(), Some(0x7FE3F5), "the latest choice");
    }
}
