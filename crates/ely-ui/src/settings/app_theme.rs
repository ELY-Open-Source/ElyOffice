//! Optional per-app theme override kept in the app's settings file.

use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use ely_platform::{
    AppId,
    settings::{APP_THEME, APPEARANCE, AppTheme, Appearance, Store, THEME, ThemePreset},
};
use gpui::{App, AsyncApp, Global};
use serde_json::Value;

struct AppThemeState {
    store: Option<Store>,
    /// What the file holds.
    saved: Option<AppTheme>,
    /// A choice not yet written; a failure drops it.
    pending: Option<Option<AppTheme>>,
    /// The turn of the write `saved` came from.
    saved_turn: u64,
    turns: Arc<AtomicU64>,
}

impl Global for AppThemeState {}

/// Reads this app's theme override, if one was saved.
pub(super) fn install(app: AppId, cx: &mut App) {
    let store = Store::app(app);
    let read = store
        .as_ref()
        .map_err(|error| io::Error::new(error.kind(), error.to_string()))
        .and_then(|store| {
            let fields = store.read()?;
            AppTheme::parse(fields.get(APP_THEME))
        });
    let choice = read.unwrap_or_else(|error| {
        log::error!("settings: app theme unreadable: {error}");
        cx.global_mut::<super::Current>()
            .app_error
            .insert(super::APP_THEME_KEY, error.to_string().into());
        None
    });
    cx.set_global(AppThemeState {
        store: store.ok(),
        saved: choice,
        pending: None,
        saved_turn: 0,
        turns: Arc::default(),
    });
}

/// Defaults with no override, for tests.
#[cfg(any(test, feature = "test-support"))]
pub(super) fn install_defaults(cx: &mut App) {
    cx.set_global(AppThemeState {
        store: None,
        saved: None,
        pending: None,
        saved_turn: 0,
        turns: Arc::default(),
    });
}

/// This app's own theme override: the pending one, else saved.
pub fn current(cx: &App) -> Option<AppTheme> {
    cx.try_global::<AppThemeState>()
        .and_then(|state| state.pending.unwrap_or(state.saved))
}

/// What the controls show: shared picks still waiting count.
pub(crate) fn shown(cx: &App) -> (ThemePreset, Appearance) {
    if let Some(own) = current(cx) {
        return (own.preset, own.appearance);
    }
    let (theme, appearance) = effective(cx);
    let waiting =
        |key| super::picks::waiting(key, cx).and_then(|word| word.as_str().map(str::to_owned));
    (
        waiting(THEME)
            .and_then(|word| ThemePreset::of(&word))
            .unwrap_or(theme),
        waiting(APPEARANCE)
            .and_then(|word| Appearance::ALL.into_iter().find(|(_, name)| *name == word))
            .map_or(appearance, |(mode, _)| mode),
    )
}

/// Active preset and appearance: app override, else shared.
pub fn effective(cx: &App) -> (ThemePreset, Appearance) {
    match current(cx) {
        Some(own) => (own.preset, own.appearance),
        None => {
            let shared = super::current(cx);
            (shared.theme, shared.appearance)
        }
    }
}

/// Sets or clears this app's individual theme override.
pub fn set(choice: Option<AppTheme>, cx: &mut App) {
    let (store, turns, asked) = {
        let state = cx.global_mut::<AppThemeState>();
        if state.pending.unwrap_or(state.saved) == choice {
            return;
        }
        state.pending = Some(choice);
        let asked = state.turns.fetch_add(1, Ordering::SeqCst) + 1;
        (state.store.clone(), Arc::clone(&state.turns), asked)
    };
    crate::theme::settings_changed(cx);
    cx.refresh_windows();
    let Some(store) = store else {
        let state = cx.global_mut::<AppThemeState>();
        (state.saved, state.pending) = (choice, None);
        return;
    };
    let value = choice.map_or(Value::Null, AppTheme::to_value);
    let write = super::writes::in_turn(
        move || {
            let still = || turns.load(Ordering::SeqCst) == asked;
            let written = store.set_if(APP_THEME, value, still);
            // Logged here: the app may have gone when it ends.
            if let Err(error) = &written {
                log::error!("settings: app theme not saved: {error}");
            }
            written
        },
        cx,
    );
    let check = Arc::clone(&cx.global::<AppThemeState>().turns);
    cx.spawn(async move |cx: &mut AsyncApp| {
        let Some(written) = write.await else { return };
        cx.update(|cx| heard(asked, choice, written, check.load(Ordering::SeqCst), cx));
    })
    .detach();
}

/// Write `asked`'s answer, in whatever order answers come.
fn heard(
    asked: u64,
    choice: Option<AppTheme>,
    written: io::Result<bool>,
    latest: u64,
    cx: &mut App,
) {
    let state = cx.global_mut::<AppThemeState>();
    // The file holds the newest write that landed.
    if matches!(written, Ok(true)) && asked > state.saved_turn {
        (state.saved, state.saved_turn) = (choice, asked);
    }
    if latest != asked {
        return;
    }
    state.pending = None;
    if written.is_err() {
        // Back to the saved override; the theme follows.
        crate::theme::settings_changed(cx);
    }
    super::unsaved(
        super::APP_THEME_KEY,
        written.err().map(|error| error.to_string().into()),
        cx,
    );
}

#[cfg(test)]
mod tests {
    use ely_platform::settings::{APP_THEME, AppTheme, Appearance, Store, ThemePreset};
    use gpui::TestAppContext;

