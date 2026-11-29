//! A worker's stderr, carried into the app's log.

use std::{
    collections::VecDeque,
    io::{BufRead as _, BufReader, Read},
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
/// A crashing worker's line before its stack, written whole.
pub const STACK_BEGINS: &str = "\n[fatal ERROR ely_lok::worker::fatal] native stack follows\n";
/// Its line after the stack, written whole.
pub const STACK_ENDS: &str = "\n[fatal ERROR ely_lok::worker::fatal] native stack ends\n";
/// The most frames a worker prints.
pub const FRAMES: usize = 64;

impl Relay {
    /// After the worker exits: what it said last.
    pub fn said(&mut self) -> Said {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        self.last.lock().expect("the relay lock").clone()
    }
}

/// Logs the worker's own records; engine text stays out.
pub fn relay(stderr: impl Read + Send + 'static, who: &'static str) -> Relay {
    let last = Arc::new(Mutex::new(Said::default()));
    let kept = Arc::clone(&last);
    let thread = std::thread::spawn(move || {
        // Frames still due after the worker said a stack follows.
        let (mut withheld, mut due) = (0u64, 0usize);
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
            let record = parse(line);
            {
                let mut said = kept.lock().expect("the relay lock");
                if said.lines.len() == KEPT {
                    said.lines.pop_front();
                }
                said.lines.push_back(line.to_string());
                // The stack's bounds are no failure reason.
                let bound = line == STACK_BEGINS.trim() || line == STACK_ENDS.trim();
                if let Some((log::Level::Error, _, message)) = record.filter(|_| !bound) {
                    said.error = Some(message.to_string());
                }
            }
            if line == STACK_BEGINS.trim() {
                due = FRAMES;
            } else if line == STACK_ENDS.trim() {
                due = 0;
            }
            match (record, kernel(line)) {
                (Some((level, target, message)), _) => {
                    log::log!(target: target, level, "{message}")
                }
                (None, Some((level, area, file, number, message))) => {
                    log::log!(target: who, level, "{area} ({file}:{number}): {message}")
                }
                // A crash stack names code, never documents.
                (None, None) if due > 0 && frame(line) => {
                    due -= 1;
                    log::error!(target: who, "{line}")
                }
                (None, None) => {
                    withheld += 1;
                    log::debug!(target: who, "native output withheld ({withheld} lines)");
                }
            }
        }
    });
    Relay { last, thread: Some(thread) }
}

/// `[time LEVEL target] message`, as env_logger writes it.
fn parse(line: &str) -> Option<(log::Level, &str, &str)> {
    let (head, message) = line.strip_prefix('[')?.split_once("] ")?;
    let mut words = head.split_whitespace();
    let (_, level, target) = (words.next()?, words.next()?, words.next()?);
    Some((level.parse().ok()?, target, message))
}

/// `warn:ely.area:pid:tid:path:line: message`, from kernel patch 0100.
fn kernel(line: &str) -> Option<(log::Level, &str, &str, &str, &str)> {
    let (level, rest) = line.split_once(":ely.")?;
    let level = match level {
        "info" => log::Level::Info,
        "warn" => log::Level::Warn,
        _ => return None,
    };
    let mut fields = rest.splitn(4, ':');
    let (area, pid, tid, rest) = (fields.next()?, fields.next()?, fields.next()?, fields.next()?);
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

/// A backtrace_symbols_fd line, as macOS or glibc writes it.
fn frame(line: &str) -> bool {
    apple(line) || glibc(line)
}

/// `3   ely-lok-worker   0x0001 symbol + 12`.
fn apple(line: &str) -> bool {
    let mut words = line.split_whitespace();
    words.next().is_some_and(|n| n.parse::<u32>().is_ok())
        && words.next().is_some()
        && words.next().is_some_and(|address| address.starts_with("0x"))
}

/// `/lib/x.so(symbol+0x6b) [0x7f1d]`, `x(+0x2f) [0x55f0]` or `[0x55f0]`.
fn glibc(line: &str) -> bool {
    let hex = |text: &str| text.strip_prefix("0x").is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_hexdigit()));
    let Some((head, address)) = line.strip_suffix(']').and_then(|rest| rest.rsplit_once('[')) else {
        return false;
    };
    let head = head.trim_end();
    if !hex(address) || head.is_empty() {
        return hex(address);
    }
    let call = head.strip_suffix(')').and_then(|head| head.rsplit_once('(')).map(|(_, call)| call);
    // glibc writes `-0x` for an address before the symbol.
    call.is_some_and(|call| call.is_empty() || call.rsplit_once(['+', '-']).is_some_and(|(_, offset)| hex(offset)))
}

