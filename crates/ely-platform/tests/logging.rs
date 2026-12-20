use ely_platform::{AppId, logging};

#[test]
fn log_lines_reach_the_app_file_and_a_second_init_fails() {
    let dir = tempfile::tempdir().unwrap();

    logging::init_in(AppId::Doc, dir.path()).unwrap();
    log::info!("hello from the test");
    log::logger().flush();

    let text = std::fs::read_to_string(dir.path().join("ely.log")).unwrap();
    assert!(
        text.contains(&format!("ElyDoc {} started", env!("CARGO_PKG_VERSION"))),
        "{text}"
    );
    assert!(text.contains("hello from the test"), "{text}");

    let error = logging::init_in(AppId::Mail, dir.path()).unwrap_err();
    assert!(
        format!("{error:#}").contains("a logger is already set"),
        "{error:#}"
    );
}

/// Set in the child that logs into an undrained pipe.
const CHILD: &str = "ELY_LOG_PIPE_CHILD";

#[test]
fn a_child_logging_into_an_undrained_pipe() {
    let Some(dir) = std::env::var_os(CHILD) else {
        return;
    };
    logging::init_in(AppId::Show, std::path::Path::new(&dir)).unwrap();
    for line in 0..4000 {
        log::info!("line {line:04} of a long session, past any pipe's buffer");
    }
    log::info!("the last line");
    log::logger().flush();
}

#[test]
fn an_undrained_stderr_pipe_never_blocks_logging() {
    let dir = tempfile::tempdir().unwrap();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["a_child_logging_into_an_undrained_pipe", "--exact"])
        .env(CHILD, dir.path())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    // The pipe stays open and unread until the child ends.
    let _unread = child.stderr.take();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if std::time::Instant::now() > deadline {
            child.kill().unwrap();
            panic!("logging blocked on the full stderr pipe");
        }
        // Polls for the child's exit.
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    assert!(status.success(), "{status}");
    let text = std::fs::read_to_string(dir.path().join("ely.log")).unwrap();
    assert!(text.contains("the last line"), "{}", text.len());
}