    #[gpui::test]
    fn per_app_theme_overrides_shared_and_clears_back(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = Store::at(dir.path().join("settings.json"));
        cx.update(|cx| {
            ely_gpui_component::init_for_tests(cx);
            super::super::install_defaults(cx);
            crate::theme::install(cx);
            cx.global_mut::<super::AppThemeState>().store = Some(store.clone());
            assert_eq!(
                super::effective(cx),
                (ThemePreset::Default, Appearance::System)
            );

            let own = AppTheme {
                preset: ThemePreset::Paper,
                appearance: Appearance::Dark,
            };
            super::set(Some(own), cx);
            assert_eq!(super::current(cx), Some(own));
            assert_eq!(super::effective(cx), (ThemePreset::Paper, Appearance::Dark));
        });
        cx.run_until_parked();
        let fields = store.read().expect("reads back");
        assert_eq!(
            AppTheme::parse(fields.get(APP_THEME)).expect("parses"),
            Some(AppTheme {
                preset: ThemePreset::Paper,
                appearance: Appearance::Dark
            })
        );

        cx.update(|cx| {
            super::set(None, cx);
            assert_eq!(super::current(cx), None);
            assert_eq!(
                super::effective(cx),
                (ThemePreset::Default, Appearance::System)
            );
        });
        cx.run_until_parked();
        let fields = store.read().expect("reads cleared");
        assert_eq!(
            AppTheme::parse(fields.get(APP_THEME)).expect("parses null"),
            None
        );
    }

    #[gpui::test]
    fn a_failed_override_falls_back_and_can_be_tried_again(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().expect("temp dir");
        // A folder where the file goes: writing fails.
        let broken = Store::at(dir.path().to_path_buf());
        let own = AppTheme {
            preset: ThemePreset::Indigo,
            appearance: Appearance::Light,
        };
        cx.update(|cx| {
            ely_gpui_component::init_for_tests(cx);
            super::super::install_defaults(cx);
            crate::theme::install(cx);
            cx.global_mut::<super::AppThemeState>().store = Some(broken);
            super::set(Some(own), cx);
            assert_eq!(super::current(cx), Some(own), "shown while it is written");
        });
        cx.run_until_parked();
        cx.update(|cx| {
            assert_eq!(super::current(cx), None, "back to what the file holds");
            assert!(
                cx.global::<super::super::Current>()
                    .unsaved
                    .contains_key(super::super::APP_THEME_KEY),
                "the failure shows"
            );
            let mended = Store::at(dir.path().join("settings.json"));
            cx.global_mut::<super::AppThemeState>().store = Some(mended);
            super::set(Some(own), cx);
        });
        cx.run_until_parked();
        cx.update(|cx| {
            assert_eq!(
                super::current(cx),
                Some(own),
                "the same choice again is written"
            );
            assert!(
                !cx.global::<super::super::Current>()
                    .unsaved
                    .contains_key(super::super::APP_THEME_KEY)
            );
            // Clearing fails too: the override stays, and says so.
            cx.global_mut::<super::AppThemeState>().store =
                Some(Store::at(dir.path().to_path_buf()));
            super::set(None, cx);
            assert_eq!(
                super::current(cx),
                None,
                "all apps shows while it is written"
            );
        });
        cx.run_until_parked();
        cx.update(|cx| {
            assert_eq!(super::current(cx), Some(own), "back to the saved override");
            assert!(
                cx.global::<super::super::Current>()
                    .unsaved
                    .contains_key(super::super::APP_THEME_KEY)
            );
        });
    }

    #[gpui::test]
    fn a_later_failure_falls_back_to_what_an_earlier_write_saved(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("settings.json");
        let (good, broken) = (Store::at(file.clone()), Store::at(dir.path().to_path_buf()));
        let first = AppTheme {
            preset: ThemePreset::Sage,
            appearance: Appearance::Dark,
        };
        let second = AppTheme {
            preset: ThemePreset::Indigo,
            appearance: Appearance::Light,
        };
        cx.update(|cx| {
            ely_gpui_component::init_for_tests(cx);
            super::super::install_defaults(cx);
            crate::theme::install(cx);
            cx.global_mut::<super::AppThemeState>().store = Some(good);
            super::set(Some(first), cx);
        });
        // The first lands on disk before its answer is heard.
        let landed = || {
            Store::at(file.clone())
                .read()
                .ok()
                .and_then(|fields| AppTheme::parse(fields.get(APP_THEME)).ok().flatten())
        };
        while landed() != Some(first) {
            assert!(cx.executor().tick(), "the first write never ran");
        }
        cx.update(|cx| {
            assert!(
                cx.global::<super::AppThemeState>().pending.is_some(),
                "its answer is not heard yet"
            );
            cx.global_mut::<super::AppThemeState>().store = Some(broken);
            super::set(Some(second), cx);
        });
        cx.run_until_parked();
        cx.update(|cx| {
            assert_eq!(
                super::current(cx),
                Some(first),
                "back to what the file holds"
            )
        });
    }

    #[gpui::test]
    fn answers_heard_out_of_order_keep_the_newest_write(cx: &mut TestAppContext) {
        let paper = AppTheme {
            preset: ThemePreset::Paper,
            appearance: Appearance::Dark,
        };
        let indigo = AppTheme {
            preset: ThemePreset::Indigo,
            appearance: Appearance::Light,
        };
        cx.update(|cx| {
            ely_gpui_component::init_for_tests(cx);
            super::super::install_defaults(cx);
            crate::theme::install(cx);
            // Turn 2 is heard before turn 1; both landed.
            super::heard(2, Some(indigo), Ok(true), 2, cx);
            super::heard(1, Some(paper), Ok(true), 2, cx);
            assert_eq!(
                super::current(cx),
                Some(indigo),
                "the later write stays saved"
            );
            super::heard(3, Some(paper), Err(std::io::Error::other("full")), 3, cx);
            assert_eq!(
                super::current(cx),
                Some(indigo),
                "a failure falls back to it"
            );
        });
    }
}
