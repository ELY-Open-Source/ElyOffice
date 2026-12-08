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

/// Highlight colours, 0xRRGGBB; the first is MuPDF's default.
pub const COLORS: [u32; 6] = [0xFFFF00, 0xA6F06E, 0x7FE3F5, 0xF9A8D4, 0xFDBA74, 0xC4B5FD];

/// The colour chosen; none keeps the first.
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

/// Absent or null is none; else one of `COLORS`.
fn parse(saved: Option<&Value>) -> io::Result<Option<u32>> {
    match saved {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n))
            if n.as_u64()
                .is_some_and(|n| COLORS.iter().any(|&c| u64::from(c) == n)) =>
        {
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

/// The colour new highlights take.
pub fn current(cx: &App) -> u32 {
    cx.global::<Highlight>().color.unwrap_or(COLORS[0])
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
    // In the settings' queue: a quit waits for it.
    let write = super::writes::in_turn(
        move || {
            let written = store.set_if(KEY, Value::from(color), || {
                latest.load(Ordering::SeqCst) == turn
            });
            // Logged here: the app may have gone.
            if let Err(error) = &written {
                log::error!("settings: {KEY} not saved: {error}");
            }
            written
        },
        cx,
    );
    cx.spawn(async move |cx: &mut AsyncApp| {
        let Some(written) = write.await else {
            return log::info!("settings: {KEY}'s write gave no answer");
        };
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

    use super::{COLORS, load, parse};

    #[test]
    fn a_colour_reads_strictly_and_absent_is_none() {
        assert_eq!(parse(None).unwrap(), None);
        assert_eq!(parse(Some(&json!(null))).unwrap(), None);
        for color in COLORS {
            assert_eq!(parse(Some(&json!(color))).unwrap(), Some(color));
        }
        for bad in [
            json!(0x000000),
            json!(0xFF0000),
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
    fn a_colour_chosen_as_the_app_quits_reads_back(cx: &mut gpui::TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("settings.json"));
        cx.update(|cx| {
            crate::settings::install_defaults(cx);
            super::keep_in(store.clone(), cx);
        });
        let go = crate::settings::writes::gate(cx);
        cx.update(|cx| {
            super::set(0xF9A8D4, cx);
            super::set(0x7FE3F5, cx);
            crate::draining::quit(cx);
        });
        cx.run_until_parked();
        assert_eq!(cx.quit_requests(), 0, "the quit waits for the colour");
        assert_eq!(load(&store).unwrap(), None, "not yet written");
        go.send(()).expect("the gate waits");
        cx.run_until_parked();
        assert_eq!(cx.quit_requests(), 1, "then the app quits");
        assert_eq!(load(&store).unwrap(), Some(0x7FE3F5), "the latest choice");
    }
}
