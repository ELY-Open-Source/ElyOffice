//! An engine macOS never registered starts once more (R31.24).
#![cfg(unix)]

use std::{
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
};

use ely_lok::Worker;

/// Exits with the profile's planned codes, then really starts.
const STAND_IN: &str = r#"#!/bin/sh
echo start >>"$2/starts"
code=$(sed -n "$(wc -l <"$2/starts" | tr -d ' ')p" "$2/plan")
[ -z "$code" ] || exit "$code"
exec "$REAL_WORKER" "$@"
"#;

/// A profile whose engine first exits with each of `codes`.
fn planned(root: &Path, name: &str, codes: &[i32]) -> PathBuf {
    let profile = root.join(name);
    std::fs::create_dir(&profile).expect("a profile");
    let plan: String = codes.iter().map(|code| format!("{code}\n")).collect();
    std::fs::write(profile.join("plan"), plan).expect("a plan");
    profile
}

fn starts(profile: &Path) -> usize {
    match std::fs::read_to_string(profile.join("starts")) {
        Ok(starts) => starts.lines().count(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => 0,
        Err(error) => panic!("the starts: {error}"),
    }
}

/// One test: the stand-in is named in the environment.
#[test]
fn only_an_unregistered_engine_starts_once_more() {
    let install = match ely_lok::install_dir() {
        Ok(install) => install,
        Err(error) if std::env::var("ELY_REQUIRE_ENGINES").as_deref() == Ok("1") => {
            panic!("ELY_REQUIRE_ENGINES=1 and {error}")
        }
        Err(error) => return eprintln!("SKIP: {error}"),
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let stand_in = dir.path().join("worker.sh");
    std::fs::write(&stand_in, STAND_IN).expect("the stand-in");
    std::fs::set_permissions(&stand_in, std::fs::Permissions::from_mode(0o755)).expect("runs");
    unsafe {
        std::env::set_var("REAL_WORKER", env!("CARGO_BIN_EXE_ely-lok-worker"));
        std::env::set_var("ELY_LOK_WORKER", &stand_in);
    }
    let code = ely_lok::UNREGISTERED;

    let once = planned(dir.path(), "once", &[code]);
    let mut worker = Worker::launch(&install, &once, Default::default()).expect("launches");
    // Taken before the first start fails, as apps do.
    let stopper = worker.stopper();
    worker.ready().expect("the second start is up");
    assert_eq!(starts(&once), 2);
    worker.build_id().expect("it answers");
    stopper.stop().expect("the stop lands");
    assert!(
        worker.build_id().is_err(),
        "the stop reached the new engine"
    );
    assert_eq!(starts(&once), 2, "a stop starts none");

    let twice = planned(dir.path(), "twice", &[code, code]);
    let error = Worker::spawn(&install, &twice).err().expect("it gives up");
    assert!(error.to_string().contains(&code.to_string()), "{error}");
    assert_eq!(starts(&twice), 2);

    let other = planned(dir.path(), "other", &[1]);
    let error = Worker::spawn(&install, &other).err().expect("it fails");
    assert!(error.to_string().contains("exit status: 1"), "{error}");
    assert_eq!(starts(&other), 1, "another failure is told at once");

    let stopped = planned(dir.path(), "stopped", &[code]);
    let mut worker = Worker::launch(&install, &stopped, Default::default()).expect("launches");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while starts(&stopped) == 0 && std::time::Instant::now() < deadline {
        std::thread::yield_now();
    }
    worker.stopper().stop().expect("the stop is kept");
    assert!(worker.ready().is_err(), "a stopped engine stays down");
    assert_eq!(starts(&stopped), 1);
}
