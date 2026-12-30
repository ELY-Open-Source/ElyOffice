use std::{
    fs::{self, File, OpenOptions},
    io::{self, IsTerminal as _, Read as _, Seek as _, SeekFrom, Write},
    panic,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use anyhow::{Context, Result};
use env_logger::{Builder, Env, Logger, Target};
use log::{Level, Log, Metadata, Record};

use crate::{AppId, data_dir, lock::FileLock};

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();

/// A log trimmed as it grows: faults repeat endlessly (#306).
struct Capped {
    file: File,
    lock_path: PathBuf,
    /// Open between lines; none once letting go failed.
    lock: Option<File>,
    cap: u64,
}

impl Capped {
    fn open(path: PathBuf, cap: u64) -> io::Result<Self> {
        // Windows cannot trim through an append-only handle.
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)?;
        Ok(Self {
            file,
            lock_path: lock_of(&path),
            lock: None,
            cap,
        })
    }

    /// Adds one line, cut if too long, trimming first.
    fn add(&mut self, buf: &[u8]) -> io::Result<()> {
        let mut end = buf.len().min(self.cap as usize / 2 - 1);
        // Back to where a UTF-8 character starts.
        while end > 0 && buf.get(end).is_some_and(|byte| byte & 0xC0 == 0x80) {
            end -= 1;
        }
        if self.file.metadata()?.len() + end as u64 >= self.cap {
            trim(&mut self.file, self.cap)?;
        }
        self.file.seek(SeekFrom::End(0))?;
        self.file.write_all(&buf[..end])?;
        if end < buf.len() {
            self.file.write_all(b"\n")?;
        }
        Ok(())
    }
}

impl Write for Capped {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let lock = match self.lock.take() {
            Some(lock) => lock,
            None => OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(false)
                .open(&self.lock_path)?,
        };
        lock.lock()?;
        let added = self.add(buf);
        // Closing a handle that kept its lock lets go.
        if lock.unlock().is_ok() {
            self.lock = Some(lock);
        }
        added?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

struct Tee(Capped);

impl Write for Tee {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write_all(buf)?;
        io::stderr().write_all(buf)?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()?;
        io::stderr().flush()
    }
}

/// The HTTP library logs raw bytes, tokens too.
struct Private(Logger);

fn wire(meta: &Metadata) -> bool {
    let target = meta.target();
    let http = target == "ureq" || target.starts_with("ureq::") || target.starts_with("ureq_proto");
    http && meta.level() > Level::Info
}

/// Picks quote labels: documents' fonts, styles, words, contacts too.
const PICKERS: [&str; 5] = [
    "ely_core::forms::combobox",
    "ely_core::forms::select",
    "ely_core::forms::tags",
    "ely_core::menus::menu",
    "ely_editor::hints",
];

fn quoted(meta: &Metadata) -> bool {
    PICKERS.contains(&meta.target()) && meta.level() >= Level::Info
}

/// html5ever says foster parenting is missing; it is not.
fn stale(record: &Record) -> bool {
    record.target() == "html5ever::tree_builder"
        && record.args().as_str() == Some("foster parenting not implemented")
}

impl Log for Private {
    fn enabled(&self, meta: &Metadata) -> bool {
        !wire(meta) && !quoted(meta) && self.0.enabled(meta)
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) && !stale(record) {
            self.0.log(record);
        }
    }

    fn flush(&self) {
        self.0.flush();
    }
}

/// The file logging writes to; none until `init` succeeds.
pub fn path() -> Option<&'static Path> {
    LOG_PATH.get().map(PathBuf::as_path)
}

/// zbus logs each bus call at info: noise.
const DEFAULT: &str = "info,zbus=warn";

/// Past this a log keeps only its newer half (§18.3).
const LOG_CAP: u64 = 8 * 1024 * 1024;

/// Held to write, trim or clear the log at `path`.
pub(crate) fn lock_of(path: &Path) -> PathBuf {
    path.with_extension("lock")
}

