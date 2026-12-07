//! A filter that asks for options, given none: an error, never a hang.

use std::time::Duration;

use super::*;

/// Loads a new `name`, then a docx; past 60 s it fails.
fn refused(install: &std::path::Path, name: &str, text: &str) -> std::io::Error {
    let dir = tempfile::tempdir().expect("a temp dir");
    let file = dir.path().join(name);
    std::fs::write(&file, text).expect("the file");
    let after = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/office/backslash.docx");
    let mut worker = Worker::spawn(install, &dir.path().join("profile")).expect("the worker");
    worker.ready().expect("the worker passes its checks");
    let pid = worker.child.get().expect("the worker process").id();
    let (done, wait) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let loaded = worker.load(&crate::file_url(&file)).map(|_| ());
        let next = worker.load(&crate::file_url(&after)).map(|_| ());
        done.send((loaded, next, worker)).expect("the test waits");
    });
    let Ok((loaded, next, _worker)) = wait.recv_timeout(Duration::from_secs(60)) else {
        kill(pid);
        panic!("{name} and the docx still loading after 60 s");
    };
    let error = loaded.expect_err("a load without options opened");
    next.expect("the worker loads after the refusal");
    error
}

#[test]
fn a_csv_loaded_without_options_fails() {
    let Some(install) = install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let error = refused(&install, "plain.csv", "fruit,count\napple,3\n");
    eprintln!("plain.csv: {error}");
}
