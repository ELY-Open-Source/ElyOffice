//! A launch file that asks first ends the start scene.

use super::data::asked;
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
