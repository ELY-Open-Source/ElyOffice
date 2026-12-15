use super::*;

fn url_of(path: &Path) -> String {
    ely_lok::file_url(path)
}

#[test]
fn web_mail_and_places_are_no_file_links() {
    for link in [
        "https://example.com/a.mp4",
        "mailto:a@example.com",
        "#Sheet2.B2",
        "file",
    ] {
        assert_eq!(file_link(link), None, "{link}");
    }
}

#[test]
fn a_linked_video_beside_the_document_is_asked_about() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let folder = dir.path().join("附件");
    std::fs::create_dir(&folder).expect("the folder");
    let video = folder.join("elytable video.mp4");
    std::fs::write(&video, b"not really").expect("writes");
    let found = file_link(&url_of(&video)).expect("a file link");
    let found = std::fs::canonicalize(found.expect("asked about")).expect("there");
    assert_eq!(found, std::fs::canonicalize(&video).expect("there"));
    // Schemes ignore case.
    let shouted = url_of(&video).replacen("file:", "FILE:", 1);
    assert!(matches!(file_link(&shouted), Some(Ok(_))));
    assert!(matches!(file_link(&url_of(&folder)), Some(Ok(_))));
}

#[test]
fn a_file_that_is_not_there_is_named() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let gone = dir.path().join("不在/视频.mp4");
    assert_eq!(
        file_link(&url_of(&gone)),
        Some(Err(Shut::Missing("视频.mp4".into())))
    );
}

#[test]
fn programs_scripts_and_shortcuts_never_open() {
    let dir = tempfile::tempdir().expect("a temp dir");
    for name in [
        "setup.EXE",
        "run.bat",
        "a.ps1",
        "x.lnk",
        "go.command",
        "y.desktop",
        "z.sh",
        "app.pyzw",
        "box.wsb",
    ] {
        let path = dir.path().join(name);
        std::fs::write(&path, b"").expect("writes");
        assert_eq!(
            file_link(&url_of(&path)),
            Some(Err(Shut::Program)),
            "{name}"
        );
        // Missing or not, a program is refused first.
        let gone = dir.path().join(format!("gone-{name}"));
        assert_eq!(
            file_link(&url_of(&gone)),
            Some(Err(Shut::Program)),
            "{name}"
        );
    }
}

#[cfg(unix)]
#[test]
fn an_executable_without_an_ending_never_opens() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().expect("a temp dir");
    let tool = dir.path().join("tool");
    std::fs::write(&tool, b"#!/bin/sh\n").expect("writes");
    let mode = |mode| std::fs::Permissions::from_mode(mode);
    std::fs::set_permissions(&tool, mode(0o755)).expect("sets");
    assert_eq!(file_link(&url_of(&tool)), Some(Err(Shut::Program)));
    std::fs::set_permissions(&tool, mode(0o644)).expect("sets");
    assert!(matches!(file_link(&url_of(&tool)), Some(Ok(_))));
    // Copied media often carries the bit; its ending decides.
    let clip = dir.path().join("clip.mp4");
    std::fs::write(&clip, b"").expect("writes");
    std::fs::set_permissions(&clip, mode(0o755)).expect("sets");
    assert!(matches!(file_link(&url_of(&clip)), Some(Ok(_))));
}

#[test]
fn shares_and_other_hosts_are_never_reached() {
    for link in [
        "file://server/share/clip.mp4",
        "file:////server/share/clip.mp4",
        "file://192.168.1.9/c$/clip.mp4",
        "file://localhost//server/share/clip.mp4",
        "file://localhost\\\\server\\share\\clip.mp4",
        "file:\\\\\\\\server\\share\\clip.mp4",
    ] {
        assert_eq!(file_link(link), Some(Err(Shut::Elsewhere)), "{link}");
    }
}

#[test]
fn a_broken_address_says_so() {
    assert_eq!(file_link("file://[::1"), Some(Err(Shut::Malformed)));
}

#[test]
fn a_link_through_a_link_is_judged_by_its_target() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let script = dir.path().join("run.sh");
    std::fs::write(&script, b"").expect("writes");
    let alias = dir.path().join("clip.mp4");
    if !link(&script, &alias) {
        return eprintln!("SKIP: no symbolic links here");
    }
    assert_eq!(file_link(&url_of(&alias)), Some(Err(Shut::Program)));
    let video = dir.path().join("real.mp4");
    std::fs::write(&video, b"").expect("writes");
    let alias = dir.path().join("other.mp4");
    assert!(link(&video, &alias));
    let found = file_link(&url_of(&alias))
        .expect("a file link")
        .expect("asked");
    assert_eq!(
        found.file_name(),
        video.file_name(),
        "the target is asked about"
    );
}

