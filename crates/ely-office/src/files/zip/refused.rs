//! Counts what is odd in a refused package (#236).

use std::{
    collections::HashSet,
    hash::{BuildHasher, RandomState},
    io::{self, Read},
    path::Path,
};

use super::{Entry, MOST, WIDE, record, signed, span, tail, u16_at, u32_at, u64_at, wide};

/// The most parts looked at in one package.
const PARTS: usize = 1 << 16;
/// The flag of a part whose sizes follow it.
const LATER: usize = 8;
/// Flags the kernel lets differ.
const LOOSE: usize = 0x806;

/// Counts only: no part or file is named.
#[derive(Debug, Default, PartialEq, Eq)]
struct Found {
    /// Records the end tells, and those there.
    told: usize,
    records: usize,
    /// The directory does not run up to the end record.
    apart: bool,
    /// A record does not read; none after it is counted.
    stuck: bool,
    /// Bytes behind the end record; the kernel allows 512.
    after: usize,
    /// Records that point to no part header.
    lost: usize,
    /// Parts told to run into the directory.
    cut: usize,
    /// Parts encrypted, packed another way, or too large.
    locked: usize,
    methods: usize,
    unread: usize,
    /// Parts whose bytes fail their checksum.
    broken: usize,
    /// Parts whose own header says otherwise.
    heads: usize,
    /// Descriptors the flag denies, and flags without a true one.
    unflagged: usize,
    bare: usize,
    /// Names listed again, in any case.
    twins: usize,
    /// Names the kernel takes for invalid.
    names: usize,
    /// Holes between parts.
    gaps: usize,
    /// Whole part headers in them, which no record points to.
    strays: usize,
    overlaps: usize,
}

/// Logs what is odd in the refused package at `path`.
pub(crate) fn tell_refused(path: &Path) {
    let bytes = match bytes(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            return log::warn!("office: a refused package did not read: {:?}", error.kind());
        }
    };
    match found(&bytes, 2 * MOST) {
        Ok(found) => log::warn!("office: a refused package: {found:?}"),
        Err(why) => log::warn!("office: a refused package {why}"),
    }
}

/// The file's bytes, refused past the most Ely unpacks.
fn bytes(path: &Path) -> io::Result<Vec<u8>> {
    let file = std::fs::File::open(path)?;
    if file.metadata()?.len() > MOST as u64 {
        return Err(io::ErrorKind::FileTooLarge.into());
    }
    let mut bytes = Vec::new();
    file.take(MOST as u64).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Reads every listed part; `most` bounds bytes in and out.
fn found(bytes: &[u8], most: usize) -> Result<Found, &'static str> {
    if !bytes.starts_with(b"PK\x03\x04") {
        return Err("is no zip");
    }
    let tail = tail(bytes).map_err(|_| "has no whole directory")?;
    let body = &bytes[..tail.start];
    let mut found = Found {
        told: tail.count,
        apart: !tail.joined,
        after: tail.after,
        ..Found::default()
    };
    // Hashes: a long directory's names take too much.
    let (hasher, mut names) = (RandomState::new(), HashSet::new());
    let mut spans = Vec::new();
    let (mut at, mut left) = (0, most);
    while at < tail.dir.len() {
        if found.records == PARTS {
            return Err("has too many parts");
        }
        let Ok((entry, len)) = record(tail.dir, at) else {
            found.stuck = true;
            break;
        };
        at += len;
        found.records += 1;
        found.twins += usize::from(!names.insert(hasher.hash_one(entry.name.to_lowercase())));
        found.names += usize::from(!valid(&entry.name));
        let Ok((from, agrees, later)) = head(body, &entry) else {
            found.lost += 1;
            continue;
        };
        found.heads += usize::from(!agrees);
        let Ok(data) = span(body, from, entry.size) else {
            found.cut += 1;
            spans.push((entry.local, None));
            continue;
        };
        let end = from + entry.size;
        let told = descriptor(&body[end..], &entry, later);
        found.unflagged += usize::from(!later && told > 0);
        found.bare += usize::from(later && told == 0);
        spans.push((entry.local, Some(end + told)));
        let work = entry.size.saturating_add(entry.plain);
        if entry.flags & 0x2041 != 0 {
            found.locked += 1;
        } else if !matches!(entry.method, 0 | 8) {
            found.methods += 1;
        } else if work > left {
            found.unread += 1;
        } else {
            left -= work;
            let sum = match entry.method {
                0 => sum(data, entry.plain),
                _ => sum(flate2::read::DeflateDecoder::new(data), entry.plain),
            };
            found.broken += usize::from(!sum.is_ok_and(|sum| sum == entry.crc));
        }
    }
    // Parts with unread records would seem unlisted.
    if !found.stuck {
        holes(body, spans, &mut found);
    }
    Ok(found)
}

