//! Starting an app at login; the system's entry records it.

use std::io;

use crate::AppId;

/// The launch argument: no window, the tray only.
pub const TRAY: &str = "--tray";

/// Whether `app` starts at login.
pub fn enabled(app: AppId) -> io::Result<bool> {
    place::read(app)
}

/// Starts `app` at the next login, or stops.
pub fn set(app: AppId, on: bool) -> io::Result<()> {
    let written = match on {
        true => place::write(app, &command(app)?),
        false => place::remove(app),
    };
    match &written {
        Ok(()) => log::info!("login: {} starts at login: {on}", app.name()),
        Err(error) => log::warn!("login: {} not changed: {error}", app.name()),
    }
    written
}

/// The program and its arguments; text, as the entries are.
fn command(app: AppId) -> io::Result<Vec<String>> {
    let text = |path: std::path::PathBuf| {
        path.into_os_string()
            .into_string()
            .map_err(|path| io::Error::other(format!("the program's path is not text: {path:?}")))
    };
    // Inside the AppImage the program's path dies with the mount.
    if let Ok(Some(crate::install::Installed::AppImage { image, slug })) =
        crate::install::running(app.slug())
    {
        return Ok(vec![text(image)?, slug, TRAY.to_owned()]);
    }
    Ok(vec![text(std::env::current_exe()?)?, TRAY.to_owned()])
}

/// Tests keep a file under the test root.
#[cfg(any(test, feature = "test-support"))]
mod place {
    use std::{io, path::PathBuf};

    use crate::AppId;

    fn file(app: AppId) -> PathBuf {
        crate::test_root().join(format!("login-{}", app.slug()))
    }

    pub(super) fn read(app: AppId) -> io::Result<bool> {
        Ok(file(app).is_file())
    }

    pub(super) fn write(app: AppId, command: &[String]) -> io::Result<()> {
        std::fs::write(file(app), command.join("\n"))
    }

    pub(super) fn remove(app: AppId) -> io::Result<()> {
        super::absent_is_fine(std::fs::remove_file(file(app)))
    }
}

#[cfg(all(windows, not(any(test, feature = "test-support"))))]
#[path = "login_start/windows.rs"]
mod place;

#[cfg(all(target_os = "macos", not(any(test, feature = "test-support"))))]
#[path = "login_start/macos.rs"]
mod place;

#[cfg(all(target_os = "linux", not(any(test, feature = "test-support"))))]
#[path = "login_start/linux.rs"]
mod place;

/// Removing what is not there succeeds.
#[cfg_attr(all(windows, not(feature = "test-support")), allow(dead_code))]
fn absent_is_fine(removed: io::Result<()>) -> io::Result<()> {
    match removed {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// A LaunchAgent that starts `command` at login.
#[cfg_attr(
    any(not(target_os = "macos"), feature = "test-support"),
    allow(dead_code)
)]
pub(crate) fn plist(label: &str, command: &[String]) -> String {
    let escape = |text: &str| {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let arguments: String = (command.iter())
        .map(|argument| format!("<string>{}</string>", escape(argument)))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n\
         \x20 <key>Label</key><string>{}</string>\n\
         \x20 <key>ProgramArguments</key><array>{arguments}</array>\n\
         \x20 <key>RunAtLoad</key><true/>\n\
         \x20 <key>LimitLoadToSessionType</key><string>Aqua</string>\n\
         \x20 <key>ProcessType</key><string>Interactive</string>\n\
         </dict>\n</plist>\n",
        escape(label)
    )
}

