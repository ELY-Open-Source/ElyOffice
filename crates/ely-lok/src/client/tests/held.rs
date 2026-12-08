//! A version file held at start is read once freed.

use std::path::Path;

use super::*;
use crate::handshake::{Check, VERSION_FILE};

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
                std::io::ErrorKind::CrossesDevices | std::io::ErrorKind::Unsupported
            ) =>
        {
            std::fs::copy(source, target).map(drop)
        }
        linked => linked,
    }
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

#[test]
fn a_version_file_held_at_start_is_read_once_freed() {
    let Some(real) = install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let dir = tempfile::tempdir().expect("a scratch kernel");
    let root = real.parent().expect("the kernel's root");
    let install = dir
        .path()
        .join("k")
        .join(real.file_name().expect("its folder"));
    mirror(root, &dir.path().join("k"), &real.join(VERSION_FILE)).expect("the kernel is linked");
    let held = hold(&install.join(VERSION_FILE));
    let profile = dir.path().join("p");
    let mut worker = Worker::launch(&install, &profile, crate::Probe::Text).expect("launched");
    // Asked as the check asks.
    worker.check = Check::Checking;
    let first = worker.build_id().expect("the build while held");
    drop(held);
    let second = worker.build_id().expect("the build once freed");
    worker.shutdown().expect("the worker shuts down");
    assert!(first.contains("development"), "{first}");
    assert!(second.contains(BUILD_ID), "{second}");
}
