//! Saves and exports (LOK-09); snapshots give way to input.

use std::collections::HashMap;
use std::io;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use super::{dev_mode, lok, stages, waits, with_doc};
use crate::ipc::{self, Unpack};

/// The kernel's word for a snapshot it stopped.
const KERNEL_STOPPED: &str = "ely: stopped for input";

/// Saves a document under a new url and format (LOK-09).
pub(super) fn save(unpack: &mut Unpack) -> io::Result<()> {
    let id = unpack.u64()?;
    let url = unpack.str()?;
    let format = unpack.str()?;
    let mut options = unpack.str()?;
    let probed = probed(&options)?;
    if probed.is_some() {
        options = "Snapshot".into();
    }
    if !matches!(
        options.as_str(),
        "" | "UTF8" | "Snapshot" | "TakeOwnership" | "TakeOwnership,TerminateEditing"
    ) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "unknown save option",
        ));
    }
    match &probed {
        Some(Probe::From(from)) => waits::probe(*from),
        Some(Probe::Hold(at, port)) => waits::hold(*at, *port),
        None => {}
    }
    let sealed = options
        .starts_with("TakeOwnership")
        .then(|| password(id))
        .flatten();
    let sent = match &sealed {
        Some(password) => format!("{options},Password={password}{PASSWORD_END}"),
        None => options.clone(),
    };
    let began = stages::Mark::now();
    let saved = with_doc(id, |doc| doc.save_as(&url, &format, &sent));
    stages::saved(&began);
    if let Some(probe) = probed {
        log::info!(
            "lok-worker: a probed snapshot ({probe:?}), saw {} checks",
            waits::unprobe()
        );
    }
    saved?.map_err(|error| match lok().error() {
        // Patch 0090 names the stop; the client reads it.
        said if said == KERNEL_STOPPED => {
            log::info!("lok-worker: a snapshot gave way to input");
            io::Error::other(ipc::STOPPED)
        }
        said => io::Error::other(format!("{error}: {said}")),
    })?;
    log::info!(
        "lok-worker: saved as {format} to {url} ({options}, with its password: {})",
        sealed.is_some()
    );
    Ok(())
}

/// Passwords by document: the user's saves keep them.
fn passwords() -> MutexGuard<'static, HashMap<u64, String>> {
    static PASSWORDS: OnceLock<Mutex<HashMap<u64, String>>> = OnceLock::new();
    // Single inserts and removes leave no half state.
    PASSWORDS
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// The kernel reads a save's password up to this word.
const PASSWORD_END: &str = "PASSWORDEND";
/// Words the kernel's save takes out before the password.
const SAVE_WORDS: [&str; 6] = [
    ",Watermark=",
    "WATERMARKEND",
    ",FullSheetPreview=",
    "FULLSHEETPREVEND",
    ",Password=",
    PASSWORD_END,
];

/// Whether a save can carry `password` whole.
pub(super) fn keepable(password: &str) -> bool {
    !SAVE_WORDS.iter().any(|word| password.contains(word))
}

/// Keeps the password document `id` opened with.
pub(super) fn opened_with(id: u64, password: &str) {
    if !password.is_empty() {
        passwords().insert(id, password.to_owned());
    }
}

pub(super) fn forget(id: u64) {
    passwords().remove(&id);
}

fn password(id: u64) -> Option<String> {
    passwords().get(&id).cloned()
}

/// A dev probe of a snapshot's input checks.
#[derive(Debug)]
enum Probe {
    /// Input waits from this check.
    From(u64),
    /// This check calls a loopback port, then awaits a note.
    Hold(u64, u16),
}

/// `Snapshot:N` or `Snapshot:hold:N:port`, dev probes.
fn probed(options: &str) -> io::Result<Option<Probe>> {
    let Some(probe) = options.strip_prefix("Snapshot:") else {
        return Ok(None);
    };
    if !(dev_mode() && cfg!(debug_assertions)) {
        return Err(io::Error::other("the snapshot stop probe is dev-only"));
    }
    let bad = |why| Err(io::Error::new(io::ErrorKind::InvalidInput, why));
    let (check, port) = match probe.strip_prefix("hold:") {
        Some(held) => match held
            .split_once(':')
            .map(|(check, port)| (check, port.parse()))
        {
            Some((check, Ok(port))) => (check, Some(port)),
            _ => return bad("a held probe names its port"),
        },
        None => (probe, None),
    };
    match (check.parse::<u64>(), port) {
        (Ok(check), Some(port)) if check > 0 => Ok(Some(Probe::Hold(check, port))),
        (Ok(check), None) if check > 0 => Ok(Some(Probe::From(check))),
        _ => bad("a probe counts checks from 1"),
    }
}

/// Writes a PDF from typed options, never raw text.
pub(super) fn export_pdf(unpack: &mut Unpack) -> io::Result<()> {
    let (id, url) = (unpack.u64()?, unpack.str()?);
    let (from, to) = (unpack.u64()?, unpack.u64()?);
    let (comments, changes) = (unpack.u64()? != 0, unpack.u64()? != 0);
    let handouts = unpack.u64()?;
    let ranged = unpack.u64()? != 0;
    let range = unpack.str()?;
    let flag = |on: bool| serde_json::json!({ "type": "boolean", "value": on.to_string() });
    let mut options = serde_json::json!({
        "ExportNotes": flag(false),
        "ExportNotesInMargin": flag(comments),
        "ExportTrackedChanges": flag(changes),
    });
    if ranged {
        options["ElyRange"] = serde_json::json!({ "type": "string", "value": range });
    }
    if handouts != 0 {
        let per = handouts.to_string();
        options["ExportHandouts"] = serde_json::json!({ "type": "long", "value": per });
    }
    if from != 0 {
        if from > to {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "a page range ends first",
            ));
        }
        let range = format!("{from}-{to}");
        options["PageRange"] = serde_json::json!({ "type": "string", "value": range });
    }
    with_doc(id, |doc| doc.save_as(&url, "pdf", &options.to_string()))??;
    log::info!(
        "lok-worker: exported PDF pages {from}-{to}, comments {comments}, changes {changes}, handouts {handouts}"
    );
    Ok(())
}