#[cfg(test)]
mod tests {
    use super::{frame, kernel, parse};

    #[test]
    fn a_record_keeps_its_level_and_target() {
        let line = "[2026-10-08T12:00:00Z WARN  ely_lok::worker] request failed";
        assert_eq!(parse(line), Some((log::Level::Warn, "ely_lok::worker", "request failed")));
        assert_eq!(parse("warning: syntax error: unknown keyword: 'Zq'"), None);
    }

    #[test]
    fn a_line_in_another_encoding_stops_nothing() {
        let stderr: &[u8] = b"caf\xe9 opened\n[2026-10-08T12:00:00Z ERROR ely_pdf::worker] it broke\n";
        let mut relay = super::relay(stderr, "test");
        assert_eq!(relay.said().error.as_deref(), Some("it broke"));
    }

    #[test]
    fn the_last_lines_are_kept_even_when_they_are_no_records() {
        let stderr: &[u8] = b"[2026-11-03T05:09:10Z ERROR ely_lok::worker] early\r\nfatal runtime error: aborting\r\n";
        let mut relay = super::relay(stderr, "test");
        let said = relay.said();
        assert_eq!(said.error.as_deref(), Some("early"));
        let early = "[2026-11-03T05:09:10Z ERROR ely_lok::worker] early";
        assert_eq!(said.lines, [early, "fatal runtime error: aborting"]);
    }

    #[test]
    fn only_the_last_twenty_lines_are_kept() {
        let stderr: Vec<u8> = (0..25).flat_map(|n| format!("line {n}\n").into_bytes()).collect();
        let said = super::relay(std::io::Cursor::new(stderr), "test").said();
        assert_eq!(said.lines.len(), super::KEPT);
        assert_eq!((said.lines.front(), said.lines.back()), (Some(&"line 5".into()), Some(&"line 24".into())));
    }

    #[test]
    fn a_patch_log_keeps_its_area_place_and_message() {
        let windows = r"warn:ely.sc.ui:4242:7:C:\lo\sc\source\ui\docshell\externalrefmgr.cxx:2600: external source not read: C:\a b\x.xlsx: 1";
        let message = r"external source not read: C:\a b\x.xlsx: 1";
        assert_eq!(kernel(windows), Some((log::Level::Warn, "sc.ui", "externalrefmgr.cxx", "2600", message)));
        let unix = "info:ely.writerfilter:9:140245:sw/source/writerfilter/filter/WriterFilter.cxx:310: stays a field";
        assert_eq!(kernel(unix), Some((log::Level::Info, "writerfilter", "WriterFilter.cxx", "310", "stays a field")));
    }

