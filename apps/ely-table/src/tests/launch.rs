//! A launch file that asks first ends the start scene.

use super::data::{asked, cells};
use super::*;

// The scene flag is per process; other tests draw tiles.
#[test]
fn a_launch_csv_ends_the_start_scene_when_it_asks() {
    let out = std::process::Command::new(std::env::current_exe().expect("this test"))
        .args([
            "--exact",
            "tests::launch::launch_csv_alone",
            "--nocapture",
            "--include-ignored",
        ])
        .output()
        .expect("the child runs");
    // A SKIP shows here as it does in other tests.
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && stdout.contains("1 passed"),
        "the child: {stdout}"
    );
}

#[test]
#[ignore = "runs alone, from a_launch_csv_ends_the_start_scene_when_it_asks"]
fn launch_csv_alone() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let path = dir.path().join("trades.csv");
    std::fs::write(&path, b"time,name,side,price\n2026/8/11 10:22,CL,SELL,82\n").expect("writes");
    // As `ely_ui::run` does for a launch file.
    ely_platform::startup::await_document();
    update(&mut cx, &book, |book, cx| book.open_asked(path.clone(), cx));
    asked(&cx, &book, |dialog| matches!(dialog, Dialog::Import(_)));
    assert!(
        !ely_platform::startup::awaiting(),
        "the start scene still covers the import dialog"
    );
}

// The take and its early load are per process.
#[test]
fn a_launch_csv_and_a_recent_file_open_on_the_engine_the_app_takes() {
    let data = tempfile::tempdir().expect("a data root");
    let out = std::process::Command::new(std::env::current_exe().expect("this test"))
        .args([
            "--exact",
            "tests::launch::launch_entry_alone",
            "--nocapture",
            "--include-ignored",
        ])
        .env("ELY_DATA_ROOT", data.path())
        .output()
        .expect("the child runs");
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && stdout.contains("1 passed"),
        "the child: {stdout}"
    );
}

/// Ends the engine without its lock, which a stuck load holds.
struct Ends(Option<ely_office::Stop>);

impl Drop for Ends {
    fn drop(&mut self) {
        if let Some(Err(error)) = self.0.as_ref().map(|stop| stop()) {
            eprintln!("the engine did not stop: {error}");
        }
    }
}

#[test]
#[ignore = "runs alone, from a_launch_csv_and_a_recent_file_open_on_the_engine_the_app_takes"]
fn launch_entry_alone() {
    if ely_lok::test_install().is_none() {
        return eprintln!("SKIP: no LOK build");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let path = dir.path().join("fruit.csv");
    std::fs::write(
        &path,
        b"name,qty
apple,3
pear,5
",
    )
    .expect("writes");
    let mut cx = TestAppContext::single();
    let data = ely_platform::data_dir(ely_platform::AppId::Table).expect("the data dir");
    std::fs::create_dir_all(data).expect("the app's log made it");
    // What `ely_ui::run` does before the window opens.
    crate::LAUNCH(ely_platform::AppId::Table, std::slice::from_ref(&path));
    let (worker, stop, work) = cx
        .update(|app| {
            ely_ui::settings::install_defaults(app);
            ely_office::start(ely_platform::AppId::Table, app)
        })
        .expect("the engine the launch took");
    let _ends = Ends(stop.clone());
    // Test loads run on this thread; a held lock would block it.
    settle(&cx, |_| worker.try_lock().is_ok());
    let (_window, book) = book_on(&mut cx, worker, stop, work);
    update(&mut cx, &book, |book, cx| book.open_asked(path.clone(), cx));
    asked(
        &cx,
        &book,
        |dialog| matches!(dialog, Dialog::Import(pending) if !pending.reading),
    );
    update(&mut cx, &book, |book, cx| book.import_asked(cx));
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.name == "fruit.csv")
    });
    assert_eq!(cells(&mut cx, &book, "A2"), "apple");
    let recent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/office/t.xlsx");
    update(&mut cx, &book, |book, cx| book.open_recent_path(recent, cx));
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.name == "t.xlsx")
    });
}

#[test]
fn only_a_text_launch_file_skips_the_early_load() {
    let book = [std::path::PathBuf::from("q3.xlsx")];
    assert_eq!(crate::text::loaded_early(&book), &book);
    for text in ["a.csv", "a.TSV", "a.tab", "a.txt"] {
        let launch = [std::path::PathBuf::from(text)];
        assert!(crate::text::loaded_early(&launch).is_empty(), "{text}");
    }
}
