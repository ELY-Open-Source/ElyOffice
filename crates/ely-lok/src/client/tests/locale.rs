//! A profile's later starts keep General in English (#144).

use std::path::Path;

use super::*;

/// The first cell's format code in the workbook at `path`.
fn code_of(worker: &mut Worker, path: &Path) -> String {
    let doc = worker.load(&crate::file_url(path)).expect("loads");
    worker.run(&doc, "cell.goto", &["A1"]).expect("goes");
    let json = worker.values(&doc, crate::sheet::NUMBER).expect("reads");
    let code = crate::sheet::number_format(&json).expect("a code").0;
    worker.close_doc(doc).expect("closes");
    code
}

// The kernel takes the locale from LC_ALL here.
#[test]
fn a_later_start_writes_general_as_general() {
    let mut child = std::process::Command::new(std::env::current_exe().expect("this test"));
    child.args([
        "--exact",
        "client::tests::locale::second_start_alone",
        "--nocapture",
        "--include-ignored",
    ]);
    child.env("LC_ALL", "zh_CN.UTF-8");
    let out = child.output().expect("the child runs");
    // A SKIP shows here as it does in other tests.
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && stdout.contains("1 passed"),
        "the child: {stdout}"
    );
}

#[test]
#[ignore = "runs alone, from a_later_start_writes_general_as_general"]
fn second_start_alone() {
    let Some(install) = install() else { return };
    let dir = tempfile::tempdir().expect("a temp dir");
    let profile = dir.path().join("profile");
    // The first start writes the language into the profile.
    Worker::spawn(&install, &profile)
        .expect("the worker")
        .shutdown()
        .expect("stops");
    let path = dir.path().join("general.xlsx");
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/table/general.xlsx");
    std::fs::copy(fixture, &path).expect("copies");
    let mut worker = Worker::spawn(&install, &profile).expect("the worker again");
    assert_eq!(
        code_of(&mut worker, &path),
        "General",
        "the second start reads General"
    );
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    // As Ctrl+S saves: over the file, taking ownership.
    doc.save_owned(&mut worker, &crate::file_url(&path), "xlsx")
        .expect("saves");
    worker.close_doc(doc).expect("closes");
    worker.shutdown().expect("stops");
    let mut fresh = Worker::spawn(&install, &dir.path().join("fresh")).expect("a fresh worker");
    assert_eq!(
        code_of(&mut fresh, &path),
        "General",
        "the saved file holds General"
    );
    fresh.shutdown().expect("stops");
}
