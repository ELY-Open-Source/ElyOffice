//! Accounts in the window: add, check, keep, remove (C12.5).

use std::{
    collections::HashMap,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use ely_mail_engine::{
    Account, Auth, Backend, Checked, Protocol, Security, Server, Store, TlsConnector, Vault,
};
use gpui::{App, Entity, TestAppContext, VisualTestContext};

use crate::{
    adding::Step,
    kinds::Kind,
    mail::{Mail, Parts, Providers},
};

mod again;
mod body;
mod cells;
mod chinese;
mod contacts;
mod controls;
mod drafts;
mod files;
mod flows;
mod leaving;
mod links;
mod looking;
mod markup;
mod migrate;
mod notices;
mod offline;
mod organize;
mod outbox;
mod panes;
mod providers;
mod reading;
mod receiving;
mod rules;
mod search;
mod side;
mod storage;
mod syncs;
mod threads;
// AppKit's status item needs the main thread.
#[cfg(not(target_os = "macos"))]
mod tray;
mod whole;
mod writing;

/// A credential store that keeps or refuses.
#[derive(Clone, Default)]
pub(crate) struct Keys {
    pub kept: Arc<Mutex<HashMap<String, String>>>,
    pub refuse: Option<&'static str>,
    pub deletes: Arc<AtomicUsize>,
}

impl Backend for Keys {
    fn get(&self, name: &str) -> Result<Option<String>, String> {
        Ok(self.kept.lock().unwrap().get(name).cloned())
    }

    fn set(&self, name: &str, secret: &str) -> Result<(), String> {
        if let Some(reason) = self.refuse {
            return Err(reason.into());
        }
        self.kept.lock().unwrap().insert(name.into(), secret.into());
        Ok(())
    }

    fn delete(&self, name: &str) -> Result<(), String> {
        self.deletes.fetch_add(1, Ordering::SeqCst);
        if let Some(reason) = self.refuse {
            return Err(reason.into());
        }
        self.kept.lock().unwrap().remove(name);
        Ok(())
    }
}

#[track_caller]
pub(crate) fn settle(cx: &mut VisualTestContext, done: impl Fn(&App) -> bool) {
    settle_within(cx, Duration::from_secs(60), done)
}

/// As `settle`, failing past `wait`.
#[track_caller]
pub(crate) fn settle_within(
    cx: &mut VisualTestContext,
    wait: Duration,
    done: impl Fn(&App) -> bool,
) {
    let deadline = Instant::now() + wait;
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
        if cx.update(|_, app| done(app)) {
            return;
        }
    }
    panic!("the state never settled");
}

pub(crate) fn window<'a>(
    cx: &'a mut TestAppContext,
    dir: &Path,
    keys: Keys,
) -> (Entity<Mail>, &'a mut VisualTestContext) {
    let tls = ely_mail_engine::system_tls().map_err(|err| err.to_string());
    window_with(cx, dir, keys, tls)
}

pub(crate) fn window_with<'a>(
    cx: &'a mut TestAppContext,
    dir: &Path,
    keys: Keys,
    tls: Result<TlsConnector, String>,
) -> (Entity<Mail>, &'a mut VisualTestContext) {
    window_of(cx, dir, keys, tls, Arc::new(Auth::provider))
}

/// As `window_with`, signing in at `providers`.
pub(crate) fn window_of<'a>(
    cx: &'a mut TestAppContext,
    dir: &Path,
    keys: Keys,
    tls: Result<TlsConnector, String>,
    providers: Providers,
) -> (Entity<Mail>, &'a mut VisualTestContext) {
    let parts = parts_of(cx, dir, keys, tls, providers);
    let (mail, cx) = cx.add_window_view(move |window, cx| Mail::new(parts, Some(window), cx));
    settle(cx, |app| mail.read(app).accounts.is_some());
    (mail, cx)
}

