//! A crashed worker's native stack, read from its profile.

use std::{io, path::Path};

use crate::ipc;

/// The stack a crashed worker left in `profile`, then gone.
pub(super) fn native_stack(profile: &Path) -> io::Result<Vec<String>> {
    let path = profile.join(ipc::NATIVE_STACK);
    let text = match std::fs::read(&path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    // A later worker's failure must not show this one.
    std::fs::remove_file(&path)?;
    Ok(text.lines().map(str::to_string).collect())
}