/// Trims the log at `path` if it is past `cap`.
fn trimmed(path: &Path, cap: u64) -> std::io::Result<()> {
    let _held = FileLock::take(&lock_of(path))?;
    let mut file = match OpenOptions::new().read(true).write(true).open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if file.metadata()?.len() <= cap {
        return Ok(());
    }
    trim(&mut file, cap)
}

/// Keeps a log's last half cap, from a whole line.
fn trim(file: &mut File, cap: u64) -> io::Result<()> {
    let length = file.metadata()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(cap / 2)))?;
    let mut tail = Vec::new();
    file.take(cap / 2).read_to_end(&mut tail)?;
    let whole = tail
        .iter()
        .position(|b| *b == b'\n')
        .map_or(tail.len(), |n| n + 1);
    file.set_len(0)?;
    file.seek(SeekFrom::Start(0))?;
    file.write_all(&tail[whole..])
}

/// Milliseconds in each stamp: the bench times by them.
fn built(builder: &mut Builder, target: Target) -> Logger {
    builder.format_timestamp_millis().target(target).build()
}

/// Logs to a file and terminal stderr. `ELY_LOG` sets level.
pub fn init(app: AppId) -> Result<()> {
    init_in(app, &data_dir(app)?)
}

pub fn init_in(app: AppId, dir: &Path) -> Result<()> {
    init_at(app.name(), &dir.join("ely.log"))
}

/// Logs program `name` to `path`, trimmed.
pub fn init_at(name: &str, path: &Path) -> Result<()> {
    let dir = path
        .parent()
        .with_context(|| format!("{} has no folder", path.display()))?;
    fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    trimmed(path, LOG_CAP).with_context(|| format!("cannot trim {}", path.display()))?;
    attach(name, path.to_path_buf())
}

/// Logs into `app`'s log beside its running copy.
pub fn join(app: AppId) -> Result<()> {
    let dir = data_dir(app)?;
    fs::create_dir_all(&dir).with_context(|| format!("cannot create {}", dir.display()))?;
    attach(app.name(), dir.join("ely.log"))
}

/// A log of its own, trimmed, for appending.
pub fn kept(path: &Path) -> io::Result<File> {
    trimmed(path, LOG_CAP).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("cannot trim {}: {error}", path.display()),
        )
    })?;
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("cannot open {}: {error}", path.display()),
            )
        })
}

fn attach(name: &str, path: PathBuf) -> Result<()> {
    let file = Capped::open(path.clone(), LOG_CAP)
        .with_context(|| format!("cannot open {}", path.display()))?;
    // A pipe nobody drains would block each line (#259).
    let sink: Box<dyn Write + Send> = match io::stderr().is_terminal() {
        true => Box::new(Tee(file)),
        false => Box::new(file),
    };
    let logger = built(
        &mut Builder::from_env(Env::new().filter_or("ELY_LOG", DEFAULT)),
        Target::Pipe(sink),
    );
    let level = logger.filter();
    log::set_boxed_logger(Box::new(Private(logger))).context("a logger is already set")?;
    log::set_max_level(level);
    LOG_PATH.set(path).expect("the logger was set once");

    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        log::error!("panic: {info}");
        previous(info);
    }));
    log::info!("{name} {} started", env!("CARGO_PKG_VERSION"));
    Ok(())
}

#[cfg(test)]
mod trim_tests {
    #[test]
    fn a_running_log_stays_under_its_cap() {
        use std::io::Write as _;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ely.log");
        let mut log = super::Capped::open(path.clone(), 1000).unwrap();
        for n in 0..1000 {
            log.write_all(format!("line {n:03}\n").as_bytes()).unwrap();
            assert!(std::fs::metadata(&path).unwrap().len() <= 1000);
        }
        let kept = std::fs::read_to_string(&path).unwrap();
        assert!(
            kept.starts_with("line ") && kept.ends_with("line 999\n"),
            "{kept}"
        );
    }

