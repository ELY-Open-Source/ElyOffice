//! Zip64 records, bounds and stated sizes.

use std::cell::Cell;
use std::io::Write as _;
use std::path::Path;

use super::*;

const NAME: &str = "ppt/presentation.xml";

/// How one test zip is written.
#[derive(Clone, Copy, Default)]
struct Shape {
    deflate: bool,
    /// Plain size, packed size, local offset: which go to zip64.
    wide: [bool; 3],
    disk_wide: bool,
    disk: u32,
    /// A plain size stated instead of the true one.
    plain: Option<u64>,
}

/// The checksum a zip states for `data`.
fn crc(data: &[u8]) -> usize {
    let mut crc = flate2::Crc::new();
    crc.update(data);
    crc.sum() as usize
}

fn le16(out: &mut Vec<u8>, value: usize) {
    out.extend((value as u16).to_le_bytes());
}

fn le32(out: &mut Vec<u8>, value: usize) {
    out.extend((value as u32).to_le_bytes());
}

/// A one-part zip of `data`, shaped by `shape`.
fn zip(data: &[u8], shape: Shape) -> Vec<u8> {
    let packed = match shape.deflate {
        true => {
            let mut encoder =
                flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
            encoder.write_all(data).expect("deflates");
            encoder.finish().expect("deflates")
        }
        false => data.to_vec(),
    };
    let plain = shape.plain.unwrap_or(data.len() as u64);
    let method = if shape.deflate { 8 } else { 0 };
    let mut out = b"PK\x03\x04\x14\0\0\0".to_vec();
    le16(&mut out, method);
    out.extend([0; 4]);
    le32(&mut out, crc(data));
    le32(&mut out, packed.len());
    le32(&mut out, plain as usize);
    le16(&mut out, NAME.len());
    le16(&mut out, 0);
    out.extend(NAME.as_bytes());
    out.extend(&packed);
    let dir = out.len();
    let mut extra = Vec::new();
    let values = [plain, packed.len() as u64, 0];
    for (value, wide) in values.iter().zip(shape.wide) {
        if wide {
            extra.extend(value.to_le_bytes());
        }
    }
    if shape.disk_wide {
        extra.extend(shape.disk.to_le_bytes());
    }
    let extra = match extra.is_empty() {
        true => extra,
        false => [
            &1u16.to_le_bytes()[..],
            &(extra.len() as u16).to_le_bytes(),
            &extra,
        ]
        .concat(),
    };
    out.extend(b"PK\x01\x02\x14\0\x14\0\0\0");
    le16(&mut out, method);
    out.extend([0; 4]);
    le32(&mut out, crc(data));
    let field = |wide: bool, value: u64| if wide { WIDE } else { value as usize };
    le32(&mut out, field(shape.wide[1], packed.len() as u64));
    le32(&mut out, field(shape.wide[0], plain));
    le16(&mut out, NAME.len());
    le16(&mut out, extra.len());
    le16(&mut out, 0);
    le16(
        &mut out,
        if shape.disk_wide {
            WIDE16
        } else {
            shape.disk as usize
        },
    );
    out.extend([0; 6]);
    le32(&mut out, field(shape.wide[2], 0));
    out.extend(NAME.as_bytes());
    out.extend(&extra);
    let len = out.len() - dir;
    out.extend(b"PK\x05\x06\0\0\0\0\x01\0\x01\0");
    le32(&mut out, len);
    le32(&mut out, dir);
    le16(&mut out, 0);
    out
}

/// The catalog key of a failed read.
fn key(result: io::Result<Option<Vec<u8>>>) -> Option<&'static str> {
    result
        .expect_err("fails")
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<ely_ipc::Worded>())
        .map(|worded| worded.key)
}

const DAMAGED: Option<&str> = Some("office.error.damaged");

#[test]
fn any_mix_of_zip64_fields_reads_the_same_part() {
    let xml = b"<p:presentation/>".repeat(40);
    for deflate in [false, true] {
        for mask in 0..8 {
            let wide = [mask & 1 != 0, mask & 2 != 0, mask & 4 != 0];
            let shape = Shape {
                deflate,
                wide,
                ..Shape::default()
            };
            let read = read(&zip(&xml, shape), NAME).expect("reads");
            assert_eq!(read.as_deref(), Some(&xml[..]), "{deflate} {wide:?}");
        }
        let shape = Shape {
            deflate,
            disk_wide: true,
            ..Shape::default()
        };
        assert!(read(&zip(&xml, shape), NAME).is_ok(), "disk 0 in zip64");
    }
}

