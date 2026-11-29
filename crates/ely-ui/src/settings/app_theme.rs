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
    settings::{APP_THEME, AppTheme, Appearance, Store, ThemePreset},
};
use gpui::{App, AsyncApp, Global};
use serde_json::Value;

struct AppThemeState {
    store: Option<Store>,
    choice: Option<AppTheme>,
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
        choice,
        turns: Arc::default(),
    });
}

/// Defaults with no override, for tests.
#[cfg(any(test, feature = "test-support"))]
pub(super) fn install_defaults(cx: &mut App) {
    cx.set_global(AppThemeState {
        store: None,
        choice: None,
        turns: Arc::default(),
    });
}

/// This app's own theme override, if any.
pub fn current(cx: &App) -> Option<AppTheme> {
    cx.try_global::<AppThemeState>().and_then(|state| state.choice)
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
        if state.choice == choice {
            return;
        }
        state.choice = choice;
        let asked = state.turns.fetch_add(1, Ordering::SeqCst) + 1;
        (state.store.clone(), Arc::clone(&state.turns), asked)
    };
    crate::theme::settings_changed(cx);
    cx.refresh_windows();
    let Some(store) = store else {
        return;
    };
    let value = choice.map_or(Value::Null, AppTheme::to_value);
    let write = super::writes::in_turn(move || {
        let still = || turns.load(Ordering::SeqCst) == asked;
        let written = store.set_if(APP_THEME, value, still);
        // Logged here: the app may have gone when it ends.
        if let Err(error) = &written {
            log::error!("settings: app theme not saved: {error}");
        }
        written
    }, cx);
    let check = Arc::clone(&cx.global::<AppThemeState>().turns);
    cx.spawn(async move |cx: &mut AsyncApp| {
        let Some(written) = write.await else { return };
        cx.update(|cx| {
            if check.load(Ordering::SeqCst) != asked {
                return;
            }
            super::unsaved(super::APP_THEME_KEY, written.err().map(|error| error.to_string().into()), cx);
        });
    })
    .detach();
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
            assert_eq!(super::effective(cx), (ThemePreset::Default, Appearance::System));

            let own = AppTheme { preset: ThemePreset::Paper, appearance: Appearance::Dark };
            super::set(Some(own), cx);
            assert_eq!(super::current(cx), Some(own));
            assert_eq!(super::effective(cx), (ThemePreset::Paper, Appearance::Dark));
        });
        cx.run_until_parked();
        let fields = store.read().expect("reads back");
        assert_eq!(
            AppTheme::parse(fields.get(APP_THEME)).expect("parses"),
            Some(AppTheme { preset: ThemePreset::Paper, appearance: Appearance::Dark })
        );

        cx.update(|cx| {
            super::set(None, cx);
            assert_eq!(super::current(cx), None);
            assert_eq!(super::effective(cx), (ThemePreset::Default, Appearance::System));
        });
        cx.run_until_parked();
        let fields = store.read().expect("reads cleared");
        assert_eq!(AppTheme::parse(fields.get(APP_THEME)).expect("parses null"), None);
    }
}
