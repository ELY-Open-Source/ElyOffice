//! Headless dispatcher, batching and daemon lifecycle tests.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use ely_platform::{AppId, instance};

use super::{Handler, dispatch, serve_in};

#[derive(Default)]
struct FakeHost {
    docs: HashMap<PathBuf, String>,
    stopped: bool,
}

impl Handler for FakeHost {
    fn docs(&self) -> Vec<String> {
        let mut list: Vec<String> = self.docs.keys().map(|path| path.display().to_string()).collect();
        list.sort();
        list
    }

    fn open(&mut self, path: &Path) -> Result<String, String> {
        self.docs.entry(path.to_path_buf()).or_insert_with(|| "init".into());
        Ok(crate::remote::path_json(&path.display().to_string()))
    }

    fn new_file(&mut self, path: &Path) -> Result<String, String> {
        if self.docs.contains_key(path) {
            return Err("exists".into());
        }
        self.docs.insert(path.to_path_buf(), "new".into());
        Ok(crate::remote::path_json(&path.display().to_string()))
    }

    fn save(&mut self, path: &Path) -> Result<String, String> {
        if !self.docs.contains_key(path) {
            return Err("not open".into());
        }
        Ok(crate::remote::path_json(&path.display().to_string()))
    }

    fn export(&mut self, path: &Path, target: &Path) -> Result<String, String> {
        if !self.docs.contains_key(path) {
            return Err("not open".into());
        }
        Ok(crate::remote::path_json(&target.display().to_string()))
    }

    fn close(&mut self, path: &Path) -> Result<String, String> {
        self.docs.remove(path).map(|_| String::new()).ok_or_else(|| "not open".into())
    }

    fn command(&mut self, words: &[String]) -> Result<String, String> {
        match words.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
            ["get", path] => self.docs.get(Path::new(path)).cloned().ok_or_else(|| "not open".into()),
            ["set", path, value] => {
                let entry = self.docs.get_mut(Path::new(path)).ok_or_else(|| "not open".to_owned())?;
                *entry = (*value).to_owned();
                Ok(String::new())
            }
            _ => Err("unknown command".into()),
        }
    }

    fn shutdown(&mut self) {
        self.stopped = true;
    }
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn batch_runs_steps_in_order_and_reports_failing_index() {
    let mut host = FakeHost::default();
    let ok = serde_json::json!([
        ["open", "/a.xlsx"],
        ["set", "/a.xlsx", "hello"],
        ["get", "/a.xlsx"],
        ["save", "/a.xlsx"],
        ["close", "/a.xlsx"]
    ])
    .to_string();
    let (answer, stop) = dispatch(&mut host, &words(&["batch", &ok]));
    assert!(!stop);
    let results: Vec<String> = serde_json::from_str(&answer.expect("batch runs")).expect("json");
    assert_eq!(results, vec![r#""/a.xlsx""#, "", "hello", r#""/a.xlsx""#, ""]);
    assert!(host.docs.is_empty());

    let bad = serde_json::json!([["open", "/b.xlsx"], ["get", "/missing.xlsx"]]).to_string();
    let (err, stop) = dispatch(&mut host, &words(&["batch", &bad]));
    assert!(!stop);
    assert_eq!(err.expect_err("fails at step 1"), "step 1 (get): not open");

    let nested = serde_json::json!([["batch", "[]"]]).to_string();
    assert!(dispatch(&mut host, &words(&["batch", &nested])).0.is_err());
    assert!(dispatch(&mut host, &words(&["batch", "[]"])).0.is_err());

    let after_stop = serde_json::json!([["stop"], ["docs"]]).to_string();
    let (err, stop) = dispatch(&mut host, &words(&["batch", &after_stop]));
    assert!(stop);
    assert!(err.expect_err("cannot follow stop").contains("cannot follow stop"));
}

#[test]
fn serve_in_handles_requests_and_exits_cleanly_on_stop() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let serve_dir = dir.path().to_path_buf();
    let daemon = thread::spawn(move || serve_in(AppId::Agent, Some(&serve_dir), || Ok(FakeHost::default())));
    let deadline = Instant::now() + Duration::from_secs(5);
    let ask = |req: &str| loop {
        match instance::ask_headless_in(AppId::Agent, dir.path(), req) {
            Ok(answer) => return Ok(answer),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(20));
            }
            Err(error) => return Err(error),
        }
    };
    assert_eq!(ask(r#"["docs"]"#).expect("docs"), "[]");
    assert_eq!(ask(r#"["open","/x.xlsx"]"#).expect("open"), r#""/x.xlsx""#);
    assert_eq!(ask(r#"["docs"]"#).expect("docs"), r#"["/x.xlsx"]"#);
    assert_eq!(ask(r#"["stop"]"#).expect("stop"), "");
    assert_eq!(daemon.join().expect("daemon joined"), 0);
    assert!(!dir.path().join("instance.door").exists(), "door removed after stop");
}
