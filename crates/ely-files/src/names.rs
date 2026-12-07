//! File names compared as their folder compares them (§6.1).

use std::{
    ffi::OsStr,
    io,
    path::{Path, PathBuf},
};

/// Real path; virtual drives without final-path keep absolute.
pub fn real_path(path: &Path) -> io::Result<PathBuf> {
    #[cfg(windows)]
    {
        real_path_with(
            path,
            |path| dunce::canonicalize(path),
            |path| std::fs::metadata(path).map(|_| ()),
        )
    }
    #[cfg(not(windows))]
    {
        dunce::canonicalize(path)
    }
}

#[cfg(windows)]
fn unsupported_final_path(error: &io::Error) -> bool {
    use windows_sys::Win32::Foundation::{
        ERROR_BAD_NET_NAME, ERROR_BAD_NETPATH, ERROR_FILE_NOT_FOUND, ERROR_GEN_FAILURE,
        ERROR_INVALID_FUNCTION, ERROR_INVALID_NAME, ERROR_INVALID_PARAMETER, ERROR_NOT_SUPPORTED,
        ERROR_PATH_NOT_FOUND,
    };
    matches!(
        error.raw_os_error().map(|code| code as u32),
        Some(
            ERROR_INVALID_FUNCTION
                | ERROR_FILE_NOT_FOUND
                | ERROR_PATH_NOT_FOUND
                | ERROR_GEN_FAILURE
                | ERROR_NOT_SUPPORTED
                | ERROR_BAD_NETPATH
                | ERROR_BAD_NET_NAME
                | ERROR_INVALID_PARAMETER
                | ERROR_INVALID_NAME
        )
    )
}

#[cfg(windows)]
fn uppercase_drive(path: PathBuf) -> PathBuf {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    if wide.len() >= 2
        && wide[1] == u16::from(b':')
        && (u16::from(b'a')..=u16::from(b'z')).contains(&wide[0])
    {
        wide[0] -= u16::from(b'a' - b'A');
        return PathBuf::from(std::ffi::OsString::from_wide(&wide));
    }
    path
}

