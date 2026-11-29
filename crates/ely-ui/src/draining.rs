//! Writes that must reach the disk before the app quits.

use gpui::{App, Global, Task};

/// Each gives its unfinished write, if any.
type Pending = Box<dyn Fn() -> Option<Task<()>>>;

#[derive(Default)]
struct Drains(Vec<Pending>);

impl Global for Drains {}

/// A quit through `quit` first awaits what `pending` gives.
pub fn hold(pending: impl Fn() -> Option<Task<()>> + 'static, cx: &mut App) {
    cx.default_global::<Drains>().0.push(Box::new(pending));
}

/// Quits once every held write has ended.
pub fn quit(cx: &mut App) {
    let writes: Vec<Task<()>> = cx.try_global::<Drains>().map_or_else(Vec::new, |drains| drains.0.iter().filter_map(|pending| pending()).collect());
    if writes.is_empty() {
        return cx.quit();
    }
    log::info!("ui: {} writes finish before quitting", writes.len());
    cx.spawn(async move |cx| {
        for write in writes {
            write.await;
        }
        log::info!("ui: the writes ended; quitting");
        cx.update(|cx| cx.quit());
    })
    .detach();
}
