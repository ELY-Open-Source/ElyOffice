//! Starting an app at login.

use std::io;

#[cfg(any(target_os = "linux", windows, test))]
use std::process::Command;

use crate::AppId;

/// The argument a login start passes.
pub const FLAG: &str = "--autostart";

/// Registers `app` at login, or removes it.
pub fn set(app: AppId, on: bool) -> io::Result<()> {
    platform::set(app, on)
}

/// What a login start runs.
#[cfg(any(target_os = "linux", windows, test))]
fn login_command(app: AppId) -> io::Result<Command> {
    let exe = std::env::current_exe()?;
    let mut command = crate::apps::starter(app, &exe);
    command.arg(FLAG);
    Ok(command)
}

/// The `Exec` value of a desktop entry for `command`.
#[cfg(any(target_os = "linux", test))]
fn desktop_exec(command: &Command) -> String {
    std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(desktop_quote)
        .collect::<Vec<_>>()
        .join(" ")
}

/// One `Exec` argument, quoted as the desktop entry spec requires.
#[cfg(any(target_os = "linux", test))]
fn desktop_quote(arg: &std::ffi::OsStr) -> String {
    let mut quoted = String::from("\"");
    for ch in arg.to_string_lossy().chars() {
        match ch {
            '"' | '`' | '$' | '\\' => {
                quoted.push('\\');
                quoted.push(ch);
            }
            '%' => quoted.push_str("%%"),
            _ => quoted.push(ch),
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as platform;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as platform;

#[cfg(any(target_os = "linux", test))]
mod linux;
#[cfg(target_os = "linux")]
use linux as platform;

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
fn platform(_: AppId, _: bool) -> io::Result<()> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::{FLAG, desktop_exec};

    #[test]
    fn the_exec_line_quotes_spaces_dollars_and_percent_signs() {
        let mut command = Command::new("/tmp/Ely Office $HOME/ely-mail");
        command.arg(FLAG);
        assert_eq!(
            desktop_exec(&command),
            "\"/tmp/Ely Office \\$HOME/ely-mail\" \"--autostart\""
        );
        let mut command = Command::new("/tmp/a%20b`c\\d\"e");
        command.arg("--x");
        assert_eq!(
            desktop_exec(&command),
            "\"/tmp/a%%20b\\`c\\\\d\\\"e\" \"--x\""
        );
    }

    #[test]
    fn a_login_flag_is_not_a_file() {
        assert_eq!(FLAG, "--autostart");
    }
}
