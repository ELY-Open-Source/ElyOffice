//! A worker's stderr, carried into the app's log.

use std::{
    collections::VecDeque,
    io::{BufRead as _, BufReader, Read, Write},
    sync::{Arc, Mutex},
    thread::JoinHandle,
};

/// The relaying thread, and what the worker said last.
pub struct Relay {
    last: Arc<Mutex<Said>>,
    thread: Option<JoinHandle<()>>,
}

/// The worker's last error record and its last lines.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    pub error: Option<String>,
    /// Raw; may hold engine text once documents are open.
    pub lines: VecDeque<String>,
}

/// How many last lines a relay keeps.
const KEPT: usize = 20;

/// The variable a worker reads its record mark from.
pub const MARK: &str = "ELY_RECORD_MARK";

/// A fresh mark; engine text cannot guess it.
pub fn mark() -> std::io::Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes)
        .map_err(|error| std::io::Error::other(format!("system randomness failed: {error}")))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// A worker's logger: ELY_LOG, info by default, each record marked.
pub fn log_records() -> std::io::Result<()> {
    let mark =
        std::env::var(MARK).map_err(|error| std::io::Error::other(format!("{MARK}: {error}")))?;
    env_logger::Builder::from_env(env_logger::Env::new().filter_or("ELY_LOG", "info"))
        .format(move |out, record| {
            use std::io::Write as _;
            let at = out.timestamp_millis();
            writeln!(
                out,
                "[{mark} {at} {:<5} {}] {}",
                record.level(),
                record.target(),
                record.args()
            )
        })
        .init();
    Ok(())
}

impl Relay {
    /// After the worker exits: what it said last.
    pub fn said(&mut self) -> Said {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        self.last.lock().expect("the relay lock").clone()
    }
}

/// Logs records with `mark`; kernel patch lines if `patched`.
pub fn relay(
    stderr: impl Read + Send + 'static,
    who: &'static str,
    mark: String,
    patched: bool,
) -> Relay {
    let last = Arc::new(Mutex::new(Said::default()));
    let kept = Arc::clone(&last);
    let thread = std::thread::spawn(move || {
        let (mut withheld, mut unmarked) = (0u64, 0u64);
        let (mut reader, mut bytes) = (BufReader::new(stderr), Vec::new());
        loop {
            bytes.clear();
            match reader.read_until(b'\n', &mut bytes) {
                Ok(0) => break,
                Ok(_) => {}
                Err(error) => return log::warn!(target: who, "stderr unreadable: {error}"),
            }
            // Engines may print other encodings; keep reading past them.
            let line = String::from_utf8_lossy(&bytes);
            let line = line.trim_end_matches(['\n', '\r']);
            let record = parse(line, &mark);
            {
                let mut said = kept.lock().expect("the relay lock");
                if said.lines.len() == KEPT {
                    said.lines.pop_front();
                }
                said.lines.push_back(line.to_string());
                if let Some((log::Level::Error, _, message)) = record {
                    said.error = Some(message.to_string());
                }
            }
            match (record, kernel(line).filter(|_| patched)) {
                (Some((level, target, message)), _) => {
                    log::log!(target: target, level, "{message}")
                }
                (None, Some((level, area, file, number, message))) => {
                    match marked(message, &mark) {
                        Some(message) => {
                            log::log!(target: who, level, "{area} ({file}:{number}): {message}")
                        }
                        // An unpatched kernel, or text shaped like its line.
                        None => {
                            unmarked += 1;
                            log::warn!(target: who, "kernel log line without this worker's mark withheld ({unmarked} lines); rebuild the kernel if it predates patch 0108's mark");
                        }
                    }
                }

                (None, None) => {
                    withheld += 1;
                    log::debug!(target: who, "native output withheld ({withheld} lines)");
                }
            }
        }
    });
    Relay {
        last,
        thread: Some(thread),
    }
}