#[test]
fn disks_and_missing_zip64_fields_are_damage() {
    let xml = b"<p:presentation/>";
    let on = |disk| Shape {
        disk,
        ..Shape::default()
    };
    assert_eq!(key(read(&zip(xml, on(1)), NAME)), DAMAGED, "a second disk");
    let wide_disk = Shape {
        disk_wide: true,
        disk: 2,
        ..Shape::default()
    };
    assert_eq!(key(read(&zip(xml, wide_disk), NAME)), DAMAGED);
    // A wide disk mark without its four bytes.
    let mut short = zip(
        xml,
        Shape {
            wide: [true; 3],
            ..Shape::default()
        },
    );
    let central = short
        .windows(4)
        .position(|w| w == b"PK\x01\x02")
        .expect("a record");
    short[central + 34..central + 36].copy_from_slice(&[0xFF, 0xFF]);
    assert_eq!(key(read(&short, NAME)), DAMAGED);
}

#[test]
fn a_stated_size_that_lies_is_damage() {
    let xml = vec![b' '; 1 << 20];
    for deflate in [false, true] {
        for (plain, why) in [(1000, "past"), (2 << 20, "short")] {
            let shape = Shape {
                deflate,
                plain: Some(plain),
                ..Shape::default()
            };
            assert_eq!(
                key(read(&zip(&xml, shape), NAME)),
                DAMAGED,
                "{deflate}: {why}"
            );
        }
    }
}

#[test]
fn a_part_of_the_right_length_with_other_bytes_is_damage() {
    let xml = b"<p:presentation/>".repeat(64);
    let other = b"<p:presentation>?".repeat(64);
    for deflate in [false, true] {
        let shape = Shape {
            deflate,
            ..Shape::default()
        };
        let bytes = zip(&xml, shape);
        assert_eq!(
            read(&bytes, NAME).expect("whole").as_deref(),
            Some(&xml[..])
        );
        // Other bytes that unpack whole, under this part's checksum.
        let mut swapped = zip(&other, shape);
        for (sign, at) in [(b"PK\x03\x04", 14), (b"PK\x01\x02", 16)] {
            let record = (swapped.windows(4).position(|w| w == sign)).expect("a record");
            swapped[record + at..record + at + 4]
                .copy_from_slice(&(crc(&xml) as u32).to_le_bytes());
        }
        assert_eq!(key(read(&swapped, NAME)), DAMAGED, "{deflate}: the bytes");
        // The directory's checksum alone is wrong.
        let mut stated = bytes.clone();
        let record = (bytes.windows(4).position(|w| w == b"PK\x01\x02")).expect("a record");
        stated[record + 16] ^= 1;
        assert_eq!(key(read(&stated, NAME)), DAMAGED, "{deflate}: the checksum");
    }
}

#[test]
fn a_part_over_the_limit_is_not_unpacked() {
    let xml = b"<p:presentation/>".repeat(64);
    for deflate in [false, true] {
        let bytes = zip(
            &xml,
            Shape {
                deflate,
                ..Shape::default()
            },
        );
        let read = read_within(&bytes, NAME, xml.len()).expect("at the limit");
        assert_eq!(read.as_deref(), Some(&xml[..]));
        assert_eq!(key(read_within(&bytes, NAME, xml.len() - 1)), DAMAGED);
    }
}

/// Counts the bytes read through it.
struct Counted<'a, R>(R, &'a Cell<usize>);

impl<R: Read> Read for Counted<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let read = self.0.read(buf)?;
        self.1.set(self.1.get() + read);
        Ok(read)
    }
}

#[test]
fn unpacking_stops_one_byte_past_the_stated_size() {
    let seen = Cell::new(0);
    let endless = io::repeat(b'a').take(1 << 20);
    let entry = Entry {
        name: NAME.into(),
        flags: 0,
        method: 0,
        crc: crc(&[b'a'; 10]),
        size: 10,
        plain: 10,
        local: 0,
    };
    assert!(unpack(Counted(endless, &seen), &entry).is_err());
    assert_eq!(seen.get(), 11);
}