#[cfg(unix)]
#[test]
fn a_link_to_a_share_is_never_followed() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let alias = dir.path().join("clip.mp4");
    std::os::unix::fs::symlink("//server/share/clip.mp4", &alias).expect("links");
    assert_eq!(file_link(&url_of(&alias)), Some(Err(Shut::Elsewhere)));
}

#[cfg(unix)]
#[test]
fn a_file_it_may_not_read_is_unreadable_not_missing() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().expect("a temp dir");
    let shut = dir.path().join("shut");
    std::fs::create_dir(&shut).expect("the folder");
    std::fs::write(shut.join("clip.mp4"), b"").expect("writes");
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o000)).expect("sets");
    let found = file_link(&url_of(&shut.join("clip.mp4")));
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o755)).expect("sets");
    // Root reads anything.
    if found.as_ref().is_some_and(Result::is_ok) {
        return eprintln!("SKIP: running as root");
    }
    assert_eq!(found, Some(Err(Shut::Unreadable("clip.mp4".into()))));
}

#[cfg(windows)]
#[test]
fn names_windows_reads_otherwise_never_open() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let base = url_of(dir.path());
    for name in [
        "setup.exe.",
        "setup.exe%20",
        "clip.mp4:evil.exe",
        "con.mp4",
        "COM1.txt",
        "lpt%C2%B9.mp4",
    ] {
        let link = format!("{base}/{name}");
        assert!(
            matches!(file_link(&link), Some(Err(Shut::Malformed | Shut::Program))),
            "{name}: {:?}",
            file_link(&link)
        );
    }
    for bare in ["file:///C:", "file:///C:/", "file:///C%3A"] {
        assert!(
            matches!(file_link(bare), Some(Err(_)) | Some(Ok(_))),
            "{bare} never panics"
        );
    }
    assert_eq!(file_link("file:///C:"), Some(Err(Shut::Malformed)));
}

/// A symbolic link at `alias`; false where links are barred.
fn link(target: &Path, alias: &Path) -> bool {
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, alias);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(target, alias);
    made.is_ok()
}

#[test]
fn localhost_with_one_slash_is_this_computer() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let clip = dir.path().join("clip.mp4");
    std::fs::write(&clip, b"").expect("writes");
    let link = url_of(&clip).replacen("file://", "file://localhost", 1);
    assert!(matches!(file_link(&link), Some(Ok(_))), "{link}");
}

#[test]
fn a_step_past_a_file_fails_as_the_system_does() {
    let dir = tempfile::tempdir().expect("a temp dir");
    for name in ["a.mp4", "b.mp4"] {
        std::fs::write(dir.path().join(name), b"").expect("writes");
    }
    // An address folds `..` itself; a trailing slash stays.
    let folder = format!("{}/a.mp4/", url_of(dir.path()));
    assert!(
        matches!(file_link(&folder), Some(Err(Shut::Missing(_)))),
        "a file is no folder: {:?}",
        file_link(&folder)
    );
    // A link holding the same steps fails the same way.
    for (target, name) in [
        ("a.mp4/../b.mp4", "c.mp4"),
        ("a.mp4/.", "d.mp4"),
        ("a.mp4/", "e.mp4"),
    ] {
        let alias = dir.path().join(name);
        if !link(Path::new(target), &alias) {
            return eprintln!("SKIP: no symbolic links here");
        }
        assert!(
            matches!(file_link(&url_of(&alias)), Some(Err(Shut::Missing(_)))),
            "{target}: {:?}",
            file_link(&url_of(&alias))
        );
    }
}

#[cfg(windows)]
#[test]
fn a_link_to_a_name_windows_reads_otherwise_stops_first() {
    let dir = tempfile::tempdir().expect("a temp dir");
    for (target, name) in [
        ("con.mp4", "a.mp4"),
        ("x.mp4:evil", "b.mp4"),
        ("y.mp4.", "c.mp4"),
    ] {
        let alias = dir.path().join(name);
        if !link(Path::new(target), &alias) {
            return eprintln!("SKIP: no symbolic links here");
        }
        assert_eq!(
            file_link(&url_of(&alias)),
            Some(Err(Shut::Malformed)),
            "{target}"
        );
    }
}
