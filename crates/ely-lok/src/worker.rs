use std::{
    io::{self, Write},
    path::Path,
    sync::Mutex,
};

use crate::endpoint::Inbound;
use crate::ffi::{Document, Lok};
use crate::ipc::{self, Pack, Unpack, tag};

mod asked;
pub(crate) mod closing;
mod complete;
mod events;
#[cfg(unix)]
mod fatal;
mod history;
#[cfg(windows)]
mod holders;
mod input;
#[cfg(windows)]
mod messages;
mod pasted;
mod revision;
mod save;
mod slides;
mod stages;
mod stall;
mod teardown;
mod text;
mod waits;
#[cfg(windows)]
use messages::serve;
#[cfg(target_os = "linux")]
mod unipoll;
#[cfg(target_os = "linux")]
use unipoll::serve;

/// English kernel, desktop hints; macros stay off (LOK-11).
const LOAD_OPTIONS: &str = "Language=en-US,DeviceFormFactor=desktop";

/// The worker's whole life: init, serve frames, die on shutdown.
pub fn run(
    install: &str,
    profile_dir: &str,
    input: Inbound,
    output: impl Write + Send + 'static,
) -> io::Result<()> {
    set_output(Box::new(output));
    stages::begin();
    let profile_dir = dunce::canonicalize(profile_dir)?;
    let profile_url = profile_url_of(&profile_dir);
    let _ = teardown::PROFILE.set(profile_dir.clone());
    #[cfg(windows)]
    messages::unaware()?;
    let lok = Lok::hook(Path::new(install), &profile_url)?;
    stages::step("kernel hooked", false);
    #[cfg(unix)]
    fatal::watch(&profile_dir);
    log::info!("lok-worker: up, profile {}", profile_dir.display());
    serve(lok, input)
}

#[cfg(target_os = "macos")]
fn serve(lok: Lok, input: Inbound) -> io::Result<()> {
    let lok = Box::leak(Box::new(lok));
    pin(lok);
    closing::watch()?;
    lok.register_callback(asked::on_kit);
    lok.register_any_input(waiting);
    unsafe { gcd::dispatch_async_f(gcd::main_queue(), std::ptr::null_mut(), mark_pumping) };
    std::thread::spawn(move || reader(input));
    std::thread::spawn(events::push);
    // Aqua never polls: GCD brings the requests.
    extern "C" fn poll(_: *mut std::ffi::c_void, _: i32) -> i32 {
        0
    }
    extern "C" fn wake(_: *mut std::ffi::c_void) {}
    lok.run_loop(Some(poll), Some(wake));
    Ok(())
}

/// Requests queued for the main thread and not yet answered.
#[cfg(target_os = "macos")]
static PENDING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Lets idle jobs yield to a waiting request.
#[cfg(target_os = "macos")]
extern "C" fn waiting(_: *mut std::ffi::c_void, _: i32) -> bool {
    PENDING.load(std::sync::atomic::Ordering::SeqCst) > 0 || waits::any()
}

/// The queue's first drained block.
#[cfg(target_os = "macos")]
extern "C" fn mark_pumping(_: *mut std::ffi::c_void) {
    PUMPING.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Set once the main queue drains its first block.
#[cfg(target_os = "macos")]
static PUMPING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The queue's last drained block.
#[cfg(target_os = "macos")]
extern "C" fn quit_block(_: *mut std::ffi::c_void) {
    log::info!("lok-worker: quit on drained queue");
    teardown::teardown(0);
}

#[cfg(target_os = "macos")]
fn reader(mut input: Inbound) {
    while !PUMPING.load(std::sync::atomic::Ordering::SeqCst) {
        std::thread::yield_now();
    }
    loop {
        match next_frame(&mut input) {
            Ok(Some((tag, _, payload))) if waits::noted(tag, &payload) => {}
            Ok(Some((tag, id, payload))) => {
                let request = Box::into_raw(Box::new((tag, id, payload)));
                PENDING.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                unsafe {
                    gcd::dispatch_async_f(gcd::main_queue(), request.cast(), handle);
                }
            }
            Ok(None) => {
                log::info!("lok-worker: the app closed its connection");
                teardown::deadline();
                unsafe {
                    gcd::dispatch_async_f(gcd::main_queue(), std::ptr::null_mut(), quit_block);
                }
                return;
            }
            Err(error) => {
                log::warn!("lok-worker: frame read failed: {error}");
                quit(1);
            }
        }
    }
}

#[cfg(target_os = "macos")]
extern "C" fn handle(context: *mut std::ffi::c_void) {
    let (tag, id, payload) = *unsafe { Box::from_raw(context.cast::<(u8, u64, Vec<u8>)>()) };
    let lok = unsafe { &*LOK.load(std::sync::atomic::Ordering::SeqCst) };
    PENDING.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    answer(lok, tag, id, &payload);
}

/// The pinned kit, for callbacks.
fn lok() -> &'static Lok {
    unsafe { &*LOK.load(std::sync::atomic::Ordering::SeqCst) }
}

