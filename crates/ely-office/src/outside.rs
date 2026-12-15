//! Links to files on this computer: asked first, never programs.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::io;
use std::path::{Component, Path, PathBuf};

/// Why a file link stays shut.
#[derive(Debug, PartialEq, Eq)]
pub enum Shut {
    /// The address does not parse, or names nothing plainly.
    Malformed,
    /// Another computer or a network share.
    Elsewhere,
    /// Not on this computer, by its name.
    Missing(String),
    /// There, but not readable, by its name.
    Unreadable(String),
    /// A program, script or shortcut.
    Program,
}

impl Shut {
    /// The notice key and its name, if any.
    pub fn notice(&self) -> (&'static str, Option<&str>) {
        match self {
            Shut::Malformed => ("office.link.malformed", None),
            Shut::Elsewhere => ("office.link.elsewhere", None),
            Shut::Missing(name) => ("office.link.missing", Some(name)),
            Shut::Unreadable(name) => ("office.link.unreadable", Some(name)),
            Shut::Program => ("office.link.program", None),
        }
    }
}

/// Endings that run something when the system opens them.
const PROGRAMS: &[&str] = &[
    // Windows
    "exe",
    "com",
    "bat",
    "cmd",
    "msi",
    "msp",
    "mst",
    "msc",
    "ps1",
    "psm1",
    "psd1",
    "ps1xml",
    "psc1",
    "vb",
    "vbs",
    "vbe",
    "vba",
    "js",
    "jse",
    "wsf",
    "wsh",
    "ws",
    "wsc",
    "wsb",
    "sct",
    "hta",
    "scr",
    "pif",
    "cpl",
    "lnk",
    "url",
    "reg",
    "inf",
    "jar",
    "jnlp",
    "appx",
    "appxbundle",
    "msix",
    "msixbundle",
    "appinstaller",
    "appref-ms",
    "application",
    "gadget",
    "settingcontent-ms",
    "library-ms",
    "search-ms",
    "searchconnector-ms",
    "scf",
    "shs",
    "shb",
    "xbap",
    "chm",
    "dll",
    "sys",
    "ocx",
    "drv",
    "diagcab",
    "mof",
    "job",
    "iso",
    "img",
    "vhd",
    "vhdx",
    "ppkg",
    "rdp",
    "theme",
    "themepack",
    "deskthemepack",
    "xll",
    "py",
    "pyw",
    "pyc",
    "pyo",
    "pyz",
    "pyzw",
    "pl",
    "rb",
    "php",
    // macOS
    "app",
    "command",
    "tool",
    "terminal",
    "pkg",
    "mpkg",
    "dmg",
    "workflow",
    "action",
    "scpt",
    "scptd",
    "applescript",
    "osax",
    "prefpane",
    "kext",
    "plugin",
    "webloc",
    "inetloc",
    "fileloc",
    // Linux
    "sh",
    "bash",
    "zsh",
    "csh",
    "ksh",
    "fish",
    "desktop",
    "appimage",
    "run",
    "bin",
    "deb",
    "rpm",
    "snap",
    "flatpak",
    "flatpakref",
    "elf",
    "out",
];

/// Links followed in one path, as the systems allow.
const HOPS: usize = 40;

/// A file link's real path, or why not; reads disk.
pub fn file_link(link: &str) -> Option<Result<PathBuf, Shut>> {
    let scheme = link.get(..5)?;
    scheme
        .eq_ignore_ascii_case("file:")
        .then(|| local(&link[5..], link))
}

fn local(rest: &str, link: &str) -> Result<PathBuf, Shut> {
    if shared(rest) {
        return Err(Shut::Elsewhere);
    }
    let url = url::Url::parse(link).map_err(|_| Shut::Malformed)?;
    // Asking a share for a file already reaches it.
    let host = url.host_str().unwrap_or_default();
    if !host.is_empty() && !host.eq_ignore_ascii_case("localhost") {
        return Err(Shut::Elsewhere);
    }
    // A bare drive is no absolute path.
    if cfg!(windows) && url.path_segments().is_none_or(|parts| parts.count() < 2) {
        return Err(Shut::Malformed);
    }
    let path = url.to_file_path().map_err(|()| Shut::Elsewhere)?;
    if !here(&path) {
        return Err(Shut::Elsewhere);
    }
    if !plain(&path) {
        return Err(Shut::Malformed);
    }
    if program(&path) {
        return Err(Shut::Program);
    }
    let real = resolve(&path)?;
    if !plain(&real) {
        return Err(Shut::Malformed);
    }
    if program(&real) {
        return Err(Shut::Program);
    }
    let meta = std::fs::metadata(&real).map_err(|error| failed(error, &real))?;
    if real.extension().is_none() && runs(&meta) {
        return Err(Shut::Program);
    }
    Ok(real)
}

/// A program by its ending, or as Windows judges it.
fn program(path: &Path) -> bool {
    let ending = path
        .extension()
        .map(|it| it.to_string_lossy().to_lowercase());
    ending
        .as_deref()
        .is_some_and(|ending| PROGRAMS.contains(&ending))
        || ely_platform::apps::runs_code(path)
}

/// The notice for a read that failed.
fn failed(error: io::Error, path: &Path) -> Shut {
    let name = crate::files::file_name(path).to_string();
    log::info!("office: a linked file is unreadable: {:?}", error.kind());
    match error.kind() {
        io::ErrorKind::NotFound => Shut::Missing(name),
        _ => Shut::Unreadable(name),
    }
}

