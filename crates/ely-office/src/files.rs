//! Formats and the kernel half of a save (FILE-04).

use std::{
    borrow::Cow,
    io::{self, Read as _},
    path::{Path, PathBuf},
};

use gpui::SharedString;
use quick_xml::{
    events::Event,
    name::{Namespace, ResolveResult},
    reader::NsReader,
};

use crate::{Engine, Kind};

mod zip;
#[cfg(feature = "test-support")]
pub use zip::odd;
pub use zip::part;
pub(crate) use zip::tell_refused;

/// The lowercase extension of `path`.
fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_lowercase()
}

/// The format a save of `path` writes: its own (FILE-04).
pub fn kept_format(kind: &Kind, path: &Path) -> io::Result<&'static str> {
    let ext = extension(path);
    kind.kept
        .iter()
        .find(|kept| **kept == ext)
        .copied()
        .ok_or_else(|| io::Error::new(io::ErrorKind::Unsupported, format!("cannot save .{ext}")))
}

/// The format a Save As to `path` writes, or None.
pub fn save_as_format(kind: &Kind, path: &Path) -> Option<&'static str> {
    let ext = extension(path);
    kind.save_as.iter().find(|format| **format == ext).copied()
}

/// The kernel writes `format` into `work`; the bytes come back.
pub fn kernel_bytes<G: Engine>(
    worker: &mut G::Worker,
    doc: &G::Doc,
    work: &Path,
    format: &str,
    closing: bool,
) -> io::Result<Vec<u8>> {
    let copy = work.join(format!("save.{format}"));
    G::write(worker, doc, &copy, format, closing)?;
    let bytes = std::fs::read(&copy)?;
    log::info!(
        "office: the kernel wrote {} bytes of {format}, closing {closing}",
        bytes.len()
    );
    Ok(bytes)
}

/// Formats stored as zip packages, encrypted ones as OLE.
const PACKAGED: &[&str] = &[
    "docx", "docm", "dotx", "dotm", "xlsx", "xlsm", "xltx", "xltm", "pptx", "pptm", "potx", "potm",
    "ppsx", "ppsm", "odt", "ott", "ods", "ots", "odp", "otp",
];

/// Named as a package, but its bytes are not one.
#[derive(Debug)]
pub struct NotPackage(pub String);

impl std::fmt::Display for NotPackage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the file is not a .{} document: its content is not an Office package",
            self.0
        )
    }
}

impl std::error::Error for NotPackage {}

/// Fails at once when a package's bytes are something else.
pub fn check_package(path: &Path) -> io::Result<()> {
    let ext = extension(path);
    if !PACKAGED.contains(&ext.as_str()) {
        return Ok(());
    }
    let mut head = Vec::with_capacity(8);
    std::fs::File::open(path)?.take(8).read_to_end(&mut head)?;
    // An empty file opens as a new document.
    if head.is_empty() || head.starts_with(b"PK\x03\x04") || head.starts_with(OLE) {
        return Ok(());
    }
    log::warn!("office: a .{ext} file is not a package; not loaded");
    Err(io::Error::new(io::ErrorKind::InvalidData, NotPackage(ext)))
}

/// Only an engine's locked refusal asks for a password.
pub(crate) fn asks_password(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(|inner| inner.is::<ely_ipc::Locked>())
}

/// Whether the kernel refused the file's package as broken.
pub(crate) fn refused_package(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(|inner| inner.is::<ely_lok::Damaged>())
}

/// Whether `path` carries macros Ely will not round-trip (LOK-11).
pub fn macro_risk(kind: &Kind, path: &Path) -> io::Result<bool> {
    let Some(macros) = kind.macros else {
        return Ok(false);
    };
    if macros.contains(&extension(path).as_str()) {
        return Ok(true);
    }
    let bytes = std::fs::read(path)?;
    if bytes.starts_with(b"PK\x03\x04") {
        let names = zip::names(&bytes)?;
        return Ok(names
            .iter()
            .any(|name| name.ends_with("vbaProject.bin") || name.starts_with("Basic/")));
    }
    if bytes.starts_with(OLE) {
        return Ok(ole_has(&bytes, "_VBA_PROJECT"));
    }
    flat_odf_has_basic(&bytes)
}

/// The first bytes of an OLE compound file.
const OLE: &[u8] = &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

/// The office namespace that carries Basic libraries.
const OOO: &[u8] = b"http://openoffice.org/2004/office";

/// Whether flat ODF embeds a Basic library, namespaces in scope.
fn flat_odf_has_basic(bytes: &[u8]) -> io::Result<bool> {
    // The kernel reads UCS-4 too; undecodable bytes are no ODF.
    let Some(text) = utf32(bytes).map(Cow::Owned).or_else(|| utf8(bytes).ok()) else {
        log::info!("office: not UTF-8, UTF-16 or UTF-32 text, so no flat ODF");
        return Ok(false);
    };
    if !text.trim_ascii_start().starts_with(b"<") || !flat_odf_root(&text) {
        return Ok(false);
    }
    holds(&text, OOO, b"library-embedded")
}

/// The namespace of flat ODF's `office:document` root.
const OFFICE: &[u8] = b"urn:oasis:names:tc:opendocument:xmlns:office:1.0";

/// Whether the first element is flat ODF's root.
fn flat_odf_root(text: &[u8]) -> bool {
    let mut reader = NsReader::from_reader(text);
    let mut buf = Vec::new();
    loop {
        match reader.read_resolved_event_into(&mut buf) {
            Ok((bound, Event::Start(tag) | Event::Empty(tag))) => {
                return bound == ResolveResult::Bound(Namespace(OFFICE))
                    && tag.local_name().as_ref() == b"document";
            }
            Ok((_, Event::Eof)) | Err(_) => return false,
            Ok(_) => buf.clear(),
        }
    }
}