static LOK: std::sync::atomic::AtomicPtr<Lok> =
    std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

#[cfg(target_os = "macos")]
mod gcd {
    use std::ffi::c_void;
    unsafe extern "C" {
        static _dispatch_main_q: c_void;
        pub fn dispatch_async_f(
            queue: *mut c_void,
            context: *mut c_void,
            work: extern "C" fn(*mut c_void),
        );
    }
    /// The main queue: the header's macro target.
    pub fn main_queue() -> *mut c_void {
        unsafe { &_raw as *const c_void as *mut c_void }
    }
    use _dispatch_main_q as _raw;
}

/// Handles one frame and writes its answer.
fn answer(lok: &Lok, tag: u8, id: u64, payload: &[u8]) {
    let mut out = output();
    if tag == tag::SHUTDOWN {
        let outcome = teardown::teardown_work();
        let (reply_tag, body) = match &outcome {
            Ok(()) => (tag::OK, Vec::new()),
            Err(error) => (tag::ERR, Pack::new().str(&error.to_string()).bytes()),
        };
        let _ = ipc::write_frame(&mut *out, reply_tag, id, &body);
        log::info!("lok-worker: shutdown");
        quit(if outcome.is_ok() { 0 } else { 1 });
    }
    // Sampled before an edit can invalidate the layout.
    if !matches!(tag, tag::LOAD | tag::IMPORT) {
        stall::check(queued());
    }
    // Bumped first: events it causes carry the new revision.
    let edited = revision::bump(tag, payload);
    let typed = edited.filter(|_| stall::edits(tag, payload));
    let mut unpack = Unpack::new(payload);
    let unpack = &mut unpack;
    let outcome = match tag {
        tag::BUILD_ID => Ok(Pack::new().str(&lok.build_id()).bytes()),
        tag::LOAD => unpack
            .str()
            .and_then(|url| Ok((url, unpack.str()?)))
            .and_then(|(url, password)| load(lok, &url, password, ""))
            .and_then(loaded),
        tag::IMPORT => text::import(lok, unpack).and_then(loaded),
        tag::EXPORT_TEXT => text::export(unpack).map(|()| Vec::new()),
        tag::DOC_SIZE => unpack
            .u64()
            .and_then(|id| Ok((with_doc(id, |doc| doc.size())?, crate::events::zoom(id))))
            .map(|((width, height), (pixels, twips))| {
                // The scale the kernel measured at; 0 if never set.
                let pack = Pack::new().i64(width).i64(height);
                pack.i64(i64::from(pixels)).i64(i64::from(twips)).bytes()
            }),
        tag::SAVE_AS => save::save(unpack).map(|()| Vec::new()),
        tag::EXPORT_PDF => save::export_pdf(unpack).map(|()| Vec::new()),
        tag::CLOSE_DOC => unpack.u64().map(|id| {
            close(id);
            Vec::new()
        }),
        tag::EXPECT => revision::expect(unpack),
        tag::REVISION => revision::current(unpack),
        tag::SHOWN => revision::shown(unpack),
        tag::PAGE => revision::page(unpack),
        tag::PAINT_TILE => input::painted(unpack),
        tag::PAINT_PART => input::part_painted(unpack),
        tag::SLIDE_LAYERS => slides::slide_layers(unpack),
        tag::SLIDE_LAYER => slides::slide_layer(unpack),
        tag::SLIDE_IDS => slides::slide_ids(unpack),
        tag::VERIFY => unpack
            .str()
            .and_then(|url| verify(lok, &url))
            .map(|count| Pack::new().u64(count).bytes()),
        tag::RUN_MACRO => unpack.str().and_then(|url| {
            if dev_mode() && cfg!(debug_assertions) {
                Ok(Pack::new().u64(lok.run_macro(&url) as u64).bytes())
            } else {
                Err(io::Error::other("run_macro is a dev-only probe"))
            }
        }),
        tag::DELETE_READ => match dev_mode() && cfg!(debug_assertions) {
            true => input::delete_read(unpack),
            false => Err(io::Error::other("delete_read is a dev-only probe")),
        },
        tag::TIMED_WAITS => match dev_mode() && cfg!(debug_assertions) {
            true => Ok(Pack::new().u64(crate::events::timed_waits()).bytes()),
            false => Err(io::Error::other("timed_waits is a dev-only probe")),
        },
        tag::POST_KEY => input::key(unpack),
        tag::TURN => input::turn(unpack),
        tag::POST_MOUSE => input::mouse(unpack),
        tag::GRAPHIC => input::graphic(unpack),
        tag::POST_TEXT => input::text(unpack),
        tag::POST_UNO => input::uno(unpack),
        tag::COPY => input::copy(unpack),
        tag::PASTE => input::paste(unpack),
        tag::CUT => input::cut(unpack),
        tag::VALUES => input::values(unpack),
        tag::PAGES => unpack
            .u64()
            .and_then(|id| with_doc(id, |doc| doc.page_rects()))
            .and_then(|rects| rects)
            .map(|rects| Pack::new().str(&rects).bytes()),
        tag::SHEETS => unpack
            .u64()
            .and_then(|id| with_doc(id, sheets))
            .and_then(|sheets| sheets),
        tag::SHOW_SHEET => unpack
            .u64()
            .and_then(|id| Ok((id, unpack.u64()?)))
            .and_then(|(id, part)| {
                let part = i32::try_from(part).map_err(io::Error::other)?;
                with_doc(id, |doc| {
                    let before = doc.part();
                    doc.set_part(part);
                    // Calc stays put when the sheet is gone.
                    (before, doc.part())
                })
            })
            .map(|(before, shown)| {
                Pack::new()
                    .i64(i64::from(before))
                    .i64(i64::from(shown))
                    .bytes()
            }),
        tag::VISIBLE_AREA => unpack
            .u64()
            .and_then(|id| {
                let mut number = || i32::try_from(unpack.i64()?).map_err(io::Error::other);
                Ok((
                    id,
                    (number()?, number()?, number()?, number()?),
                    (number()?, number()?),
                ))
            })
            .and_then(|(id, (x, y, w, h), (pixels, twips))| {
                // Calc reads clicks at this scale, not the last tile's.
                with_doc(id, |doc| {
                    doc.set_client_zoom(pixels, twips);
                    doc.set_visible_area(x, y, w, h)
                })
                .inspect(|_| {
                    crate::events::rescaled(id, (pixels, twips));
                    crate::events::shown(id, (x, y, w, h))
                })
            })
            .map(|()| Vec::new()),
        tag::SELECTION_TEXT => unpack
            .u64()
            .and_then(|id| with_doc(id, |doc| doc.selection_text()))
            .and_then(|text| text)
            .map(|text| Pack::new().str(&text).bytes()),
        tag::COMPLETE_FUNCTION => complete::complete(unpack),
        tag::READ_ONLY => unpack
            .u64()
            .and_then(|id| Ok((id, unpack.u64()? == 1)))
            .and_then(|(id, on)| with_doc(id, |doc| doc.set_read_only(on)))
            .map(|()| Vec::new()),
        tag::SET_AUTHOR => unpack
            .str()
            .and_then(|name| lok.set_option("author", &name))
            .map(|()| Vec::new()),
        tag::SET_FONT_PICKS => text::font_picks(lok, unpack).map(|()| Vec::new()),
        other => Err(io::Error::other(format!("unknown request {other}"))),
    };
    let reply = match outcome {
        Ok(body) => (tag::OK, body),
        Err(error) => {
            // Text may quote the document: reply, never log.
            log::warn!("lok-worker: request {tag} failed ({:?})", error.kind());
            (tag::ERR, Pack::new().str(&error.to_string()).bytes())
        }
    };
    let mut written = ipc::write_frame(&mut *out, reply.0, id, &reply.1);
    // An oversized answer is refused; the worker lives.
    if let Err(error) = &written
        && error.kind() == io::ErrorKind::InvalidInput
    {
        log::warn!("lok-worker: request {tag}: {error}");
        written = ipc::write_frame(
            &mut *out,
            tag::ERR,
            id,
            &Pack::new().str(&error.to_string()).bytes(),
        );
    }
    if let Err(error) = written {
        log::warn!("lok-worker: frame write failed: {error}");
        quit(1);
    }
    drop(out);
    stall::answered(
        matches!(tag, tag::LOAD | tag::IMPORT) && reply.0 == tag::OK,
        &reply.1,
        typed,
    );
}

