//! Tells why an app ended without graphics (#305).

use std::{collections::HashMap, panic::PanicHookInfo, process::Command, sync::mpsc};

use anyhow::Context as _;
use zbus::zvariant::Value;

use crate::{AppId, logging};

/// GPUI ends the app from this file alone.
const SOURCE: &str = "gpu_recovery.rs";
/// The process ends five seconds after the panic.
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(2);

/// Whether `info` is GPUI giving up on lost graphics.
pub(crate) fn is(info: &PanicHookInfo) -> bool {
    info.location()
        .is_some_and(|at| at.file().ends_with(SOURCE))
}

/// Tells the user, waiting briefly for the desktop.
pub(crate) fn tell(app: AppId) {
    let (told, heard) = mpsc::channel();
    std::thread::spawn(move || told.send(shown(app)));
    match heard.recv_timeout(PATIENCE) {
        Ok(Ok(())) => {}
        Ok(Err(error)) => eprintln!("{}: nothing showed why: {error:#}", app.name()),
        Err(error) => eprintln!("{}: the desktop did not answer: {error}", app.name()),
    }
}

fn shown(app: AppId) -> anyhow::Result<()> {
    let text = message(app);
    eprintln!("{text}");
    if std::env::var_os("ELY_NO_DIALOG").is_some() {
        return Ok(());
    }
    let Err(unnotified) = futures::executor::block_on(notify(app, &text)) else {
        return Ok(());
    };
    eprintln!("{}: no notification: {unnotified:#}", app.name());
    // These outlive this process.
    let boxes: [(&str, &[&str]); 2] = [
        (
            "zenity",
            &[
                "--error",
                "--no-markup",
                "--title",
                app.name(),
                "--text",
                &text,
            ],
        ),
        ("kdialog", &["--title", app.name(), "--error", &text]),
    ];
    for (program, args) in boxes {
        if Command::new(program).args(args).spawn().is_ok() {
            return Ok(());
        }
    }
    Err(unnotified.context("neither zenity nor kdialog starts"))
}

/// The notification stays with the desktop until dismissed.
async fn notify(app: AppId, text: &str) -> anyhow::Result<()> {
    const NAME: &str = "org.freedesktop.Notifications";
    let bus = zbus::Connection::session()
        .await
        .context("no session bus")?;
    let hints = HashMap::from([
        ("urgency", Value::from(2u8)),
        ("desktop-entry", Value::from(app.slug())),
    ]);
    let none: Vec<&str> = Vec::new();
    let body = (
        app.name(),
        0u32,
        app.slug(),
        app.name(),
        text,
        none,
        hints,
        0i32,
    );
    bus.call_method(
        Some(NAME),
        "/org/freedesktop/Notifications",
        Some(NAME),
        "Notify",
        &body,
    )
    .await?;
    Ok(())
}

fn message(app: AppId) -> String {
    let name = app.name();
    let log = logging::path().map_or_else(String::new, |path| {
        format!("\n\n日志 / Log: {}", path.display())
    });
    format!(
        "显卡停止响应，{name} 无法恢复显示，已关闭。\n\
         Graphics stopped responding, so {name} could not restore the display and closed.\n\n\
         重新打开时，如有已自动保存的恢复副本将会找回；未保存的改动可能丢失。\n\
         When you reopen it, any auto-saved recovery copy will be restored; unsaved changes may be lost.{log}"
    )
}
