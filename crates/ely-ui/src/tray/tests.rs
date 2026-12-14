#[cfg(not(target_os = "macos"))]
use std::{cell::Cell, rc::Rc};

use ely_platform::AppId;
use gpui::{
    AnyWindowHandle, AppContext as _, Context, IntoElement, Render, TestAppContext, Window,
};

#[cfg(not(target_os = "macos"))]
const PNG: &[u8] = include_bytes!("../../../../assets/icons/ely-mail.png");
/// Unshipped: its saved window place is no one's.
const APP: AppId = AppId::Agent;

struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div()
    }
}

fn root(window: &mut Window, cx: &mut gpui::App) -> gpui::Entity<crate::Root> {
    let blank = cx.new(|_| Blank);
    crate::tool_root(APP, blank.into(), Vec::new(), window, cx)
}

fn installed(cx: &mut TestAppContext) {
    ely_platform::test_root();
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        crate::settings::install_defaults(cx);
        crate::theme::install(cx);
        crate::i18n::install_as("en-US", cx);
    });
}

async fn open(cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.update(|cx| {
        crate::run::main_window(
            APP,
            crate::run::Smoke::Off,
            false,
            |_, window, cx| root(window, cx),
            |_, _| {},
            cx,
        )
    })
    .await
    .expect("a window")
}

fn close(window: AnyWindowHandle, cx: &mut TestAppContext) {
    window
        .update(cx, |_, window, _| window.remove_window())
        .expect("closed");
    cx.run_until_parked();
}

#[cfg(not(target_os = "macos"))]
fn keep(reopened: Rc<Cell<usize>>, cx: &mut TestAppContext) -> anyhow::Result<()> {
    cx.update(|cx| {
        super::keep(
            APP,
            PNG,
            "envelope",
            move |window, cx| {
                reopened.set(reopened.get() + 1);
                root(window, cx)
            },
            cx,
        )
    })
}

/// Without a tray, gpui quits when the last window goes.
#[gpui::test]
async fn an_unkept_app_quits_with_its_window(cx: &mut TestAppContext) {
    installed(cx);
    let first = open(cx).await;
    assert!(
        cx.update(|cx| super::closed(first.window_id(), cx)),
        "with no tray, closing quits"
    );
    close(first, cx);
    assert_eq!(
        cx.quit_requests(),
        usize::from(cfg!(not(target_os = "macos")))
    );
}

// AppKit's status item needs the main thread.
#[cfg(not(target_os = "macos"))]
#[gpui::test]
async fn a_kept_app_closes_to_the_tray_and_opens_again(cx: &mut TestAppContext) {
    installed(cx);
    let Some(_host) = host::serve() else {
        return eprintln!("SKIP: no tray host");
    };
    let first = open(cx).await;
    let reopened = Rc::new(Cell::new(0));
    keep(reopened.clone(), cx).expect("the tray shows");
    close(first, cx);
    assert_eq!(cx.quit_requests(), 0, "the tray keeps gpui from quitting");
    assert!(
        !cx.update(|cx| super::closed(first.window_id(), cx)),
        "the tray keeps the app"
    );
    assert!(cx.update(|cx| cx.windows().is_empty()));
    // The tray's first item, twice in one turn.
    cx.update(|cx| {
        super::picked(0, cx);
        super::picked(0, cx);
    });
    cx.run_until_parked();
    let again = cx.update(|cx| cx.windows());
    assert_eq!((again.len(), reopened.get()), (1, 1), "one window opens");
    assert_ne!(again[0].window_id(), first.window_id());
    cx.update(|cx| super::picked(0, cx));
    cx.run_until_parked();
    assert_eq!(
        (cx.update(|cx| cx.windows().len()), reopened.get()),
        (1, 1),
        "an open window is only raised"
    );
    // A pick while the first window opens waits for it.
    cx.update(|cx| super::closed(again[0].window_id(), cx));
    close(again[0], cx);
    cx.update(|cx| {
        drop(crate::run::main_window(
            APP,
            crate::run::Smoke::Off,
            false,
            |_, window, cx| root(window, cx),
            |_, _| {},
            cx,
        ));
        super::picked(0, cx);
    });
    cx.run_until_parked();
    assert_eq!(
        (cx.update(|cx| cx.windows().len()), reopened.get()),
        (1, 1),
        "the opening window is the one shown"
    );
}