/// Requests read and not yet answered.
fn queued() -> usize {
    #[cfg(target_os = "macos")]
    let pending = &PENDING;
    #[cfg(windows)]
    let pending = &messages::PENDING;
    #[cfg(target_os = "linux")]
    let pending = &unipoll::PENDING;
    pending.load(std::sync::atomic::Ordering::SeqCst)
}

/// Whether the dev-only probes answer (a `--dev` argv flag only).
fn dev_mode() -> bool {
    static DEV: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DEV.get_or_init(|| std::env::args().any(|arg| arg == "--dev"))
}

/// Loads a document with macros disabled (LOK-11).
fn load(lok: &Lok, url: &str, password: String, filter: &str) -> io::Result<(u64, bool)> {
    if password.contains('\0') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a password with NUL",
        ));
    }
    if !save::keepable(&password) {
        return Err(io::Error::other(ipc::UNKEPT));
    }
    asked::arm(Some(password.clone()).filter(|password| !password.is_empty()));
    // LOK hands what it does not take to the filter.
    let options = match filter {
        "" => LOAD_OPTIONS.to_owned(),
        filter => format!("{LOAD_OPTIONS},{filter}"),
    };
    let began = stages::Mark::now();
    let loaded = lok.load(url, &options);
    let (refused, damaged) = (asked::refused(), asked::damaged());
    let barred = asked::barred();
    asked::arm(None);
    let doc = match loaded {
        Err(_) if refused => return Err(io::Error::other(ipc::LOCKED)),
        Err(_) if damaged => return Err(io::Error::other(ipc::DAMAGED)),
        loaded => loaded?,
    };
    stages::first_document(&began);
    // A session number per load; native pointers get reused.
    let id = revision::session();
    crate::events::watch(id, &doc);
    doc.enable_a11y();
    crate::events::seed_a11y(id, &doc.a11y_paragraph()?);
    // Panels fill from the first batch, not idle ticks.
    if let Err(error) = doc.command_values(crate::commands::STATES_NOW) {
        log::warn!(
            "lok-worker: states wait for idle: {}",
            crate::logged(&error)
        );
    }
    // Settle the first layout; Writer's runs in the background.
    if doc.kind() != 0 {
        doc.post_uno(".uno:Repaginate", None)?;
    }
    // A sheet's size has a known scale from the start.
    if doc.kind() == 1 {
        let zoom = (
            crate::TILE_TWIPS / crate::TWIPS_PER_PIXEL as i32,
            crate::TILE_TWIPS,
        );
        doc.set_client_zoom(zoom.0, zoom.1);
        crate::events::rescaled(id, zoom);
    }
    save::opened_with(id, &password);
    let mut docs = docs().lock().expect("the docs lock");
    docs.insert(id, doc);
    log::info!("lok-worker: {} documents open", docs.len());
    drop(docs);
    log::info!("lok-worker: loaded {url}, filter options {filter:?}");
    Ok((id, barred))
}

