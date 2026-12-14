//! macOS: a LaunchAgent in the user's library.

use std::{io, path::PathBuf};

use crate::AppId;

fn label(app: AppId) -> String {
    format!("{}.login", app.bundle_id())
}

fn file(app: AppId) -> io::Result<PathBuf> {
    let home = crate::env::value("HOME").ok_or_else(|| io::Error::other("there is no HOME"))?;
    let agents = PathBuf::from(home).join("Library").join("LaunchAgents");
    Ok(agents.join(format!("{}.plist", label(app))))
}

pub(super) fn read(app: AppId) -> io::Result<bool> {
    match std::fs::metadata(file(app)?) {
        Ok(meta) => Ok(meta.is_file()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Read at the next login; launchd is not asked now.
pub(super) fn write(app: AppId, command: &[String]) -> io::Result<()> {
    let file = file(app)?;
    if let Some(agents) = file.parent() {
        std::fs::create_dir_all(agents)?;
    }
    std::fs::write(&file, super::plist(&label(app), command))
}

pub(super) fn remove(app: AppId) -> io::Result<()> {
    super::absent_is_fine(std::fs::remove_file(file(app)?))
}