    #[test]
    fn a_log_moved_aside_stays_capped_and_its_successor_whole() {
        use std::io::Write as _;
        let dir = tempfile::tempdir().unwrap();
        let (path, aside) = (dir.path().join("ely.log"), dir.path().join("old"));
        let mut log = super::Capped::open(path.clone(), 1000).unwrap();
        std::fs::rename(&path, &aside).unwrap();
        let successor = "theirs\n".repeat(400);
        std::fs::write(&path, &successor).unwrap();
        for _ in 0..5000 {
            log.write_all(b"ours\n").unwrap();
        }
        assert!(std::fs::metadata(&aside).unwrap().len() <= 1000);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), successor);
    }

    #[test]
    fn a_log_that_cannot_be_trimmed_stops_growing() {
        use std::io::Write as _;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ely.log");
        let mut log = super::Capped::open(path.clone(), 1000).unwrap();
        log.file = std::fs::File::options().write(true).open(&path).unwrap();
        let refused = (0..1000)
            .filter(|_| log.write_all(b"a line\n").is_err())
            .count();
        assert!(refused > 0);
        assert!(std::fs::metadata(&path).unwrap().len() <= 1000);
    }

    #[test]
    fn a_line_after_a_dropped_lock_handle_goes_in_and_lets_go() {
        use std::io::Write as _;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ely.log");
        let mut log = super::Capped::open(path.clone(), 1000).unwrap();
        log.write_all(b"one\n").unwrap();
        drop(log.lock.take().expect("open between lines"));
        log.write_all(b"two\n").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "one\ntwo\n");
        let free = crate::lock::FileLock::try_take(&super::lock_of(&path)).unwrap();
        assert!(free.is_some(), "nothing holds it between lines");
    }

    #[test]
    fn one_line_past_the_cap_is_cut() {
        use std::io::Write as _;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ely.log");
        let mut log = super::Capped::open(path.clone(), 1000).unwrap();
        log.write_all(&[b'x'; 5000]).unwrap();
        log.write_all(b"next\n").unwrap();
        let kept = std::fs::read_to_string(&path).unwrap();
        assert!(kept.len() <= 1000 && kept.ends_with("x\nnext\n"), "{kept}");
        for lead in ["", "a", "ab"] {
            let long = format!("{lead}{}\n", "中".repeat(400));
            log.write_all(long.as_bytes()).unwrap();
            let kept = std::fs::read_to_string(&path).expect("whole characters");
            assert!(kept.len() <= 1000 && kept.ends_with("中\n"), "{kept}");
        }
    }

    #[test]
    fn a_line_waits_for_a_clear_and_brings_nothing_back() {
        use std::io::Write as _;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ely.log");
        std::fs::write(&path, "cleared\n".repeat(125)).unwrap();
        let mut log = super::Capped::open(path.clone(), 1000).unwrap();
        let clearing = crate::lock::FileLock::take(&super::lock_of(&path)).unwrap();
        let (says, said) = std::sync::mpsc::channel();
        let writer = std::thread::spawn(move || {
            log.write_all(b"after\n").unwrap();
            says.send(()).unwrap();
        });
        let early = said.recv_timeout(std::time::Duration::from_millis(200));
        assert!(early.is_err(), "the line waits");
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_len(0).unwrap();
        drop(clearing);
        writer.join().unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "after\n");
    }

    #[cfg(unix)]
    #[test]
    fn a_huge_log_is_trimmed_without_reading_it_whole() {
        use std::io::Write as _;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ely.log");
        let huge = std::fs::File::create(&path).unwrap();
        huge.set_len(200 << 30).unwrap();
        let mut log = std::fs::File::options().append(true).open(&path).unwrap();
        log.write_all(b"\nlast\n").unwrap();
        super::trimmed(&path, 1000).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "last\n");
    }

    #[test]
    fn a_long_log_keeps_its_newer_half_from_a_line() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ely.log");
        let lines: String = (0..200).map(|n| format!("line {n:03}\n")).collect();
        std::fs::write(&path, &lines).unwrap();
        super::trimmed(&path, 1000).unwrap();
        let kept = std::fs::read_to_string(&path).unwrap();
        assert!(
            kept.len() <= 500 && kept.starts_with("line ") && kept.ends_with("line 199\n"),
            "{kept}"
        );
        super::trimmed(&path, 1000).unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            kept,
            "a short log stays"
        );
    }
}