/// A load's reply: number, LOK_DOCTYPE, a font dropped.
fn loaded((id, barred): (u64, bool)) -> io::Result<Vec<u8>> {
    let kind = with_doc(id, |doc| doc.kind())?;
    Ok(Pack::new()
        .u64(id)
        .u64(kind as u64)
        .u64(u64::from(barred))
        .bytes())
}

/// Stops watching and frees document `id`.
fn close(id: u64) {
    let mut docs = docs().lock().expect("the docs lock");
    if let Some(doc) = docs.get(&id) {
        crate::events::unwatch(id, doc);
    }
    closing::forget(id);
    save::forget(id);
    stall::forget(id);
    docs.remove(&id);
    revision::forget(id);
    slides::forget(id);
    log::info!("lok-worker: {} documents open", docs.len());
}

/// The live documents, freed on CLOSE_DOC.
fn docs() -> &'static Mutex<std::collections::HashMap<u64, Document>> {
    static DOCS: std::sync::OnceLock<Mutex<std::collections::HashMap<u64, Document>>> =
        std::sync::OnceLock::new();
    DOCS.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

/// Loads and paints red text; its BGRA red pixels (R-01).
fn verify(lok: &Lok, url: &str) -> io::Result<u64> {
    let doc = lok.load(url, LOAD_OPTIONS)?;
    stages::step("self-check loaded", false);
    let mut tile = vec![0xABu8; 64 * 64 * 4];
    // Past the 2 cm margin, where the text sits.
    doc.paint_rect(&mut tile, (64, 64), (0, 0, 3000, 3000));
    drop(doc);
    stages::step("self-check painted", true);
    let red = tile
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[2] > 200 && px[0] < 80 && px[1] < 80)
        .count();
    log::info!("lok-worker: tile self-check found {red} red pixels");
    Ok(red as u64)
}