/// The app set up as at start; parts in `dir`.
pub(crate) fn parts_of(
    cx: &mut TestAppContext,
    dir: &Path,
    keys: Keys,
    tls: Result<TlsConnector, String>,
    providers: Providers,
) -> Parts {
    // A reopened main window reads its frame from settings.
    ely_platform::test_root();
    cx.executor().allow_parking();
    cx.update(ely_gpui_component::init_for_tests);
    cx.update(|cx| {
        ely_ui::settings::install_defaults(cx);
        ely_ui::i18n::install_as("en-US", cx);
        // As tool_root does: menus before the window.
        let menus = crate::menu::menus(cx);
        let menus = ely_ui::commands::menus(
            ely_platform::AppId::Mail,
            &ely_ui::commands::OPENING,
            false,
            menus,
            cx,
        );
        cx.set_menus(menus);
    });
    Parts {
        store: Store::open(dir).map_err(|err| err.to_string()),
        vault: Vault::new(Box::new(keys)),
        tls,
        providers,
        copies: dir.join("opened"),
        settings: dir.join("settings.json"),
        open: std::sync::Arc::new(|path| {
            OPENED.lock().unwrap().push(path.to_path_buf());
            Ok(())
        }),
    }
}

/// Files the windows opened, in place of their apps.
pub(crate) static OPENED: std::sync::Mutex<Vec<std::path::PathBuf>> =
    std::sync::Mutex::new(Vec::new());

/// The discard port: below every system's ephemeral range.
const CLOSED_PORT: u16 = 9;

/// A port no test server is ever given.
pub(crate) fn closed_port() -> u16 {
    CLOSED_PORT
}

#[test]
fn the_closed_port_is_never_lent_and_refuses() {
    // Ephemeral ports start at 1024 or above everywhere.
    const { assert!(CLOSED_PORT < 1024, "the closed port could be lent") };
    let refused = match std::net::TcpStream::connect(("127.0.0.1", CLOSED_PORT)) {
        Ok(_) => panic!("a service listens on port {CLOSED_PORT}; these tests need it closed"),
        Err(error) => error,
    };
    assert_eq!(refused.kind(), std::io::ErrorKind::ConnectionRefused);
}

/// On this machine's discard port, so syncs end at once.
pub(crate) fn account(address: &str) -> Account {
    let server = |port| Server {
        host: "127.0.0.1".into(),
        port,
        security: Security::Tls,
    };
    Account {
        address: address.into(),
        secret: format!("account:{address}"),
        user: address.into(),
        auth: Auth::Password,
        protocol: Protocol::Imap,
        incoming: server(CLOSED_PORT),
        outgoing: server(CLOSED_PORT),
    }
}

/// Opens the dialog on `kind`.
pub(crate) fn adding(mail: &Entity<Mail>, kind: Kind, cx: &mut VisualTestContext) {
    cx.update(|window, app| {
        mail.update(app, |mail, cx| {
            mail.start_adding(window, cx);
            mail.adding.as_mut().unwrap().set_kind(kind, cx);
        })
    });
}

pub(crate) fn type_in(
    mail: &Entity<Mail>,
    cx: &mut VisualTestContext,
    pick: fn(&crate::adding::Fields) -> &Entity<ely_gpui_component::forms::TextInput>,
    words: &str,
) {
    cx.update(|_, app| {
        let field = pick(&mail.read(app).adding.as_ref().unwrap().fields).clone();
        field.update(app, |field, cx| field.set_text(words.to_owned(), cx));
    });
    cx.run_until_parked();
}

/// A passed check, as servers would answer.
pub(crate) fn passed(
    mail: &Entity<Mail>,
    account: Account,
    kept: &str,
    cx: &mut VisualTestContext,
) {
    cx.update(|_, app| {
        mail.update(app, |mail, _| {
            mail.adding.as_mut().unwrap().step = Step::Checked {
                account: Box::new(account),
                kept: kept.into(),
                checked: Checked {
                    incoming: Ok(()),
                    outgoing: Ok(()),
                },
            };
        })
    });
}

pub(crate) fn step_words(mail: &Entity<Mail>, cx: &mut VisualTestContext) -> String {
    cx.update(
        |_, app| match &mail.read(app).adding.as_ref().unwrap().step {
            Step::Failed(words) => words.to_string(),
            Step::Editing => "editing".into(),
            Step::Signing => "signing".into(),
            Step::Checking => "checking".into(),
            Step::Saving => "saving".into(),
            Step::Checked { .. } => "checked".into(),
        },
    )
}