#[test]
fn a_part_into_the_directory_or_cut_short_is_damage() {
    let xml = b"<p:presentation/>".repeat(64);
    let bytes = zip(
        &xml,
        Shape {
            deflate: true,
            ..Shape::default()
        },
    );
    let dir = bytes
        .windows(4)
        .position(|w| w == b"PK\x01\x02")
        .expect("a record");
    let data = 30 + NAME.len();
    let sized = |size: usize| {
        let mut out = bytes.clone();
        out[dir + 20..dir + 24].copy_from_slice(&(size as u32).to_le_bytes());
        read(&out, NAME)
    };
    assert!(sized(dir - data).is_ok(), "up to the directory");
    assert_eq!(key(sized(dir - data + 1)), DAMAGED, "into the directory");
    for short in [0, 3] {
        assert_eq!(key(sized(short)), DAMAGED, "{short} bytes of stream");
    }
}

#[test]
fn a_directory_past_its_end_record_is_damage() {
    let bytes = zip(b"<p:presentation/>", Shape::default());
    let end = bytes
        .windows(4)
        .rposition(|w| w == b"PK\x05\x06")
        .expect("an end");
    let mut long = bytes.clone();
    long[end + 12] += 1;
    assert_eq!(key(read(&long, NAME)), DAMAGED);
    let mut many = bytes.clone();
    many[end + 10] = 2;
    assert_eq!(key(read(&many, NAME)), DAMAGED);
    // Another disk, or records on more than this one.
    for at in [4, 6, 8] {
        let mut split = bytes.clone();
        split[end + at] = 2;
        assert_eq!(key(read(&split, NAME)), DAMAGED, "end record +{at}");
    }
}

/// Bytes with eight at `at` set to `value`.
fn with(bytes: &[u8], at: usize, value: u64) -> Vec<u8> {
    let mut out = bytes.to_vec();
    out[at..at + 8].copy_from_slice(&value.to_le_bytes());
    out
}

/// Bytes with four at `at` set to `value`.
fn with4(bytes: &[u8], at: usize, value: u32) -> Vec<u8> {
    let mut out = bytes.to_vec();
    out[at..at + 4].copy_from_slice(&value.to_le_bytes());
    out
}

#[test]
fn the_zip64_fixture_reads_and_its_records_are_bounded() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
    let bytes = std::fs::read(fixtures.join("show/sections-zip64.pptx")).expect("reads");
    let plain = std::fs::read(fixtures.join("show/sections.pptx")).expect("reads");
    assert_eq!(
        read(&bytes, NAME).expect("zip64"),
        read(&plain, NAME).expect("plain")
    );
    assert_eq!(names(&bytes).expect("names"), names(&plain).expect("names"));
    let at = |sign: &[u8]| bytes.windows(4).rposition(|w| w == sign).expect("a record");
    let (locator, record) = (at(b"PK\x06\x07"), at(b"PK\x06\x06"));
    let damaged = |bytes: Vec<u8>| assert_eq!(key(read(&bytes, NAME)), DAMAGED);
    damaged(with(&bytes, locator + 8, u64::MAX));
    damaged(with(&bytes, record + 4, u64::MAX));
    let many = with(&bytes, record + 24, u64::MAX >> 1);
    damaged(with(&many, record + 32, u64::MAX >> 1));
    damaged(with(&bytes, record + 24, 1));
    damaged(with4(&bytes, locator + 4, 1));
    damaged(with4(&bytes, locator + 16, 2));
    damaged(with4(&bytes, locator + 16, 0));
    let end = at(b"PK\x05\x06");
    let mut here = bytes.clone();
    here[end + 8..end + 10].copy_from_slice(&[1, 0]);
    damaged(here.clone());
    here[end + 10..end + 12].copy_from_slice(&[1, 0]);
    damaged(here);
    damaged(with4(&bytes, record + 16, 1));
    damaged(with4(&bytes, record + 20, 1));
    damaged(with(&bytes, record + 40, u64::MAX));
    // The directory runs one byte into the zip64 record.
    let len = u64::from_le_bytes(bytes[record + 40..record + 48].try_into().expect("eight"));
    damaged(with(&bytes, record + 40, len + 1));
    damaged(with(&bytes, record + 48, record as u64));
    // The part's two sizes swapped.
    let central = bytes
        .windows(NAME.len())
        .rposition(|w| w == NAME.as_bytes())
        .expect("the part's record")
        - 46;
    let extra = central + 46 + NAME.len() + 4;
    let mut swapped = bytes.clone();
    swapped[extra..extra + 8].copy_from_slice(&bytes[extra + 8..extra + 16]);
    swapped[extra + 8..extra + 16].copy_from_slice(&bytes[extra..extra + 8]);
    damaged(swapped);
}