/// An XDG autostart entry for `command` (Desktop Entry spec 1.5).
#[cfg_attr(
    any(not(target_os = "linux"), feature = "test-support"),
    allow(dead_code)
)]
pub(crate) fn desktop(name: &str, command: &[String]) -> io::Result<String> {
    // A line break would end the Exec line early.
    if let Some(bad) = (command.iter()).find(|argument| argument.chars().any(char::is_control)) {
        return Err(io::Error::other(format!(
            "an autostart entry cannot hold {bad:?}"
        )));
    }
    // GLib looks the program up before %% becomes %.
    let quoted: Vec<String> = (["/usr/bin/env".to_owned()].iter().chain(command))
        .map(|argument| {
            let mut out = String::from("\"");
            for ch in argument.chars() {
                match ch {
                    // Exec's quoting, then the string's escapes.
                    '\\' => out.push_str(r"\\\\"),
                    '"' | '`' | '$' => out.push_str(&format!(r"\\{ch}")),
                    '%' => out.push_str("%%"),
                    ch => out.push(ch),
                }
            }
            out.push('"');
            out
        })
        .collect();
    Ok(format!(
        "[Desktop Entry]\nType=Application\nName={name}\nExec={}\nX-GNOME-Autostart-enabled=true\n",
        quoted.join(" ")
    ))
}

/// An autostart entry is on unless hidden or turned off.
#[cfg_attr(
    any(not(target_os = "linux"), feature = "test-support"),
    allow(dead_code)
)]
pub(crate) fn desktop_on(text: &str) -> bool {
    let mut ours = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            ours = line == "[Desktop Entry]";
            continue;
        }
        let Some((key, value)) = line.split_once('=').filter(|_| ours) else {
            continue;
        };
        match (key.trim(), value.trim()) {
            ("Hidden", "true") | ("X-GNOME-Autostart-enabled", "false") => return false,
            _ => {}
        }
    }
    true
}

/// A Run value: the program quoted, then its arguments.
#[cfg_attr(any(not(windows), feature = "test-support"), allow(dead_code))]
pub(crate) fn run_line(command: &[String]) -> String {
    let mut parts = command.iter();
    let program = parts
        .next()
        .map_or(String::new(), |program| format!("\"{program}\""));
    std::iter::once(program)
        .chain(parts.cloned())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::{desktop, desktop_on, plist, run_line};
    use crate::AppId;

    fn command(program: &str) -> Vec<String> {
        vec![program.to_owned(), super::TRAY.to_owned()]
    }

    #[test]
    fn each_entry_quotes_the_program_as_its_system_reads_it() {
        assert_eq!(
            run_line(&command(
                r"C:\Program Files\Ely Office\ElyMail\ely-mail.exe"
            )),
            r#""C:\Program Files\Ely Office\ElyMail\ely-mail.exe" --tray"#
        );
        let text = plist(
            "ely.zacharyzhang.office.mail.login",
            &command("/Applications/A&B.app/ElyMail"),
        );
        assert!(text.contains("<array><string>/Applications/A&amp;B.app/ElyMail</string><string>--tray</string></array>"));
        let text = desktop("ElyMail", &command(r#"/home/a/My "$x" 100%\b/ely-mail"#)).unwrap();
        assert!(
            text.contains(
                r#"Exec="/usr/bin/env" "/home/a/My \\"\\$x\\" 100%%\\\\b/ely-mail" "--tray""#
            ),
            "{text}"
        );
        assert!(desktop("ElyMail", &command("/home/a/b\nc/ely-mail")).is_err());
    }

    #[test]
    fn an_autostart_entry_hidden_or_turned_off_is_off() {
        let on = desktop("ElyMail", &command("/usr/bin/ely-mail")).unwrap();
        assert!(desktop_on(&on));
        assert!(!desktop_on(&format!("{on}Hidden = true\n")));
        assert!(!desktop_on(&on.replace("enabled=true", "enabled= false")));
        let other = format!("{on}[Desktop Action quiet]\nHidden=true\n");
        assert!(desktop_on(&other), "another group's key is not ours");
    }

    #[test]
    fn the_switch_writes_and_removes_the_entry() {
        let _root = crate::test_root();
        let app = AppId::Mail;
        super::set(app, false).unwrap();
        assert!(!super::enabled(app).unwrap());
        super::set(app, true).unwrap();
        assert!(super::enabled(app).unwrap());
        super::set(app, false).unwrap();
        assert!(
            !super::enabled(app).unwrap(),
            "removed, and removing again is fine"
        );
        super::set(app, false).unwrap();
    }
}