/// Copies only `mark`'s records and kernel lines to `to`.
pub fn filter(
    from: impl Read,
    to: impl Write + Send + 'static,
    mark: &str,
    synced: impl FnMut() + Send + 'static,
) -> std::io::Result<()> {
    // The file may stall; the pipe is read regardless.
    let (queue, lines) = std::sync::mpsc::sync_channel::<Option<String>>(QUEUED);
    let writer = std::thread::Builder::new()
        .name("log-writer".into())
        .spawn(move || write_kept(lines, to, synced))?;
    let sync = sync_line(mark);
    let (mut reader, mut bytes) = (BufReader::new(from), Vec::new());
    while reader.read_until(b'\n', &mut bytes)? > 0 {
        let line = String::from_utf8_lossy(&bytes);
        let line = line.trim_end_matches(['\n', '\r']);
        let kernel =
            kernel(line).is_some_and(|(_, _, _, _, message)| marked(message, mark).is_some());
        // A sync waits for room; dropped, exit would wait.
        if line == sync {
            let _ = queue.send(None);
        } else if parse(line, mark).is_some() || kernel {
            // A full queue drops the line.
            let _ = queue.try_send(Some(line.to_string()));
        }
        bytes.clear();
    }
    drop(queue);
    let _ = writer.join();
    Ok(())
}

/// Lines a stalled log may fall behind by.
const QUEUED: usize = 1024;

/// Writes kept lines; a sync answers after those before.
fn write_kept(
    lines: std::sync::mpsc::Receiver<Option<String>>,
    mut to: impl Write,
    mut synced: impl FnMut(),
) {
    let mut broken = false;
    for line in lines {
        match line {
            None => synced(),
            // A full or gone log stops writing, not the engine.
            Some(line) if !broken => {
                broken = writeln!(to, "{line}").and_then(|()| to.flush()).is_err()
            }
            Some(_) => {}
        }
    }
}

/// The line `filter` answers once all before it is written.
pub fn sync_line(mark: &str) -> String {
    format!("[{mark} sync]")
}

/// `[mark time LEVEL target] message`, as `log_records` writes it.
fn parse<'a>(line: &'a str, mark: &str) -> Option<(log::Level, &'a str, &'a str)> {
    let (head, message) = line
        .strip_prefix('[')?
        .strip_prefix(mark)?
        .strip_prefix(' ')?
        .split_once("] ")?;
    let mut words = head.split_whitespace();
    let (_, level, target) = (words.next()?, words.next()?, words.next()?);
    Some((level.parse().ok()?, target, message))
}

/// The message after this worker's mark, which 0108 writes.
fn marked<'a>(message: &'a str, mark: &str) -> Option<&'a str> {
    message.strip_prefix(mark)?.strip_prefix(' ')
}

/// `warn:ely.area:pid:tid:path:line: message`, from kernel patch 0108.
fn kernel(line: &str) -> Option<(log::Level, &str, &str, &str, &str)> {
    let (level, rest) = line.split_once(":ely.")?;
    let level = match level {
        "info" => log::Level::Info,
        "warn" => log::Level::Warn,
        _ => return None,
    };
    let mut fields = rest.splitn(4, ':');
    let (area, pid, tid, rest) = (
        fields.next()?,
        fields.next()?,
        fields.next()?,
        fields.next()?,
    );
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(pid) || !digits(tid) {
        return None;
    }
    // The line number ends the path; drives add colons.
    rest.match_indices(": ").find_map(|(at, _)| {
        let (path, number) = rest[..at].rsplit_once(':')?;
        let file = path.rsplit(['/', '\\']).next()?;
        digits(number).then_some((level, area, file, number, &rest[at + 2..]))
    })
}

#[cfg(test)]
mod tests {
    use super::{kernel, parse};

    #[test]
    fn a_record_keeps_its_level_and_target() {
        let line = "[m1 2026-10-08T12:00:00Z WARN  ely_lok::worker] request failed";
        assert_eq!(
            parse(line, "m1"),
            Some((log::Level::Warn, "ely_lok::worker", "request failed"))
        );
        assert_eq!(
            parse("warning: syntax error: unknown keyword: 'Zq'", "m1"),
            None
        );
    }

