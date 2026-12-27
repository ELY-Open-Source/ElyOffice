//! A zip's central directory and one entry's bytes.

use std::io::{self, Read};

fn bad() -> io::Error {
    ely_ipc::Worded::error(io::ErrorKind::InvalidData, "office.error.damaged", &[])
}

fn u16_at(bytes: &[u8], at: usize) -> io::Result<usize> {
    bytes
        .get(at..at + 2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)
        .ok_or_else(bad)
}

fn u32_at(bytes: &[u8], at: usize) -> io::Result<usize> {
    bytes
        .get(at..at + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
        .ok_or_else(bad)
}

fn u64_at(bytes: &[u8], at: usize) -> io::Result<usize> {
    bytes
        .get(at..)
        .and_then(|rest| rest.first_chunk::<8>())
        .and_then(|b| usize::try_from(u64::from_le_bytes(*b)).ok())
        .ok_or_else(bad)
}

/// A 32-bit field that defers to the zip64 record.
const WIDE: usize = 0xFFFF_FFFF;
/// A 16-bit field that defers to the zip64 record.
const WIDE16: usize = 0xFFFF;
/// The largest part Ely unpacks itself.
const MOST: usize = 256 << 20;

/// One central directory record.
struct Entry {
    name: String,
    flags: usize,
    method: usize,
    crc: usize,
    size: usize,
    plain: usize,
    local: usize,
}

/// Bytes from `at` on that start with `sign`.
fn signed<'a>(bytes: &'a [u8], at: usize, sign: &[u8]) -> io::Result<&'a [u8]> {
    bytes
        .get(at..)
        .filter(|rest| rest.starts_with(sign))
        .ok_or_else(bad)
}

/// `len` bytes from `at`, all inside `bytes`.
fn span(bytes: &[u8], at: usize, len: usize) -> io::Result<&[u8]> {
    bytes
        .get(at..)
        .and_then(|rest| rest.get(..len))
        .ok_or_else(bad)
}

/// Whether 16-bit disk fields name only disk 0.
fn one_disk(fields: &[usize]) -> io::Result<()> {
    match fields.iter().all(|&disk| disk == 0 || disk == WIDE16) {
        true => Ok(()),
        false => Err(bad()),
    }
}

/// The count, start and length told, then the end record.
fn directory(bytes: &[u8], end: usize) -> io::Result<[usize; 4]> {
    let (count, len, at) = (
        u16_at(bytes, end + 10)?,
        u32_at(bytes, end + 12)?,
        u32_at(bytes, end + 16)?,
    );
    one_disk(&[u16_at(bytes, end + 4)?, u16_at(bytes, end + 6)?])?;
    // One volume holds every record.
    if u16_at(bytes, end + 8)? != count {
        return Err(bad());
    }
    if count != WIDE16 && len != WIDE && at != WIDE {
        span(&bytes[..end], at, len)?;
        return Ok([count, at, len, end]);
    }
    let locator = signed(bytes, end.checked_sub(20).ok_or_else(bad)?, b"PK\x06\x07")?;
    // Disk 0 holds the record; one disk in all.
    if u32_at(locator, 4)? != 0 || u32_at(locator, 16)? != 1 {
        return Err(bad());
    }
    let found = u64_at(locator, 8)?;
    let record = signed(&bytes[..end - 20], found, b"PK\x06\x06")?;
    // The record runs exactly up to the locator.
    let size = u64_at(record, 4)?;
    if size < 44 || size.checked_add(12) != Some(record.len()) {
        return Err(bad());
    }
    let short = count;
    let (count, len, at) = (
        u64_at(record, 32)?,
        u64_at(record, 40)?,
        u64_at(record, 48)?,
    );
    // A plain count, when given, agrees with zip64.
    if short != WIDE16 && short != count {
        return Err(bad());
    }
    if u32_at(record, 16)? != 0 || u32_at(record, 20)? != 0 || u64_at(record, 24)? != count {
        return Err(bad());
    }
    span(&bytes[..found], at, len)?;
    Ok([count, at, len, found])
}

/// The zip64 extra field's data.
fn wide(extra: &[u8]) -> io::Result<&[u8]> {
    let mut at = 0;
    while at + 4 <= extra.len() {
        let (id, len) = (u16_at(extra, at)?, u16_at(extra, at + 2)?);
        let data = span(extra, at + 4, len)?;
        if id == 1 {
            return Ok(data);
        }
        at += 4 + len;
    }
    Err(bad())
}

/// One record's sizes, offset and disk, from zip64 where marked.
fn widened(record: &[u8], extra: &[u8]) -> io::Result<[usize; 3]> {
    let mut fields = [
        u32_at(record, 24)?,
        u32_at(record, 20)?,
        u32_at(record, 42)?,
    ];
    let mut disk = u16_at(record, 34)?;
    if fields.contains(&WIDE) || disk == WIDE16 {
        let data = wide(extra)?;
        let mut at = 0;
        for field in fields.iter_mut().filter(|field| **field == WIDE) {
            *field = u64_at(data, at)?;
            at += 8;
        }
        if disk == WIDE16 {
            disk = u32_at(data, at)?;
        }
    }
    // One volume: every part is on disk 0.
    if disk != 0 {
        return Err(bad());
    }
    Ok(fields)
}