// AppKit's status item needs the main thread.
#[cfg(not(target_os = "macos"))]
#[gpui::test]
async fn a_login_window_removed_as_it_opens_keeps_the_tray(cx: &mut TestAppContext) {
    installed(cx);
    let Some(_host) = host::serve() else {
        return eprintln!("SKIP: no tray host");
    };
    cx.update(crate::draining::quit_with_last_window);
    let reopened = Rc::new(Cell::new(0));
    keep(reopened.clone(), cx).expect("the tray shows");
    cx.update(|cx| {
        crate::run::main_window(
            APP,
            crate::run::Smoke::Off,
            true,
            |_, window, cx| root(window, cx),
            |opened, cx| {
                if let Ok(main) = opened {
                    main.update(cx, |_, window, _| window.remove_window())
                        .expect("the login window closes");
                }
            },
            cx,
        )
    })
    .await
    .expect("a window");
    cx.run_until_parked();
    assert!(
        cx.update(|cx| cx.windows().is_empty()),
        "the login window leaves no window"
    );
    assert_eq!(cx.quit_requests(), 0, "the tray keeps the app");
    let shown = cx.update(super::show_main).await;
    assert!(shown.is_some(), "the tray opens the window again");
    assert_eq!(reopened.get(), 1, "the main window is built again");
}

/// No tray host: the app closes as any other.
#[cfg(target_os = "linux")]
#[gpui::test]
async fn without_a_tray_host_closing_quits(cx: &mut TestAppContext) {
    installed(cx);
    let Some(_bus) = host::bus() else {
        return eprintln!("SKIP: no dbus-daemon");
    };
    let first = open(cx).await;
    let refused = keep(Rc::new(Cell::new(0)), cx).expect_err("no host, no tray");
    assert!(
        format!("{refused:#}").contains("no tray host"),
        "{refused:#}"
    );
    assert!(cx.update(|cx| super::closed(first.window_id(), cx)));
    close(first, cx);
    assert_eq!(cx.quit_requests(), 1);
}

/// A private session bus and a stand-in tray host.
#[cfg(target_os = "linux")]
mod host;

#[cfg(windows)]
mod host {
    /// The taskbar's notification area; desktopless logons lack it.
    pub fn serve() -> Option<()> {
        use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;
        let class: Vec<u16> = "Shell_TrayWnd\0".encode_utf16().collect();
        let tray = unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) };
        (!tray.is_null()).then_some(())
    }
}

/// Steps until a window is made, before its opener resumes.
fn until_made(cx: &mut TestAppContext, before: usize) -> AnyWindowHandle {
    while cx.update(|cx| cx.windows().len()) == before {
        assert!(cx.executor().tick(), "no window was made");
    }
    *cx.update(|cx| cx.windows()).last().expect("a window")
}

#[gpui::test]
async fn a_main_window_closed_as_it_opens_is_never_taken(cx: &mut TestAppContext) {
    installed(cx);
    cx.update(crate::draining::quit_with_last_window);
    let opening = cx.update(|cx| {
        crate::run::main_window(
            APP,
            crate::run::Smoke::Off,
            false,
            |_, window, cx| root(window, cx),
            |_, _| {},
            cx,
        )
    });
    let made = until_made(cx, 0);
    close(made, cx);
    assert!(opening.await.is_err(), "a closed window is no main window");
    assert_eq!(cx.update(|cx| super::main(cx)), None, "none is kept");
    let shown = cx.update(super::show_main).await;
    assert_eq!(shown, None, "a hand-over finds no window");
    assert_eq!(cx.quit_requests(), 1, "the app quits");
}
