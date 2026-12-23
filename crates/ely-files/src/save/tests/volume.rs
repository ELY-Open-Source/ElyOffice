//! The volume kind a failed open logs (R27.111).

use super::*;

#[cfg(windows)]
#[test]
fn a_volume_is_named_by_its_kind() {
    let dir = tempfile::tempdir().expect("a temp dir");
    assert_eq!(volume_kind(dir.path()), "fixed drive");
    assert_eq!(
        volume_kind(Path::new(r"\\localhost\C$\Users")),
        "network drive"
    );
    // A network drive that is away still has its letter.
    let taken = unsafe { windows_sys::Win32::Storage::FileSystem::GetLogicalDrives() };
    assert_ne!(taken, 0, "the drives are listed");
    let free = ('D'..='Z')
        .rev()
        .find(|&letter| taken & (1 << (letter as u32 - 'A' as u32)) == 0)
        .expect("a free letter");
    assert_eq!(
        volume_kind(Path::new(&format!(r"{free}:\file.pdf"))),
        "no such root"
    );
}

#[cfg(not(windows))]
#[test]
fn a_volume_is_a_local_path_off_windows() {
    assert_eq!(volume_kind(Path::new("/tmp/file.pdf")), "local path");
}