/// A package's central directory, as its end record tells it.
struct Tail<'a> {
    dir: &'a [u8],
    start: usize,
    count: usize,
    /// It runs up to the end record.
    joined: bool,
    /// Bytes behind the end record.
    after: usize,
}

fn tail(bytes: &[u8]) -> io::Result<Tail<'_>> {
    let end = (0..bytes.len().saturating_sub(21))
        .rev()
        .find(|&at| bytes[at..].starts_with(b"PK\x05\x06"))
        .ok_or_else(bad)?;
    let [count, start, len, limit] = directory(bytes, end)?;
    Ok(Tail {
        dir: &bytes[start..start + len],
        start,
        count,
        joined: start + len == limit,
        after: bytes.len() - end - 22,
    })
}

/// The record at `at` of directory `dir`, and its length.
fn record(dir: &[u8], at: usize) -> io::Result<(Entry, usize)> {
    let record = signed(dir, at, b"PK\x01\x02")?;
    let name_len = u16_at(record, 28)?;
    let extra_len = u16_at(record, 30)?;
    let whole = 46 + name_len + extra_len + u16_at(record, 32)?;
    span(record, 0, whole)?;
    let name = &record[46..46 + name_len];
    let extra = &record[46 + name_len..46 + name_len + extra_len];
    let [plain, size, local] = widened(record, extra)?;
    let entry = Entry {
        // A backslash is a slash, as the kernel reads it.
        name: String::from_utf8_lossy(name).replace('\\', "/"),
        flags: u16_at(record, 8)?,
        method: u16_at(record, 10)?,
        crc: u32_at(record, 16)?,
        size,
        plain,
        local,
    };
    Ok((entry, whole))
}

/// The records, and where the directory starts.
fn entries(bytes: &[u8]) -> io::Result<(Vec<Entry>, usize)> {
    let Tail {
        dir, start, count, ..
    } = tail(bytes)?;
    // Each record takes at least 46 bytes.
    if count > dir.len() / 46 {
        return Err(bad());
    }
    let mut entries = Vec::with_capacity(count);
    let mut at = 0;
    for _ in 0..count {
        let (entry, whole) = record(dir, at)?;
        entries.push(entry);
        at += whole;
    }
    Ok((entries, start))
}

/// The entry names in a zip's central directory.
pub(super) fn names(bytes: &[u8]) -> io::Result<Vec<String>> {
    Ok(entries(bytes)?
        .0
        .into_iter()
        .map(|entry| entry.name)
        .collect())
}

/// Part `name` of the package at `path`; none if absent.
pub fn part(path: &std::path::Path, name: &str) -> io::Result<Option<Vec<u8>>> {
    read(&std::fs::read(path)?, name)
}

/// Entry `name`'s bytes, stored or deflated; none if absent.
pub(super) fn read(bytes: &[u8], name: &str) -> io::Result<Option<Vec<u8>>> {
    read_within(bytes, name, MOST)
}

/// Entry `name`'s bytes, refused past `most`.
fn read_within(bytes: &[u8], name: &str, most: usize) -> io::Result<Option<Vec<u8>>> {
    let (entries, dir) = entries(bytes)?;
    let Some(entry) = entries.into_iter().find(|entry| entry.name == name) else {
        return Ok(None);
    };
    // Parts lie before the directory.
    let header = signed(&bytes[..dir], entry.local, b"PK\x03\x04")?;
    let start = 30 + u16_at(header, 26)? + u16_at(header, 28)?;
    let data = span(header, start, entry.size)?;
    if entry.plain > most {
        return Err(bad());
    }
    match entry.method {
        0 => unpack(data, &entry).map(Some),
        8 => unpack(flate2::read::DeflateDecoder::new(data), &entry).map(Some),
        method => Err(ely_ipc::Worded::error(
            io::ErrorKind::InvalidData,
            "office.error.zip_method",
            &[("name", name), ("method", &method.to_string())],
        )),
    }
}

/// The bytes `entry` tells; reads one past its size, at most.
fn unpack(stream: impl Read, entry: &Entry) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    stream
        .take(entry.plain as u64 + 1)
        .read_to_end(&mut out)
        .map_err(|_| bad())?;
    let mut crc = flate2::Crc::new();
    crc.update(&out);
    match out.len() == entry.plain && crc.sum() as usize == entry.crc {
        true => Ok(out),
        false => Err(bad()),
    }
}

mod refused;
#[cfg(any(test, feature = "test-support"))]
pub use refused::odd;
pub(crate) use refused::tell_refused;

#[cfg(test)]
mod tests;
