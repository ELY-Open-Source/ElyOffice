//! Tells why an app ended without graphics (#305).

use std::{
    collections::HashMap,
    panic::PanicHookInfo,
    path::Path,
    process::{Command, Stdio},
    sync::mpsc,
};

use anyhow::Context as _;
use zbus::zvariant::Value;

use crate::{AppId, logging};

/// As GPUI's `end` has them; its tests hold both.
const SOURCE: &str = "gpu_recovery.rs";
const CAUSE: &str = "the GPU was lost";
/// The process ends five seconds after the panic.
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(1);

/// Whether `info` is GPUI giving up on lost graphics.
pub(crate) fn is(info: &PanicHookInfo) -> bool {
    let file = info.location().map(|at| Path::new(at.file()).file_name());
    file == Some(Some(SOURCE.as_ref()))
        && info
            .payload_as_str()
            .is_some_and(|why| why.starts_with(CAUSE))
}

/// Tells the user; never writes to stderr, which may block.
pub(crate) fn tell(app: AppId) -> anyhow::Result<()> {
    if std::env::var_os("ELY_NO_DIALOG").is_some() {
        return Ok(());
    }
    // GNOME may drop a notification once its sender ends.
    let Err(unopened) = dialog(app) else {
        return Ok(());
    };
    let (says, said) = mpsc::channel();
    std::thread::Builder::new()
        .spawn(move || says.send(futures::executor::block_on(notify(app))))
        .map_err(anyhow::Error::from)
        .and_then(|_| said.recv_timeout(PATIENCE).context("no answer to Notify")?)
        .with_context(|| format!("{unopened:#}"))
}

/// A dialog in a process that outlives this one.
fn dialog(app: AppId) -> anyhow::Result<()> {
    let log = logging::path().map_or_else(String::new, |path| {
        format!("\n\n日志 / Log: {}", path.display())
    });
    let text = format!("{}{log}", message(app));
    let name = app.name();
    let zenity = ["--error", "--no-markup", "--title", name, "--text", &text];
    let kdialog = ["--title", name, "--error", &text];
    let open = |program: &str, args: &[&str]| {
        Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    };
    open("zenity", &zenity)
        .or_else(|_| open("kdialog", &kdialog))
        .map(drop)
        .context("neither zenity nor kdialog starts")
}

/// The notification stays with the desktop until dismissed.
async fn notify(app: AppId) -> anyhow::Result<()> {
    const NAME: &str = "org.freedesktop.Notifications";
    let bus = zbus::Connection::session()
        .await
        .context("no session bus")?;
    let hints = HashMap::from([("urgency", Value::from(2u8))]);
    let none: Vec<&str> = Vec::new();
    let body = (
        app.name(),
        0u32,
        app.slug(),
        summary(app),
        // Some desktops read markup here, so no paths.
        message(app),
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

/// Some desktops show no more than this.
fn summary(app: AppId) -> String {
    let name = app.name();
    format!("{name} 已关闭：显卡停止响应 / {name} closed: graphics stopped responding")
}

fn message(app: AppId) -> String {
    let name = app.name();
    format!(
        "显卡停止响应，{name} 无法恢复显示，已关闭。\n\
         Graphics stopped responding, so {name} could not restore the display and closed.\n\n\
         重新打开时，如有已自动保存的恢复副本将会找回；未保存的改动可能丢失。\n\
         When you reopen it, any auto-saved recovery copy will be restored; unsaved changes may be lost."
    )
}