    #[test]
    fn only_patch_logs_pass() {
        let others = [
            "warn:sc.ui:1:2:sc/x.cxx:3: an upstream warning",
            "debug:1:2: temporary output",
            "warn:ely.sc.ui:1:2:no place here",
            "error:ely.sc.ui:1:2:x.cxx:3: no such level",
            "warn:ely.sc.ui:pid:2:x.cxx:3: no process number",
            "a cell's text warn:ely.sc.ui:1:2:x.cxx:3: m",
        ];
        for line in others {
            assert_eq!(kernel(line), None, "{line}");
        }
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

    /// The lines relayed under `who`.
    fn heard(stderr: &'static [u8], who: &'static str) -> Vec<String> {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            log::set_logger(&Heard).expect("no other logger here");
            log::set_max_level(log::LevelFilter::Debug);
        });
        super::relay(stderr, who).said();
        HEARD.lock().expect("the heard log").iter().filter(|line| line.contains(who)).cloned().collect()
    }

    #[test]
    fn a_patch_log_reaches_the_app_log_and_upstream_lines_do_not() {
        let stderr: &[u8] = b"warn:sc.ui:1:2:sc/x.cxx:3: upstream text\r\ninfo:ely.sc.ui:1:2:sc/x.cxx:3: read 5 bytes\r\n";
        let heard = heard(stderr, "patch-test");
        assert_eq!(heard, ["DEBUG patch-test native output withheld (1 lines)", "INFO patch-test sc.ui (x.cxx:3): read 5 bytes"]);
    }

    /// Lines from a real SIGSEGV on Linux (R27.18, Omarchy).
    const GLIBC: [&str; 5] = [
        "/opt/ely/program/libmergedlo.so(_ZN11Application7ExecuteEv+0x6b) [0x7f1d7c3f41eb]",
        "/opt/ely/program/libmergedlo.so(+0x20f7dd2) [0x7f1d7b0f7dd2]",
        "/usr/lib/libc.so.6(__libc_start_main+0x89) [0x7f1d84e278b9]",
        "/opt/ely/program/libmergedlo.so(_ZN3foo3barEv-0x10) [0x7f1d7c3f41db]",
        "[0x55f0a572b825]",
    ];

    #[test]
    fn stack_frames_pass_and_engine_text_does_not() {
        assert!(frame("3   ely-lok-worker    0x0000000104f3c960 report + 52"));
        for line in GLIBC {
            assert!(frame(line), "{line}");
        }
        let text = [
            "syntax error: unknown keyword: 'ZqxPrivate42'",
            "a cell's text (see note) [0xZZ]",
            "Budget (total+12) [0x1f]",
            "x(y+0x) [0x1]",
            "[]",
        ];
        for line in text {
            assert!(!frame(line), "{line}");
        }
    }

    /// `lines` as a worker's stderr, one per line.
    fn stderr(lines: &[&str]) -> &'static [u8] {
        lines.iter().map(|line| format!("{line}\n")).collect::<String>().leak().as_bytes()
    }

    const ONE: &str = "/opt/ely/program/libmergedlo.so(_ZN11Application7ExecuteEv+0x6b) [0x7f1d7c3f41eb]";
    const TWO: &str = "/usr/lib/libc.so.6(+0x27781) [0x7f1d84e27781]";

    #[test]
    fn a_linux_crash_stack_reaches_the_app_log() {
        // A half line first; the worker ends it.
        let lines = ["half", super::STACK_BEGINS.trim(), ONE, "Some engine text", TWO, super::STACK_ENDS.trim(), "x(+0x1) [0x1]"];
        let heard = heard(stderr(&lines), "stack-test");
        assert_eq!(heard, [
            "DEBUG stack-test native output withheld (1 lines)",
            &format!("ERROR stack-test {ONE}"),
            "DEBUG stack-test native output withheld (2 lines)",
            &format!("ERROR stack-test {TWO}"),
            "DEBUG stack-test native output withheld (3 lines)",
        ]);
    }

    #[test]
    fn only_the_workers_own_line_opens_a_stack() {
        let lines = [
            "Budget total (note+0x12) [0x1f]",
            "[t INFO ely_lok::worker::fatal] native stack follows",
            "[t ERROR other] native stack follows",
            "[fatal ERROR ely_lok::worker::fatal] native stack follows ",
            ONE,
        ];
        let heard = heard(stderr(&lines), "shape-test");
        assert!(!heard.iter().any(|line| line.starts_with("ERROR")), "{heard:?}");
    }

    #[test]
    fn a_stack_holds_at_most_its_frames() {
        let mut lines = vec![super::STACK_BEGINS.trim().to_string()];
        lines.extend((0..=super::FRAMES).map(|at| format!("/lib/x.so(+0x{at:x}) [0x{at:x}]")));
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let heard = heard(stderr(&lines), "cap-test");
        assert_eq!(heard.iter().filter(|line| line.starts_with("ERROR")).count(), super::FRAMES);
    }

    #[test]
    fn each_bound_is_one_atomic_write_with_its_own_line() {
        for bound in [super::STACK_BEGINS, super::STACK_ENDS] {
            // POSIX keeps pipe writes up to 512 bytes whole.
            assert!(bound.len() <= 512 && bound.starts_with('\n') && bound.ends_with('\n'), "{bound:?}");
        }
    }

    #[test]
    fn the_stack_bounds_never_hide_the_last_error() {
        let lines = ["[t ERROR ely_lok::worker] the real reason", super::STACK_BEGINS.trim(), ONE, super::STACK_ENDS.trim()];
        let said = super::relay(stderr(&lines), "reason-test").said();
        assert_eq!(said.error.as_deref(), Some("the real reason"));
    }
}