//! A failed open stays on the start panel (R27.114).

use ely_office::Opening as _;

use super::{file, settle, windowed};

#[test]
fn a_failed_open_stays_on_the_start_panel_until_a_file_opens() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = super::Quitting::single();
    let (viewer, cx) = windowed(&mut cx, dir.path(), &[], true);
    let missing = dir.path().join("gone.pdf");
    cx.update(|_, app| viewer.update(app, |viewer, cx| viewer.open_file(missing.clone(), cx)));
    settle(cx, |app| viewer.read(app).core.open_failed.is_some());
    let said = cx
        .update(|_, app| viewer.read(app).core.open_failed.clone())
        .expect("a reason");
    assert!(said.contains("gone.pdf did not open"), "{said}");
    // It outlives the toast, drawn in the page's place.
    super::frames(cx);
    assert!(cx.update(|_, app| viewer.read(app).core.tabs.is_empty()));
    assert!(
        cx.debug_bounds("office-open-failed").is_some(),
        "the error page shows"
    );
    let good = file(dir.path(), "a.pdf", &[(200.0, 200.0, &["A"])]);
    cx.update(|_, app| viewer.update(app, |viewer, cx| viewer.open_file(good.clone(), cx)));
    settle(cx, |app| viewer.read(app).core.tabs.len() == 1);
    assert_eq!(
        cx.update(|_, app| viewer.read(app).core.open_failed.clone()),
        None,
        "an open clears it"
    );
    super::frames(cx);
    assert!(
        cx.debug_bounds("office-open-failed").is_none(),
        "the document shows"
    );
}

#[test]
fn a_missing_recent_file_ends_the_scene_and_never_comes_back() {
    use ely_office::{Closing as _, Recent as _};
    let temp = tempfile::tempdir().expect("a temp dir");
    // The list holds real spellings; Windows temp may be 8.3.
    let dir = ely_files::real_path(temp.path()).expect("the temp dir's real path");
    let mut cx = super::Quitting::single();
    let (viewer, cx) = windowed(&mut cx, &dir, &[], true);
    let gone = file(&dir, "gone.pdf", &[(200.0, 200.0, &["G"])]);
    cx.update(|_, app| {
        viewer.update(app, |viewer, cx| {
            viewer.start_recent_at(dir.join("recent.json"), cx);
            viewer.remember_recent(&gone, cx);
        })
    });
    settle(cx, |app| viewer.read(app).has_recent(&gone));
    std::fs::remove_file(&gone).expect("removed");
    ely_platform::startup::await_document();
    let missing = std::io::Error::new(std::io::ErrorKind::NotFound, "no such file");
    cx.update(|_, app| viewer.update(app, |viewer, cx| viewer.failed_path(&gone, &missing, cx)));
    assert!(!ely_platform::startup::awaiting(), "the scene ends at once");
    assert!(
        cx.update(|_, app| viewer.read(app).core.open_failed.is_some()),
        "stored before the list changes"
    );
    super::frames(cx);
    assert!(
        cx.debug_bounds("office-open-failed").is_some(),
        "the error page shows"
    );
    // A valid file opens before the list changes.
    let good = file(&dir, "a.pdf", &[(200.0, 200.0, &["A"])]);
    cx.update(|_, app| viewer.update(app, |viewer, cx| viewer.open_file(good.clone(), cx)));
    settle(cx, |app| {
        viewer.read(app).core.tabs.len() == 1 && !viewer.read(app).has_recent(&gone)
    });
    let id = cx.update(|_, app| viewer.read(app).core.tabs[0].id);
    cx.update(|_, app| viewer.update(app, |viewer, cx| viewer.close_tab(id, cx)));
    settle(cx, |app| viewer.read(app).core.tabs.is_empty());
    super::frames(cx);
    assert_eq!(
        cx.update(|_, app| viewer.read(app).core.open_failed.clone()),
        None,
        "no stale failure"
    );
    assert!(
        cx.debug_bounds("office-open-failed").is_none(),
        "home, not an old error"
    );
}

#[test]
fn a_failure_behind_an_open_document_is_not_kept() {
    use ely_office::Closing as _;
    let dir = tempfile::tempdir().expect("a temp dir");
    let good = file(dir.path(), "a.pdf", &[(200.0, 200.0, &["A"])]);
    let mut cx = super::Quitting::single();
    let (viewer, cx) = windowed(&mut cx, dir.path(), &[good], true);
    settle(cx, |app| viewer.read(app).core.tabs.len() == 1);
    let missing = dir.path().join("gone.pdf");
    cx.update(|_, app| viewer.update(app, |viewer, cx| viewer.open_file(missing.clone(), cx)));
    settle(cx, |app| viewer.read(app).core.loading.is_empty());
    assert_eq!(
        cx.update(|_, app| viewer.read(app).core.open_failed.clone()),
        None,
        "the document stays in front"
    );
    let id = cx.update(|_, app| viewer.read(app).core.tabs[0].id);
    cx.update(|_, app| viewer.update(app, |viewer, cx| viewer.close_tab(id, cx)));
    settle(cx, |app| viewer.read(app).core.tabs.is_empty());
    super::frames(cx);
    assert!(
        cx.debug_bounds("office-open-failed").is_none(),
        "home after closing"
    );
}