#[cfg(test)]
mod filter_tests {
    use std::{
        io::Write,
        sync::{Arc, Mutex},
    };

    use env_logger::{Builder, Target};
    use log::{Level, Log, Record};

    #[derive(Clone, Default)]
    struct Shared(Arc<Mutex<Vec<u8>>>);

    impl Write for Shared {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn logged(target: &str, level: Level, args: std::fmt::Arguments) -> String {
        let out = Shared::default();
        let logger = super::built(
            Builder::new().filter_level(log::LevelFilter::Trace),
            Target::Pipe(Box::new(out.clone())),
        );
        let record = Record::builder()
            .target(target)
            .level(level)
            .args(args)
            .build();
        super::Private(logger).log(&record);
        String::from_utf8(out.0.lock().unwrap().clone()).unwrap()
    }

    #[test]
    fn a_stale_html5ever_claim_stays_out_and_others_stay_in() {
        let tree = "html5ever::tree_builder";
        let stale = logged(
            tree,
            Level::Warn,
            format_args!("foster parenting not implemented"),
        );
        assert!(stale.is_empty(), "{stale}");
        let other = logged(tree, Level::Warn, format_args!("something else"));
        assert!(other.contains("something else"), "{other}");
        let wire = logged("ureq::unit", Level::Debug, format_args!("bytes"));
        assert!(wire.is_empty(), "{wire}");
    }

    #[test]
    fn picker_values_stay_out_and_their_warnings_stay_in() {
        let pickers = [
            "ely_core::forms::combobox",
            "ely_core::forms::select",
            "ely_core::forms::tags",
            "ely_core::menus::menu",
            "ely_editor::hints",
        ];
        assert_eq!(pickers, super::PICKERS);
        for picker in pickers {
            for level in [Level::Info, Level::Debug] {
                let line = logged(picker, level, format_args!("shows \"宋体\""));
                assert!(line.is_empty(), "{picker} {level}: {line}");
            }
            let warned = logged(picker, Level::Warn, format_args!("a fault"));
            assert!(warned.contains("a fault"), "{picker}: {warned}");
        }
        for other in ["ely_core::forms::slider", "ely_core::menus::bar"] {
            let line = logged(other, Level::Info, format_args!("moved"));
            assert!(line.contains("moved"), "{other}: {line}");
        }
    }

    #[test]
    fn by_default_bus_calls_stay_out_and_the_apps_stay_in() {
        let logger = super::built(Builder::new().parse_filters(super::DEFAULT), Target::Stderr);
        let at = |target, level| {
            logger.enabled(&log::Metadata::builder().target(target).level(level).build())
        };
        assert!(!at("zbus::object_server", Level::Info), "a bus call");
        assert!(at("zbus::proxy", Level::Warn), "a bus warning");
        assert!(at("ely_mail::syncing", Level::Info), "an app line");
    }

    #[test]
    fn a_line_is_stamped_to_the_millisecond() {
        let line = logged("ely", Level::Info, format_args!("ready"));
        let stamp = line.trim_start_matches('[').split(' ').next().unwrap();
        let fraction = stamp
            .trim_end_matches('Z')
            .rsplit_once('.')
            .map(|(_, ms)| ms);
        assert!(
            fraction.is_some_and(|ms| ms.len() == 3 && ms.bytes().all(|b| b.is_ascii_digit())),
            "{line}"
        );
    }
}