/// Borrows a live document for a read call.
fn with_doc<T>(id: u64, call: impl FnOnce(&Document) -> T) -> io::Result<T> {
    let docs = docs().lock().expect("the docs lock");
    let Some(doc) = docs.get(&id) else {
        return Err(io::Error::new(io::ErrorKind::NotFound, "no such document"));
    };
    // Calc reads the current view; every request uses its own.
    doc.activate();
    Ok(call(doc))
}

/// The shown part, then each part's name and info.
fn sheets(doc: &Document) -> io::Result<Vec<u8>> {
    let count = doc.parts();
    // -1 means no view shell: no list.
    let unread = |what| io::Error::other(format!("the kernel gives no {what}"));
    let current = u64::try_from(doc.part()).map_err(|_| unread("current part"))?;
    let mut pack = Pack::new()
        .u64(current)
        .u64(u64::try_from(count).map_err(|_| unread("part count"))?);
    for part in 0..count {
        pack = pack.str(&doc.part_name(part)?).str(&doc.part_info(part)?);
    }
    Ok(pack.bytes())
}

/// The one shared output for every handler.
static OUT: std::sync::OnceLock<Mutex<Box<dyn Write + Send>>> = std::sync::OnceLock::new();

/// The next request; RELEASE hands the engine to an app.
fn next_frame(input: &mut Inbound) -> io::Result<Option<(u8, u64, Vec<u8>)>> {
    loop {
        match input.frame()? {
            Some((tag::RELEASE, id, _)) => {
                // Held while idle: nothing else writes.
                let mut out = output();
                ipc::write_frame(&mut *out, tag::OK, id, &[])?;
                *out = Box::new(io::BufWriter::new(input.hand_over()?));
            }
            other => return Ok(other),
        }
    }
}

/// The locked response sink.
fn output() -> std::sync::MutexGuard<'static, Box<dyn Write + Send>> {
    OUT.get()
        .expect("the output is set")
        .lock()
        .expect("the output lock")
}

/// Sets the response sink once.
pub fn set_output(out: Box<dyn Write + Send>) {
    let _ = OUT.set(Mutex::new(out));
}

/// Sets the kit for the handlers once.
fn pin(lok: &'static Lok) {
    LOK.store(
        lok as *const Lok as *mut Lok,
        std::sync::atomic::Ordering::SeqCst,
    );
}

/// The profile directory as a `file:` URL.
fn profile_url_of(dir: &Path) -> String {
    ipc::file_url_of(dir)
}

/// Exits without LO's atexit handlers (R-01's probe does the same).
#[cfg(unix)]
fn quit(code: i32) -> ! {
    crate::endpoint::drain_log();
    unsafe { libc::_exit(code) };
}

/// Exits without LO's atexit handlers, the msvcrt way.
#[cfg(windows)]
fn quit(code: i32) -> ! {
    crate::endpoint::drain_log();
    unsafe extern "C" {
        fn _exit(code: i32) -> !;
    }
    unsafe { _exit(code) };
}
