//! Linux: an XDG autostart entry in the user's config.

use std::{io, path::PathBuf};

use crate::AppId;

fn file(app: AppId) -> io::Result<PathBuf> {
    let config = match crate::env::value("XDG_CONFIG_HOME").filter(|dir| !dir.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(
            crate::env::value("HOME").ok_or_else(|| io::Error::other("there is no HOME"))?,
        )
        .join(".config"),
    };
    Ok(config
        .join("autostart")
        .join(format!("{}.desktop", app.slug())))
}

pub(super) fn read(app: AppId) -> io::Result<bool> {
    match std::fs::read_to_string(file(app)?) {
        Ok(text) => Ok(super::desktop_on(&text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

pub(super) fn write(app: AppId, command: &[String]) -> io::Result<()> {
    let file = file(app)?;
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(&file, super::desktop(app.name(), command)?)
}

pub(super) fn remove(app: AppId) -> io::Result<()> {
    super::absent_is_fine(std::fs::remove_file(file(app)?))
}
