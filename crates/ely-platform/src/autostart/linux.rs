//! XDG autostart.

use std::{fs, io, path::Path};

use crate::AppId;

#[cfg(target_os = "linux")]
pub(super) fn set(app: AppId, on: bool) -> io::Result<()> {
    set_in(&folder()?, app, on)
}

#[cfg(target_os = "linux")]
fn folder() -> io::Result<std::path::PathBuf> {
    use std::path::PathBuf;

    if let Some(configured) = std::env::var_os("XDG_CONFIG_HOME") {
        let configured = PathBuf::from(configured);
        if configured.is_absolute() {
            return Ok(configured.join("autostart"));
        }
    }
    let base = directories::BaseDirs::new().ok_or_else(|| io::Error::other("no home directory"))?;
    Ok(base.config_dir().join("autostart"))
}

/// Writes or removes `app`'s entry in `folder`.
fn set_in(folder: &Path, app: AppId, on: bool) -> io::Result<()> {
    let path = folder.join(format!("{}.desktop", app.slug()));
    if on {
        fs::create_dir_all(folder)?;
        let partial = path.with_extension("desktop.new");
        fs::write(&partial, entry(app)?)?;
        fs::rename(partial, path)
    } else {
        match fs::remove_file(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }
}

/// `app`'s desktop entry.
fn entry(app: AppId) -> io::Result<String> {
    let command = super::login_command(app)?;
    Ok(format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
        app.name(),
        super::desktop_exec(&command)
    ))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn an_entry_is_written_and_removed() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("ely-mail.desktop");
        set_in(dir.path(), AppId::Mail, true).expect("written");
        let text = fs::read_to_string(&path).expect("an entry");
        assert!(text.starts_with("[Desktop Entry]\n"), "{text}");
        assert!(text.contains("\nName=ElyMail\n"), "{text}");
        assert!(text.contains("\nExec=\""), "{text}");
        assert!(text.contains("\" \"--autostart\"\n"), "{text}");
        assert!(text.ends_with("X-GNOME-Autostart-enabled=true\n"), "{text}");
        set_in(dir.path(), AppId::Mail, false).expect("removed");
        assert!(!path.exists(), "the entry is gone");
        set_in(dir.path(), AppId::Mail, false).expect("removing twice is fine");
    }
}
