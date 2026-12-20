//! Every window opens here: one start, one end.

use std::collections::HashMap;

use futures::{
    channel::oneshot,
    future::{FutureExt as _, Shared},
};
use gpui::{AnyWindowHandle, App, Global, SharedString, Task, WindowHandle};

/// Why a window is not there to use.
#[derive(Clone, Debug, PartialEq)]
pub enum Unopened {
    /// It closed before its opener took it.
    Closed,
    Failed(SharedString),
}

impl std::fmt::Display for Unopened {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unopened::Closed => f.write_str("the window closed as it opened"),
            Unopened::Failed(why) => f.write_str(why),
        }
    }
}

/// What a window's opening ended in.
pub type Opened = Result<AnyWindowHandle, Unopened>;

type Waiting = Shared<oneshot::Receiver<Opened>>;

/// Openings under way, by key.
#[derive(Default)]
struct Under(HashMap<&'static str, Waiting>);

impl Global for Under {}

/// Waits for the window opening under `key`, if one is.
pub fn join(key: &'static str, cx: &mut App) -> Option<Task<Opened>> {
    let waiting = cx.try_global::<Under>()?.0.get(key)?.clone();
    log::info!("ui: the {key} window is opening; this ask waits for it");
    Some(wait(waiting, cx))
}

/// Opens through `start`; `done` gets a live window.
pub fn open<V: 'static>(
    key: Option<&'static str>,
    start: impl FnOnce(&mut App) -> Task<anyhow::Result<WindowHandle<V>>>,
    done: impl FnOnce(Result<WindowHandle<V>, Unopened>, &mut App) + 'static,
    cx: &mut App,
) -> Task<Opened> {
    if let Some(joined) = key.and_then(|key| join(key, cx)) {
        return joined;
    }
    let (sent, got) = oneshot::channel();
    let got = got.shared();
    if let Some(key) = key {
        cx.default_global::<Under>().0.insert(key, got.clone());
    }
    let opening = start(cx);
    cx.spawn(async move |cx| {
        let opened = opening.await;
        cx.update(|cx| {
            if let Some(key) = key {
                cx.default_global::<Under>().0.remove(key);
            }
            let opened = match opened {
                Ok(handle) => match handle.update(cx, |_, window, cx| {
                    crate::theme::scale_window(window, cx);
                }) {
                    Ok(()) => Ok(handle),
                    Err(_) => Err(Unopened::Closed),
                },
                Err(error) => Err(Unopened::Failed(format!("{error:#}").into())),
            };
            match &opened {
                Ok(_) => {}
                Err(Unopened::Closed) => log::warn!("ui: a window closed before it was used"),
                Err(error) => log::error!("ui: a window did not open: {error}"),
            }
            let told = opened.clone().map(AnyWindowHandle::from);
            done(opened, cx);
            if sent.send(told).is_err() {
                log::debug!("ui: no one waits for the window");
            }
        })
    })
    .detach();
    wait(got, cx)
}

fn wait(waiting: Waiting, cx: &mut App) -> Task<Opened> {
    cx.spawn(async move |_| {
        waiting.await.unwrap_or_else(|_| {
            Err(Unopened::Failed(
                "the app stopped before the window opened".into(),
            ))
        })
    })
}