/// Whether the kernel takes `name` (`IsValidZipEntryFileName`).
fn valid(name: &str) -> bool {
    let odd = |c: char| !(' '..='\u{FFFF}').contains(&c) || "?<>\"|:".contains(c);
    !name.starts_with('/')
        && !name.contains(odd)
        && !name.split('/').any(|at| at == "." || at == "..")
}

/// Where the bytes start; whether it agrees; sizes told later.
fn head(body: &[u8], entry: &Entry) -> io::Result<(usize, bool, bool)> {
    let head = signed(body, entry.local, b"PK\x03\x04")?;
    let (name_len, extra_len) = (u16_at(head, 26)?, u16_at(head, 28)?);
    let name = String::from_utf8_lossy(span(head, 30, name_len)?).replace('\\', "/");
    let extra = span(head, 30 + name_len, extra_len)?;
    let (flags, crc) = (u16_at(head, 6)?, u32_at(head, 14)?);
    let later = flags & LATER != 0;
    let same = |said: usize, listed: usize| said == listed || later && said == 0;
    let agrees = name == entry.name
        && flags & !LOOSE == entry.flags & !LOOSE
        && u16_at(head, 8)? == entry.method
        && same(crc, entry.crc)
        && sizes(head, extra)
            .is_ok_and(|[plain, size]| same(plain, entry.plain) && same(size, entry.size));
    Ok((entry.local + 30 + name_len + extra_len, agrees, later))
}

/// A header's unpacked and packed sizes, from zip64 where marked.
fn sizes(head: &[u8], extra: &[u8]) -> io::Result<[usize; 2]> {
    let mut sizes = [u32_at(head, 22)?, u32_at(head, 18)?];
    if sizes.contains(&WIDE) {
        let (data, mut at) = (wide(extra)?, 0);
        for size in sizes.iter_mut().filter(|size| **size == WIDE) {
            *size = u64_at(data, at)?;
            at += 8;
        }
    }
    Ok(sizes)
}

/// The length of the part's descriptor `after` it, or 0.
fn descriptor(after: &[u8], entry: &Entry, later: bool) -> usize {
    let told = |len: usize| {
        let mut told = b"PK\x07\x08".to_vec();
        told.extend(&entry.crc.to_le_bytes()[..4]);
        for size in [entry.size, entry.plain] {
            told.extend(&(size as u64).to_le_bytes()[..len]);
        }
        told
    };
    // Unsigned, it is one only where the flag says so.
    let from = if later { [0, 4] } else { [0, 0] };
    from.into_iter()
        .flat_map(|from| [8, 4].map(|len| told(len).split_off(from)))
        .find(|told| after.starts_with(told))
        .map_or(0, |told| told.len())
}

/// The checksum of exactly `plain` bytes.
fn sum(stream: impl Read, plain: usize) -> io::Result<usize> {
    let (mut crc, mut read) = (flate2::Crc::new(), 0);
    let (mut stream, mut chunk) = (stream.take(plain as u64 + 1), [0; 16 << 10]);
    loop {
        let got = stream.read(&mut chunk)?;
        if got == 0 {
            break;
        }
        read += got;
        crc.update(&chunk[..got]);
    }
    match read == plain {
        true => Ok(crc.sum() as usize),
        false => Err(super::bad()),
    }
}

/// Counts holes, whole part headers in them, and overlaps.
fn holes(body: &[u8], mut spans: Vec<(usize, Option<usize>)>, found: &mut Found) {
    spans.sort_unstable();
    let (mut last, mut cut) = (0, false);
    for (from, to) in spans.into_iter().chain([(body.len(), None)]) {
        // A cut part is taken to run to the next.
        if cut {
            last = last.max(from);
        }
        let hole = body.get(last..from);
        found.overlaps += usize::from(hole.is_none());
        let hole = hole.unwrap_or_default();
        found.gaps += usize::from(!hole.is_empty());
        found.strays += (0..hole.len()).filter(|&at| headed(&hole[at..])).count();
        (last, cut) = (last.max(to.unwrap_or(0)), to.is_none());
    }
}

/// Whether a whole part header with a name starts `bytes`.
fn headed(bytes: &[u8]) -> bool {
    let lens = || io::Result::Ok((u16_at(bytes, 26)?, u16_at(bytes, 28)?));
    bytes.starts_with(b"PK\x03\x04")
        && lens().is_ok_and(|(name, extra)| name > 0 && 30 + name + extra <= bytes.len())
}

#[cfg(any(test, feature = "test-support"))]
pub mod odd;
#[cfg(test)]
mod tests;