/// One step of a path still to walk.
enum Step {
    Start(PathBuf),
    Up,
    Name(OsString),
    /// A trailing separator: what came before is a folder.
    Folder,
}

fn steps(path: &Path) -> Vec<Step> {
    let mut start = PathBuf::new();
    let mut steps = Vec::new();
    for part in path.components() {
        match part {
            Component::Prefix(_) | Component::RootDir => start.push(part),
            Component::CurDir => {}
            Component::ParentDir => steps.push(Step::Up),
            Component::Normal(name) => steps.push(Step::Name(name.to_owned())),
        }
    }
    if !start.as_os_str().is_empty() {
        steps.insert(0, Step::Start(start));
    }
    let text = path.as_os_str().to_string_lossy();
    // Components drop trailing `/` and `/.`; both want folders.
    let ends = |tail: &str| {
        text.ends_with(&format!("/{tail}"))
            || (cfg!(windows) && text.ends_with(&format!("\\{tail}")))
    };
    if ends("") || ends(".") {
        steps.push(Step::Folder);
    }
    steps
}

/// Walks steps unfollowed, then follows links; shares stop it.
fn resolve(path: &Path) -> Result<PathBuf, Shut> {
    // A step past a non-folder fails, as the system's does.
    let not_found = || failed(io::ErrorKind::NotFound.into(), path);
    let mut done = PathBuf::new();
    let mut folder = false;
    let mut todo: VecDeque<Step> = steps(path).into();
    let mut hops = 0;
    while let Some(step) = todo.pop_front() {
        if !matches!(step, Step::Start(_)) && !done.as_os_str().is_empty() && !folder {
            return Err(not_found());
        }
        let name = match step {
            Step::Start(start) => {
                (done, folder) = (start, true);
                continue;
            }
            Step::Up => {
                done.pop();
                continue;
            }
            Step::Folder => continue,
            Step::Name(name) => name,
        };
        let next = done.join(&name);
        let meta = std::fs::symlink_metadata(&next).map_err(|error| failed(error, path))?;
        if !meta.file_type().is_symlink() {
            (done, folder) = (next, meta.is_dir());
            continue;
        }
        hops += 1;
        if hops > HOPS {
            return Err(Shut::Malformed);
        }
        let target = std::fs::read_link(&next).map_err(|error| failed(error, path))?;
        // Judged before the system ever sees the name.
        if target.has_root() && !here(&target) {
            return Err(Shut::Elsewhere);
        }
        if !plain(&target) {
            return Err(Shut::Malformed);
        }
        let mut ahead: VecDeque<Step> = steps(&target).into();
        ahead.extend(todo.drain(..));
        todo = ahead;
    }
    Ok(done)
}

/// A share by its address alone, before parsing folds slashes.
fn shared(rest: &str) -> bool {
    let slash = |c: char| matches!(c, '/' | '\\');
    let lead = rest.chars().take_while(|c| slash(*c)).count();
    if lead >= 4 {
        return true;
    }
    if lead != 2 {
        return false;
    }
    // `//host//share`: the path itself starts as a share.
    let after = &rest[2..];
    let host = after.find(slash).unwrap_or(after.len());
    after[host..].chars().take_while(|c| slash(*c)).count() >= 2
}

/// A local disk path: no share, no network drive.
#[cfg(windows)]
fn here(path: &Path) -> bool {
    use std::path::Prefix;
    use windows_sys::Win32::{
        Storage::FileSystem::GetDriveTypeW, System::WindowsProgramming::DRIVE_REMOTE,
    };
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return false;
    };
    let drive = match prefix.kind() {
        Prefix::Disk(drive) | Prefix::VerbatimDisk(drive) => drive,
        _ => return false,
    };
    // Reads the drive table: no share is reached.
    let root: Vec<u16> = format!("{}:\\", drive as char)
        .encode_utf16()
        .chain([0])
        .collect();
    unsafe { GetDriveTypeW(root.as_ptr()) != DRIVE_REMOTE }
}

#[cfg(not(windows))]
fn here(path: &Path) -> bool {
    // Two slashes name a share to some systems.
    path.is_absolute() && !path.to_string_lossy().starts_with("//")
}

/// No name Windows reads otherwise: trailing dots, streams, devices.
#[cfg(windows)]
fn plain(path: &Path) -> bool {
    const DEVICES: &[&str] = &["con", "prn", "aux", "nul", "conin$", "conout$", "clock$"];
    path.components().all(|part| {
        let Component::Normal(name) = part else {
            return true;
        };
        let name = name.to_string_lossy().to_lowercase();
        let base = name.split('.').next().unwrap_or_default().trim_end();
        let numbered = |kind: &str| {
            base.strip_prefix(kind).is_some_and(|rest| {
                rest.chars().count() == 1
                    && rest
                        .chars()
                        .all(|c| c.is_ascii_digit() || "¹²³".contains(c))
            })
        };
        !(name.ends_with('.')
            || name.ends_with(' ')
            || name.contains(':')
            || DEVICES.contains(&base)
            || numbered("com")
            || numbered("lpt"))
    })
}

#[cfg(not(windows))]
fn plain(_: &Path) -> bool {
    true
}

/// An executable file: opening it may run it.
#[cfg(unix)]
fn runs(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.is_file() && meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn runs(_: &std::fs::Metadata) -> bool {
    false
}

mod ask;
pub use ask::is_file_link;
pub(crate) use ask::{follow, open};

#[cfg(test)]
mod tests;