/// UTF-32 text as UTF-8, when it is UTF-32 and decodes.
fn utf32(bytes: &[u8]) -> Option<Vec<u8>> {
    let (rest, big) = match bytes {
        [0xFF, 0xFE, 0, 0, rest @ ..] => (rest, false),
        [0, 0, 0xFE, 0xFF, rest @ ..] => (rest, true),
        [0x3C, 0, 0, 0, ..] | [0, 0, 0, 0x3C, ..] => (bytes, bytes[0] == 0),
        _ => return None,
    };
    let unit = |c: &[u8]| {
        c.try_into().ok().and_then(|c: [u8; 4]| {
            char::from_u32(if big {
                u32::from_be_bytes(c)
            } else {
                u32::from_le_bytes(c)
            })
        })
    };
    rest.chunks(4)
        .map(unit)
        .collect::<Option<String>>()
        .map(String::into_bytes)
}

/// XML bytes in an ASCII-compatible form; UTF-16 decoded.
fn utf8(bytes: &[u8]) -> io::Result<Cow<'_, [u8]>> {
    let utf16 = |encoding: &'static encoding_rs::Encoding, rest: &[u8]| {
        let text = encoding.decode_without_bom_handling_and_without_replacement(rest);
        let text = text.ok_or_else(|| {
            ely_ipc::Worded::error(io::ErrorKind::InvalidData, "office.error.damaged", &[])
        })?;
        Ok(Cow::Owned(text.into_owned().into_bytes()))
    };
    match bytes {
        [0xFF, 0xFE, 0, 0, ..]
        | [0, 0, 0xFE, 0xFF, ..]
        | [0x3C, 0, 0, 0, ..]
        | [0, 0, 0, 0x3C, ..] => Err(ely_ipc::Worded::error(
            io::ErrorKind::InvalidData,
            "office.error.utf32",
            &[],
        )),
        [0xEF, 0xBB, 0xBF, rest @ ..] => Ok(Cow::Borrowed(rest)),
        [0xFF, 0xFE, rest @ ..] => utf16(encoding_rs::UTF_16LE, rest),
        [0xFE, 0xFF, rest @ ..] => utf16(encoding_rs::UTF_16BE, rest),
        [0x3C, 0, ..] => utf16(encoding_rs::UTF_16LE, bytes),
        [0, 0x3C, ..] => utf16(encoding_rs::UTF_16BE, bytes),
        _ => Ok(Cow::Borrowed(bytes)),
    }
}

/// Whether XML `text` has element `name` in namespace `ns`.
fn holds(text: &[u8], ns: &[u8], name: &[u8]) -> io::Result<bool> {
    let text = utf8(text)?;
    let mut reader = NsReader::from_reader(text.as_ref());
    let mut buf = Vec::new();
    loop {
        let (bound, event) = reader
            .read_resolved_event_into(&mut buf)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        match (bound, event) {
            (ResolveResult::Bound(Namespace(found)), Event::Start(tag) | Event::Empty(tag))
                if found == ns && tag.local_name().as_ref() == name =>
            {
                return Ok(true);
            }
            (_, Event::Eof) => return Ok(false),
            _ => {}
        }
        buf.clear();
    }
}

/// PowerPoint 2010's namespace, which holds sections.
const P14: &[u8] = b"http://schemas.microsoft.com/office/powerpoint/2010/main";

/// Whether a PPTX has slide sections, which the kernel drops.
pub fn sections(path: &Path) -> io::Result<bool> {
    let bytes = std::fs::read(path)?;
    if !bytes.starts_with(b"PK\x03\x04") {
        return Ok(false);
    }
    match zip::read(&bytes, "ppt/presentation.xml")? {
        Some(xml) => holds(&xml, P14, b"sectionLst"),
        None => Ok(false),
    }
}

/// What Ely's own reading finds: macros, then sections.
pub fn risk(kind: &Kind, path: &Path) -> io::Result<Option<crate::Risk>> {
    match macro_risk(kind, path)? {
        true => Ok(Some(crate::Risk::Macros)),
        false => section_risk(kind, path),
    }
}

/// What ElyShow's file risks: sections, or a seal hiding them.
pub fn section_risk(kind: &Kind, path: &Path) -> io::Result<Option<crate::Risk>> {
    if kind.app != ely_platform::AppId::Show {
        return Ok(None);
    }
    let bytes = std::fs::read(path)?;
    if bytes.starts_with(OLE) && ole_has(&bytes, "EncryptedPackage") {
        return Ok(Some(crate::Risk::Sealed));
    }
    Ok(sections(path)?.then_some(crate::Risk::Sections))
}

/// Whether an OLE file has a stream entry `name`.
fn ole_has(bytes: &[u8], name: &str) -> bool {
    let name: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
    // 128-byte entries: name, byte length, type 2.
    bytes[512.min(bytes.len())..]
        .as_chunks::<128>()
        .0
        .iter()
        .any(|entry| {
            entry.starts_with(&name)
                && u16::from_le_bytes([entry[64], entry[65]]) as usize == name.len() + 2
                && entry[66] == 2
        })
}

/// A path's file name for tab titles.
pub fn file_name(path: &Path) -> SharedString {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
        .into()
}

/// A fresh scratch folder for one document's kernel copies.
pub fn work_dir(root: &Path, id: u64) -> io::Result<PathBuf> {
    let dir = root.join(format!("doc-{id}"));
    if dir.try_exists()? {
        std::fs::remove_dir_all(&dir)?;
    }
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[cfg(test)]
mod tests;