/// `\\server\share` spelled verbatim, as final-path spells it.
#[cfg(windows)]
fn verbatim_unc(path: &Path) -> PathBuf {
    use std::path::{Component, Prefix};
    let mut parts = path.components();
    let Some(Component::Prefix(prefix)) = parts.next() else {
        return path.to_path_buf();
    };
    let Prefix::UNC(server, share) = prefix.kind() else {
        return path.to_path_buf();
    };
    let mut verbatim = std::ffi::OsString::from(r"\\?\UNC\");
    verbatim.push(server);
    verbatim.push(r"\");
    verbatim.push(share);
    let mut out = PathBuf::from(verbatim);
    out.extend(parts);
    out
}

#[cfg(windows)]
fn real_path_with(
    path: &Path,
    canonicalize: impl FnOnce(&Path) -> io::Result<PathBuf>,
    exists: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<PathBuf> {
    match canonicalize(path) {
        Ok(real) => Ok(real),
        Err(error) if unsupported_final_path(&error) && exists(path).is_ok() => {
            log::info!(
                "files: real path unsupported, os error {:?}, on a {}",
                error.raw_os_error(),
                crate::volume_kind(path)
            );
            spelled(path)
        }
        Err(error) => Err(error),
    }
}

/// `path` spelled as final-path spells it, read from no disk.
pub(crate) fn spelled(path: &Path) -> io::Result<PathBuf> {
    #[cfg(windows)]
    {
        // Win32 rules first, verbatim after; same_name compares case.
        let full = verbatim_unc(&std::path::absolute(path)?);
        Ok(uppercase_drive(dunce::simplified(&full).to_path_buf()))
    }
    #[cfg(not(windows))]
    {
        std::path::absolute(path)
    }
}

/// Whether resolved `a` and `b` name one entry.
pub fn same_name(a: &Path, b: &Path) -> io::Result<bool> {
    same_name_with(a, b, case_sensitive)
}

/// As `same_name`, the volume's case probe handed in.
fn same_name_with(
    a: &Path,
    b: &Path,
    mut sensitive: impl FnMut(&Path) -> io::Result<bool>,
) -> io::Result<bool> {
    use std::path::Component;
    if a == b {
        return Ok(true);
    }
    if a.components().count() != b.components().count() {
        return Ok(false);
    }
    let mut folder = PathBuf::new();
    for (x, y) in a.components().zip(b.components()) {
        let alike = match (x, y) {
            // Drive letters, servers and shares ignore case.
            (Component::Prefix(x), Component::Prefix(y)) => {
                folded_equal(x.as_os_str(), y.as_os_str())
            }
            (Component::Normal(x), Component::Normal(y)) => {
                // Only a case variant asks the disk.
                x == y || equivalent(x, y) || (folded_equal(x, y) && !sensitive(&folder)?)
            }
            (x, y) => x == y,
        };
        if !alike {
            return Ok(false);
        }
        folder.push(x);
    }
    Ok(true)
}

/// Equal as NTFS matches names.
#[cfg(windows)]
fn folded_equal(x: &OsStr, y: &OsStr) -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Globalization::{CSTR_EQUAL, CompareStringOrdinal};
    let (x, y): (Vec<u16>, Vec<u16>) = (x.encode_wide().collect(), y.encode_wide().collect());
    let (Ok(x_len), Ok(y_len)) = (i32::try_from(x.len()), i32::try_from(y.len())) else {
        return false;
    };
    unsafe { CompareStringOrdinal(x.as_ptr(), x_len, y.as_ptr(), y_len, 1) == CSTR_EQUAL }
}

/// The folder's own flag; NTFS folders fold by default.
#[cfg(windows)]
fn case_sensitive(folder: &Path) -> io::Result<bool> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::Foundation::{
        ERROR_INVALID_FUNCTION, ERROR_INVALID_PARAMETER, ERROR_NOT_SUPPORTED,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_CASE_SENSITIVE_INFO, FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES,
        FileCaseSensitiveInfo, GetFileInformationByHandleEx,
    };
    use windows_sys::Win32::System::SystemServices::FILE_CS_FLAG_CASE_SENSITIVE_DIR;
    let dir = std::fs::OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(folder)?;
    let mut info = FILE_CASE_SENSITIVE_INFO { Flags: 0 };
    let size = std::mem::size_of::<FILE_CASE_SENSITIVE_INFO>() as u32;
    let read = unsafe {
        GetFileInformationByHandleEx(
            dir.as_raw_handle(),
            FileCaseSensitiveInfo,
            (&raw mut info).cast(),
            size,
        )
    };
    if read == 0 {
        let error = io::Error::last_os_error();
        // FAT and the like have no such flag.
        return match error.raw_os_error().map(|code| code as u32) {
            Some(ERROR_INVALID_PARAMETER | ERROR_NOT_SUPPORTED | ERROR_INVALID_FUNCTION) => {
                Ok(false)
            }
            _ => Err(error),
        };
    }
    Ok(info.Flags & FILE_CS_FLAG_CASE_SENSITIVE_DIR != 0)
}

/// One name on APFS and HFS+, whatever the case mode.
#[cfg(target_os = "macos")]
fn equivalent(x: &OsStr, y: &OsStr) -> bool {
    compared(
        x,
        y,
        objc2_core_foundation::CFStringCompareFlags::CompareNonliteral,
    )
}

/// Equal as case-insensitive APFS and HFS+ match names.
#[cfg(target_os = "macos")]
fn folded_equal(x: &OsStr, y: &OsStr) -> bool {
    use objc2_core_foundation::CFStringCompareFlags;
    compared(
        x,
        y,
        CFStringCompareFlags::CompareCaseInsensitive | CFStringCompareFlags::CompareNonliteral,
    )
}

#[cfg(target_os = "macos")]
fn compared(x: &OsStr, y: &OsStr, flags: objc2_core_foundation::CFStringCompareFlags) -> bool {
    use objc2_core_foundation::{CFComparisonResult, CFString};
    let (Some(x), Some(y)) = (x.to_str(), y.to_str()) else {
        return false;
    };
    CFString::from_str(x).compare(Some(&CFString::from_str(y)), flags)
        == CFComparisonResult::CompareEqualTo
}

#[cfg(target_os = "macos")]
fn case_sensitive(folder: &Path) -> io::Result<bool> {
    use std::os::unix::ffi::OsStrExt;
    let folder = std::ffi::CString::new(folder.as_os_str().as_bytes())?;
    match unsafe { libc::pathconf(folder.as_ptr(), libc::_PC_CASE_SENSITIVE) } {
        -1 => Err(io::Error::last_os_error()),
        sensitive => Ok(sensitive != 0),
    }
}

/// NTFS and Linux keep names as written.
#[cfg(not(target_os = "macos"))]
fn equivalent(_: &OsStr, _: &OsStr) -> bool {
    false
}

/// Equal as casefold folders match: NFD, then case.
#[cfg(not(any(windows, target_os = "macos")))]
fn folded_equal(x: &OsStr, y: &OsStr) -> bool {
    use std::os::unix::ffi::OsStrExt as _;
    use unicode_normalization::UnicodeNormalization as _;
    let (Some(x), Some(y)) = (x.to_str(), y.to_str()) else {
        return x.as_bytes().eq_ignore_ascii_case(y.as_bytes());
    };
    let (x, y): (String, String) = (x.nfd().collect(), y.nfd().collect());
    x.to_lowercase() == y.to_lowercase() || x.to_uppercase() == y.to_uppercase()
}

/// Asks the folder: does an unlisted case variant open?
#[cfg(not(any(windows, target_os = "macos")))]
fn case_sensitive(folder: &Path) -> io::Result<bool> {
    for name in listed(folder)? {
        let other = swapped(&name);
        if other == name {
            continue;
        }
        let opens = present(&folder.join(&other))?;
        // Gone, or the variant is a file of its own.
        if !present(&folder.join(&name))? || (opens && listed(folder)?.contains(&other)) {
            continue;
        }
        return Ok(!opens);
    }
    Err(io::Error::other(format!(
        "no name in {} tells whether case folds",
        folder.display()
    )))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn listed(folder: &Path) -> io::Result<Vec<std::ffi::OsString>> {
    std::fs::read_dir(folder)?
        .map(|entry| Ok(entry?.file_name()))
        .collect()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn swapped(name: &OsStr) -> std::ffi::OsString {
    use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
    let swap = |byte: &u8| match byte.is_ascii_lowercase() {
        true => byte.to_ascii_uppercase(),
        false => byte.to_ascii_lowercase(),
    };
    std::ffi::OsString::from_vec(name.as_bytes().iter().map(swap).collect())
}

#[cfg(not(any(windows, target_os = "macos")))]
fn present(path: &Path) -> io::Result<bool> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::{same_name, same_name_with};

    #[test]
    fn composed_and_decomposed_names_match_where_apple_volumes_do() {
        let folder = std::path::Path::new("/notes");
        let (composed, decomposed) = (folder.join("ely-\u{e9}.md"), folder.join("ely-e\u{301}.md"));
        // A case-sensitive volume still treats them as one name.
        let same = same_name_with(&composed, &decomposed, |_| Ok(true)).expect("compares");
        assert_eq!(same, cfg!(target_os = "macos"));
        let upper = folder.join("ELY-E\u{301}.md");
        assert!(!same_name_with(&composed, &upper, |_| Ok(true)).expect("compares"));
        // Linux casefold normalizes too; NTFS does not.
        let folds = same_name_with(&composed, &upper, |_| Ok(false)).expect("compares");
        assert_eq!(folds, !cfg!(windows));
    }

    #[test]
    fn case_variants_match_as_the_volume_does() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let folder = dunce::canonicalize(dir.path()).expect("the real folder");
        std::fs::write(folder.join("probe.md"), "").expect("a probe");
        let folds = folder.join("PROBE.md").exists();
        let (lower, upper) = (folder.join("b.md"), folder.join("B.md"));
        // Neither exists: only the names are compared.
        assert_eq!(same_name(&lower, &upper).expect("compares"), folds);
        assert!(same_name(&lower, &lower).expect("compares"));
        assert!(!same_name(&lower, &folder.join("c.md")).expect("compares"));
        assert!(!same_name(&lower, &folder.join("x").join("B.md")).expect("compares"));
        // Two Save As targets, neither written yet.
        assert_eq!(crate::same_file(&lower, &upper).expect("compares"), folds);
    }

    #[cfg(windows)]
    #[test]
    fn real_path_keeps_absolute_when_final_path_is_unsupported() {
        use std::io;
        use std::path::{Path, PathBuf};
        let dir = tempfile::tempdir().expect("a temp dir");
        let file = dir.path().join("report.pdf");
        std::fs::write(&file, b"%PDF").expect("a file");
        let fail = |code| move |_: &Path| Err(io::Error::from_raw_os_error(code));
        // Virtual drives fail final-path while metadata succeeds.
        for code in [1, 3, 50, 87] {
            let got = super::real_path_with(&file, fail(code), |_| Ok(())).expect("fallback");
            assert_eq!(
                got,
                std::path::absolute(&file).expect("absolute"),
                "code {code}"
            );
        }
        // Both spellings sit under the long temp path.
        let long = dunce::canonicalize(dir.path()).expect("the long temp path");
        let folder = long.join("Docs");
        std::fs::create_dir(&folder).expect("a folder");
        std::fs::write(folder.join("plan.docx"), b"").expect("a file");
        let shouted = long.join("DOCS").join("PLAN.DOCX");
        let got = super::real_path_with(&shouted, fail(1), |_| Ok(())).expect("kept");
        assert_eq!(
            got,
            std::path::absolute(&shouted).expect("absolute"),
            "no folder is listed"
        );
        let real = dunce::canonicalize(folder.join("plan.docx")).expect("real");
        assert!(same_name(&got, &real).expect("compares"));
        // Lowercase drive letters normalize to match canonicalize.
        let lower = PathBuf::from(format!(
            "c:{}",
            file.to_string_lossy().get(2..).unwrap_or("")
        ));
        let got = super::real_path_with(&lower, fail(1), |_| Ok(())).expect("uppercase drive");
        assert!(got.to_string_lossy().starts_with("C:"), "{got:?}");
        // Missing files still fail loud.
        let missing =
            super::real_path_with(&file, fail(3), |_| Err(io::Error::from_raw_os_error(3)));
        assert_eq!(missing.expect_err("missing").raw_os_error(), Some(3));
        // Permission denied never falls back.
        let denied = super::real_path_with(&file, fail(5), |_| Ok(()));
        assert_eq!(denied.expect_err("denied").raw_os_error(), Some(5));
    }

    #[cfg(windows)]
    #[test]
    fn servers_shares_folders_and_names_compare_by_case() {
        use std::path::Path;
        let a = Path::new(r"\\Server\Share\Docs\plan.docx");
        let variants = [
            r"\\SERVER\Share\Docs\plan.docx",
            r"\\Server\SHARE\Docs\plan.docx",
            r"\\Server\Share\DOCS\plan.docx",
            r"\\Server\Share\Docs\PLAN.DOCX",
        ];
        for b in variants {
            assert!(
                same_name_with(a, Path::new(b), |_| Ok(false)).expect("compares"),
                "{b}"
            );
        }
        // Server, share and drive fold without asking the disk.
        let asked = |_: &Path| -> std::io::Result<bool> { panic!("no folder to ask") };
        assert!(same_name_with(a, Path::new(variants[0]), asked).expect("compares"));
        assert!(
            same_name_with(Path::new(r"c:\x.md"), Path::new(r"C:\x.md"), asked).expect("compares")
        );
        // A case-sensitive parent keeps the variants apart.
        let parent = |folder: &Path| Ok(folder == Path::new(r"\\Server\Share\"));
        assert!(!same_name_with(a, Path::new(variants[2]), parent).expect("compares"));
        assert!(
            !same_name_with(a, Path::new(r"\\Other\Share\Docs\plan.docx"), asked)
                .expect("compares")
        );
    }

    #[cfg(windows)]
    #[test]
    fn the_fallback_lists_no_folder() {
        let dir = tempfile::tempdir().expect("a temp dir");
        // A folder that cannot be listed: here, none at all.
        let unlisted = dir.path().join("Unlisted").join("plan.docx");
        let fail = |_: &std::path::Path| Err(std::io::Error::from_raw_os_error(1));
        let got = super::real_path_with(&unlisted, fail, |_| Ok(())).expect("opens");
        assert_eq!(got, std::path::absolute(&unlisted).expect("absolute"));
    }

    #[cfg(windows)]
    #[test]
    fn plain_and_verbatim_unc_fall_back_as_final_path_spells_them() {
        use std::path::Path;
        let fail = |_: &Path| Err(std::io::Error::from_raw_os_error(1));
        let plain = Path::new(r"\\Server\Share\Docs\plan.xlsx");
        let verbatim = Path::new(r"\\?\UNC\Server\Share\Docs\plan.xlsx");
        let a = super::real_path_with(plain, fail, |_| Ok(())).expect("plain");
        let b = super::real_path_with(verbatim, fail, |_| Ok(())).expect("verbatim");
        assert_eq!(a, verbatim);
        assert_eq!(b, verbatim);
        assert!(same_name(&a, &b).expect("compares"));
        // A verbatim trailing space names another file.
        let spaced = Path::new(r"\\?\UNC\Server\Share\Docs\plan.xlsx ");
        let c = super::real_path_with(spaced, fail, |_| Ok(())).expect("spaced");
        assert_eq!(c, spaced);
        assert!(!same_name(&a, &c).expect("compares"));
        // The plain spelling drops it, as Win32 opens it.
        let plain_spaced = Path::new(r"\\Server\Share\Docs\plan.xlsx ");
        let d = super::real_path_with(plain_spaced, fail, |_| Ok(())).expect("plain spaced");
        assert_eq!(d, verbatim);
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    fn linux_folds_as_casefold_folders_do() {
        let folded = |x: &str, y: &str| super::folded_equal(x.as_ref(), y.as_ref());
        assert!(folded("Stra\u{df}e.md", "STRASSE.MD"));
        assert!(folded("\u{c9}t\u{e9}.md", "e\u{301}TE\u{301}.md"));
        assert!(!folded("a.md", "b.md"));
        let dir = tempfile::tempdir().expect("a temp dir");
        let (lower, upper) = (dir.path().join("b.md"), dir.path().join("B.md"));
        // Nothing in the folder tells; no guess.
        assert!(same_name(&lower, &upper).is_err());
        std::fs::write(dir.path().join("1"), "").expect("a caseless name");
        assert!(same_name(&lower, &upper).is_err());
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    fn a_variant_listed_as_its_own_file_is_no_answer() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let folder = dunce::canonicalize(dir.path()).expect("the real folder");
        std::fs::write(folder.join("a.md"), "").expect("a file");
        std::fs::write(folder.join("A.MD"), "").expect("its variant");
        let (lower, upper) = (folder.join("b.md"), folder.join("B.md"));
        let kept = std::fs::read_dir(&folder).expect("the folder").count();
        if kept == 1 {
            assert!(same_name(&lower, &upper).expect("compares"));
            return;
        }
        assert!(same_name(&lower, &upper).is_err());
        std::fs::write(folder.join("c.md"), "").expect("a lone name");
        assert!(!same_name(&lower, &upper).expect("compares"));
    }
}
