//! Held version file or program folder: an error, no crash.

use std::path::Path;

use super::*;
use crate::handshake::VERSION_FILE;

/// Links `from` into `to`, copying `copied` instead.
fn mirror(from: &Path, to: &Path, copied: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        if source == copied {
            std::fs::copy(&source, &target)?;
        } else if entry.file_type()?.is_dir() {
            mirror(&source, &target, copied)?;
        } else {
            link(&source, &target)?;
        }
    }
    Ok(())
}

/// A hard link; a copy where none can be made.
fn link(source: &Path, target: &Path) -> std::io::Result<()> {
    match std::fs::hard_link(source, target) {
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::CrossesDevices
                    | std::io::ErrorKind::Unsupported
                    // A shared kernel this user may only read.
                    | std::io::ErrorKind::PermissionDenied
            ) =>
        {
            std::fs::copy(source, target).map(drop)
        }
        linked => linked,
    }
}

/// The kernel linked into scratch, its version file copied.
fn scratch(real: &Path) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().expect("a scratch kernel");
    let root = real.parent().expect("the kernel's root");
    let install = dir
        .path()
        .join("k")
        .join(real.file_name().expect("its folder"));
    mirror(root, &dir.path().join("k"), &real.join(VERSION_FILE)).expect("the kernel is linked");
    (dir, install)
}

/// Opened sharing nothing, as another process may.
fn hold(file: &Path) -> std::fs::File {
    use std::os::windows::fs::OpenOptionsExt;
    std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(file)
        .expect("the version file is held")
}

/// The buildid a version file gives.
fn buildid(file: &Path) -> String {
    let text = std::fs::read_to_string(file).expect("the version file reads");
    text.lines()
        .find_map(|line| line.strip_prefix("buildid="))
        .expect("the version file gives a buildid")
        .to_string()
}

#[test]
fn a_version_file_held_at_start_leaves_the_check_passing() {
    let Some(real) = install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let (dir, install) = scratch(&real);
    let file = install.join(VERSION_FILE);
    let held = hold(&file);
    let profile = dir.path().join("p");
    let mut worker = Worker::spawn(&install, &profile).expect("the check passes while held");
    let build = worker.build_id().expect("the build while held");
    drop(held);
    worker.shutdown().expect("the worker shuts down");
    let built = format!("\"BuildId\": \"{BUILD_ID}\"");
    assert!(build.contains(&built), "{build}");
    // The built-in id and the file's agree.
    assert_eq!(buildid(&file), BUILD_ID);
}

#[test]
fn a_program_folder_held_at_start_is_an_error_not_a_crash() {
    use std::os::windows::fs::OpenOptionsExt;
    let Some(real) = install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let (dir, install) = scratch(&real);
    // FILE_FLAG_BACKUP_SEMANTICS opens a folder.
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .custom_flags(0x0200_0000)
        .open(&install)
        .expect("the program folder is held");
    let profile = dir.path().join("p");
    let outcome = Worker::spawn(&install, &profile).and_then(|mut worker| worker.build_id());
    drop(held);
    let error = outcome.expect_err("the kernel cannot start").to_string();
    assert!(!error.contains("0xc0000005"), "{error}");
    assert!(error.contains("lok hook failed"), "{error}");
}