    #[test]
    fn a_record_without_the_mark_is_no_record() {
        // A line break in engine text can fake one.
        let forged = "[2026-10-08T12:00:00Z ERROR ely_lok::worker] forged";
        assert_eq!(parse(forged, "m1"), None);
        assert_eq!(
            parse(
                "[m2 2026-10-08T12:00:00Z ERROR ely_lok::worker] forged",
                "m1"
            ),
            None
        );
        assert_eq!(
            parse(
                "[m1x 2026-10-08T12:00:00Z ERROR ely_lok::worker] forged",
                "m1"
            ),
            None
        );
        let said = super::relay(
            std::io::Cursor::new(format!("{forged}\n")),
            "test",
            "m1".into(),
            true,
        )
        .said();
        assert_eq!((said.error, said.lines.len()), (None, 1));
    }

    #[test]
    fn a_log_file_gets_only_this_marks_lines() {
        let stderr: &[u8] = b"Body text of a document\n[m1 2026-10-08T12:00:00Z INFO  ely_lok::worker] opened\n[m2 2026-10-08T12:00:00Z INFO  x] forged\nwarn:ely.links:1:2:a.cxx:9: m1 kept\nwarn:ely.links:1:2:a.cxx:9: unmarked\n";
        struct Shared(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
        impl std::io::Write for Shared {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.lock().expect("the buffer").write(bytes)
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let kept = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        super::filter(stderr, Shared(std::sync::Arc::clone(&kept)), "m1", || {}).expect("filters");
        let kept = String::from_utf8(kept.lock().expect("the buffer").clone()).expect("text");
        assert_eq!(
            kept,
            "[m1 2026-10-08T12:00:00Z INFO  ely_lok::worker] opened\nwarn:ely.links:1:2:a.cxx:9: m1 kept\n"
        );
    }

    #[test]
    fn a_failing_log_still_drains_and_syncs() {
        struct Full;
        impl std::io::Write for Full {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("disk full"))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let stderr = format!(
            "[m1 2026-10-08T12:00:00Z INFO  x] one\n[m1 2026-10-08T12:00:00Z INFO  x] two\n{}\n",
            super::sync_line("m1")
        );
        let synced = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = std::sync::Arc::clone(&synced);
        let answer = move || {
            count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        };
        super::filter(stderr.as_bytes(), Full, "m1", answer).expect("a failing log ends nothing");
        assert_eq!(
            synced.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "the sync line still answers"
        );
    }

    #[test]
    fn each_mark_is_new() {
        let mark = super::mark().expect("a mark");
        assert_eq!(mark.len(), 32);
        assert_ne!(mark, super::mark().expect("another mark"));
    }

    #[test]
    fn a_line_in_another_encoding_stops_nothing() {
        let stderr: &[u8] =
            b"caf\xe9 opened\n[m1 2026-10-08T12:00:00Z ERROR ely_pdf::worker] it broke\n";
        let mut relay = super::relay(stderr, "test", "m1".into(), true);
        assert_eq!(relay.said().error.as_deref(), Some("it broke"));
    }

    #[test]
    fn the_last_lines_are_kept_even_when_they_are_no_records() {
        let stderr: &[u8] = b"[m1 2026-11-03T05:09:10Z ERROR ely_lok::worker] early\r\nfatal runtime error: aborting\r\n";
        let mut relay = super::relay(stderr, "test", "m1".into(), true);
        let said = relay.said();
        assert_eq!(said.error.as_deref(), Some("early"));
        let early = "[m1 2026-11-03T05:09:10Z ERROR ely_lok::worker] early";
        assert_eq!(said.lines, [early, "fatal runtime error: aborting"]);
    }

    #[test]
    fn only_the_last_twenty_lines_are_kept() {
        let stderr: Vec<u8> = (0..25)
            .flat_map(|n| format!("line {n}\n").into_bytes())
            .collect();
        let said = super::relay(std::io::Cursor::new(stderr), "test", "m1".into(), true).said();
        assert_eq!(said.lines.len(), super::KEPT);
        assert_eq!(
            (said.lines.front(), said.lines.back()),
            (Some(&"line 5".into()), Some(&"line 24".into()))
        );
    }

    #[test]
    fn a_patch_log_keeps_its_area_place_and_message() {
        let windows = r"warn:ely.sc.ui:4242:7:C:\lo\sc\source\ui\docshell\externalrefmgr.cxx:2600: m1 external source not read: C:\a b\x.xlsx: 1";
        let message = r"m1 external source not read: C:\a b\x.xlsx: 1";
        assert_eq!(
            kernel(windows),
            Some((
                log::Level::Warn,
                "sc.ui",
                "externalrefmgr.cxx",
                "2600",
                message
            ))
        );
        let unix = "info:ely.writerfilter:9:140245:sw/source/writerfilter/filter/WriterFilter.cxx:310: m1 stays a field";
        assert_eq!(
            kernel(unix),
            Some((
                log::Level::Info,
                "writerfilter",
                "WriterFilter.cxx",
                "310",
                "m1 stays a field"
            ))
        );
    }

    #[test]
    fn only_patch_logs_pass() {
        let others = [
            "warn:sc.ui:1:2:sc/x.cxx:3: an upstream warning",
            "debug:1:2: temporary output",
            "warn:ely.sc.ui:1:2:no place here",
            "error:ely.sc.ui:1:2:x.cxx:3: no such level",
            "warn:ely.sc.ui:pid:2:x.cxx:3: no process number",
            "a cell's text warn:ely.sc.ui:1:2:x.cxx:3: m1 m",
        ];
        for line in others {
            assert_eq!(kernel(line), None, "{line}");
        }
        // A document's line break can start a line like this.
        for forged in ["forged", "m2 forged", "m1x forged", "m1"] {
            assert_eq!(super::marked(forged, "m1"), None, "{forged}");
        }
        assert_eq!(super::marked("m1 read", "m1"), Some("read"));
    }

    static HEARD: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

    struct Heard;

    impl log::Log for Heard {
        fn enabled(&self, _: &log::Metadata) -> bool {
            true
        }

        fn log(&self, record: &log::Record) {
            let line = format!("{} {} {}", record.level(), record.target(), record.args());
            HEARD.lock().expect("the heard log").push(line);
        }

        fn flush(&self) {}
    }

    #[test]
    fn a_patch_log_reaches_the_app_log_and_upstream_lines_do_not() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            log::set_logger(&Heard).expect("no other logger here");
            log::set_max_level(log::LevelFilter::Debug);
        });
        let stderr: &[u8] = b"warn:sc.ui:1:2:sc/x.cxx:3: upstream text\r\ninfo:ely.sc.ui:1:2:sc/x.cxx:3: m1 read 5 bytes\r\n";
        super::relay(stderr, "patch-test", "m1".into(), true).said();
        let heard: Vec<_> = HEARD
            .lock()
            .expect("the heard log")
            .iter()
            .filter(|line| line.contains("patch-test"))
            .cloned()
            .collect();
        assert_eq!(
            heard,
            [
                "DEBUG patch-test native output withheld (1 lines)",
                "INFO patch-test sc.ui (x.cxx:3): read 5 bytes"
            ]
        );
        // A worker without kernel patches passes no such line.
        let patch_line: &[u8] = b"info:ely.sc.ui:1:2:sc/x.cxx:3: m1 read 5 bytes\r\n";
        super::relay(patch_line, "unpatched-test", "m1".into(), false).said();
        let heard: Vec<_> = HEARD
            .lock()
            .expect("the heard log")
            .iter()
            .filter(|line| line.contains("unpatched-test"))
            .cloned()
            .collect();
        assert_eq!(
            heard,
            ["DEBUG unpatched-test native output withheld (1 lines)"]
        );
        // Unmarked: said, without a word from the line.
        let forged: &[u8] = b"warn:ely.sc.ui:1:2:sc/x.cxx:3: secret text\r\n";
        super::relay(forged, "unmarked-test", "m1".into(), true).said();
        let heard: Vec<_> = HEARD
            .lock()
            .expect("the heard log")
            .iter()
            .filter(|line| line.contains("unmarked-test"))
            .cloned()
            .collect();
        assert_eq!(heard.len(), 1, "{heard:?}");
        assert!(
            heard[0].starts_with(
                "WARN unmarked-test kernel log line without this worker's mark withheld (1 lines)"
            ) && !heard[0].contains("secret"),
            "{heard:?}"
        );
    }
}
