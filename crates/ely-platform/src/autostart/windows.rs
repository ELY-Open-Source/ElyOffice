//! The `Run` value HKCU holds.

use std::{
    ffi::{OsStr, OsString},
    io,
    os::windows::ffi::OsStrExt,
};

use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
    System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegDeleteKeyValueW, RegSetKeyValueW},
};

use crate::AppId;

/// The key login values live under.
const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

pub(super) fn set(app: AppId, on: bool) -> io::Result<()> {
    let value = match on {
        true => Some(run_value(app)?),
        false => None,
    };
    set_at(RUN, app.name(), value.as_deref())
}

/// `app`'s value: its program quoted, then the login argument.
fn run_value(app: AppId) -> io::Result<OsString> {
    let command = super::login_command(app)?;
    let mut line = OsString::from("\"");
    line.push(command.get_program());
    line.push("\"");
    for arg in command.get_args() {
        line.push(" ");
        line.push(arg);
    }
    Ok(line)
}

/// Writes `value` as `name` under `key`; None removes it.
fn set_at(key: &str, name: &str, value: Option<&OsStr>) -> io::Result<()> {
    let (key, name) = (wide(OsStr::new(key)), wide(OsStr::new(name)));
    let code = match value {
        Some(value) => {
            let data = wide(value);
            // SAFETY: the wide strings are NUL-terminated for the call.
            unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    key.as_ptr(),
                    name.as_ptr(),
                    REG_SZ,
                    data.as_ptr().cast(),
                    (data.len() * size_of::<u16>()) as u32,
                )
            }
        }
        // SAFETY: as above.
        None => unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) },
    };
    match code {
        ERROR_SUCCESS => Ok(()),
        // Removing an absent value is done.
        ERROR_FILE_NOT_FOUND if value.is_none() => Ok(()),
        code => Err(io::Error::from_raw_os_error(code as i32)),
    }
}

fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use std::ptr;

    use windows_sys::Win32::System::Registry::{RRF_RT_REG_SZ, RegGetValueW};

    use super::*;

    fn read(key: &str, name: &str) -> Option<String> {
        let (key, name) = (wide(OsStr::new(key)), wide(OsStr::new(name)));
        let mut data = [0u16; 1024];
        let mut size = (data.len() * size_of::<u16>()) as u32;
        // SAFETY: `data` and `size` describe the buffer passed.
        let code = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                ptr::null_mut(),
                data.as_mut_ptr().cast(),
                &mut size,
            )
        };
        if code != ERROR_SUCCESS {
            return None;
        }
        let end = data
            .iter()
            .position(|unit| *unit == 0)
            .unwrap_or(data.len());
        Some(String::from_utf16_lossy(&data[..end]))
    }

    #[test]
    fn a_run_value_is_written_and_removed() {
        let name = format!("ElyOffice test {}", std::process::id());
        let text = OsStr::new("\"C:\\Program Files\\Ely Office\\ely-mail.exe\" --autostart");
        set_at(RUN, &name, Some(text)).expect("written");
        assert_eq!(
            read(RUN, &name),
            Some(text.to_string_lossy().into_owned()),
            "the value reads back"
        );
        set_at(RUN, &name, None).expect("removed");
        assert_eq!(read(RUN, &name), None, "the value is gone");
        set_at(RUN, &name, None).expect("removing twice is fine");
    }

    #[test]
    fn the_value_quotes_the_program_and_names_the_login_flag() {
        let value = run_value(AppId::Mail).expect("the login command");
        let value = value.to_string_lossy();
        assert!(value.starts_with('"'), "{value}");
        assert!(value.ends_with("--autostart"), "{value}");
        assert!(value.contains("\" "), "{value}");
    }
}
