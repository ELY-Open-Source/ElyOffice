//! Windows: a value under the user's Run key.

use std::{ffi::OsStr, io, os::windows::ffi::OsStrExt, ptr};

use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
    System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
    },
};

use crate::AppId;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

fn wide(text: &str) -> Vec<u16> {
    OsStr::new(text).encode_wide().chain([0]).collect()
}

/// The setup removes the same name.
fn name(app: AppId) -> String {
    format!("Ely Office {}", app.name())
}

fn failed(what: &str, app: AppId, code: u32) -> io::Error {
    io::Error::other(format!(
        "HKCU\\{RUN}\\{}: {what}: {}",
        name(app),
        io::Error::from_raw_os_error(code as i32)
    ))
}

pub(super) fn read(app: AppId) -> io::Result<bool> {
    let (key, value) = (wide(RUN), wide(&name(app)));
    let mut size = 0u32;
    // SAFETY: strings end in 0; null asks the size.
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            ptr::null_mut(),
            &mut size,
        )
    };
    match code {
        ERROR_SUCCESS => Ok(true),
        ERROR_FILE_NOT_FOUND => Ok(false),
        code => Err(failed("unreadable", app, code)),
    }
}

pub(super) fn write(app: AppId, command: &[String]) -> io::Result<()> {
    let (key, value, data) = (wide(RUN), wide(&name(app)), wide(&super::run_line(command)));
    let bytes = u32::try_from(data.len() * 2).map_err(io::Error::other)?;
    // SAFETY: strings end in 0; `bytes` is the data's size.
    let code = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            REG_SZ,
            data.as_ptr().cast(),
            bytes,
        )
    };
    match code {
        ERROR_SUCCESS => Ok(()),
        code => Err(failed("not written", app, code)),
    }
}

pub(super) fn remove(app: AppId) -> io::Result<()> {
    let (key, value) = (wide(RUN), wide(&name(app)));
    // SAFETY: wide strings end in 0.
    let code = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr()) };
    match code {
        ERROR_SUCCESS | ERROR_FILE_NOT_FOUND => Ok(()),
        code => Err(failed("not removed", app, code)),
    }
}
