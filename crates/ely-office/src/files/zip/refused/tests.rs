use super::odd::{Odd, package, parts};
use super::{Found, MOST, PARTS, found};

fn deck() -> Vec<(String, Vec<u8>)> {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/show/sections.pptx");
    parts(&std::fs::read(fixture).expect("reads"))
}

/// What a sound package of `count` parts shows.
fn sound(count: usize) -> Found {
    Found {
        told: count,
        records: count,
        ..Found::default()
    }
}

/// Where `sign` last stands in `bytes`.
fn last(bytes: &[u8], sign: &[u8]) -> usize {
    bytes
        .windows(sign.len())
        .rposition(|at| at == sign)
        .expect("it is there")
}

#[test]
fn each_oddity_is_counted_as_what_it_is() {
    let deck = deck();
    let all = deck.len();
    let see = |odd: Odd| found(&package(&deck, odd), MOST).expect("a directory");
    assert_eq!(see(Odd::default()), sound(all));
    let between = Odd {
        between: 7,
        ..Odd::default()
    };
    assert_eq!(
        see(between),
        Found {
            gaps: all,
            ..sound(all)
        }
    );
    let described = Odd {
        described: true,
        ..Odd::default()
    };
    assert_eq!(
        see(described),
        Found {
            unflagged: all,
            ..sound(all)
        }
    );
    let before = Odd {
        before: 64,
        ..Odd::default()
    };
    assert_eq!(
        see(before),
        Found {
            gaps: 1,
            ..sound(all)
        }
    );
    let heads = Odd {
        heads: true,
        ..Odd::default()
    };
    assert_eq!(
        see(heads),
        Found {
            heads: all,
            ..sound(all)
        }
    );
    let fewer = Odd {
        fewer: 1,
        ..Odd::default()
    };
    assert_eq!(
        see(fewer),
        Found {
            told: all - 1,
            ..sound(all)
        }
    );
    let mut twice = deck.clone();
    twice.push((deck[2].0.to_uppercase(), b"other".to_vec()));
    let twice = found(&package(&twice, Odd::default()), MOST).expect("a directory");
    assert_eq!(
        twice,
        Found {
            twins: 1,
            ..sound(all + 1)
        }
    );
}

#[test]
fn damaged_and_hidden_parts_are_counted() {
    let deck = deck();
    let bytes = package(&deck, Odd::default());
    let see = |bytes: &[u8]| found(bytes, MOST).expect("a directory");
    let (record, end) = (last(&bytes, b"PK\x01\x02"), last(&bytes, b"PK\x05\x06"));
    let changed = |at: usize, by: u8| {
        let mut bytes = bytes.clone();
        bytes[at] ^= by;
        see(&bytes)
    };
    let all = deck.len();
    assert_eq!(changed(35 + deck[0].0.len(), 1).broken, 1);
    assert_eq!(changed(record + 8, 1).locked, 1);
    assert_eq!(changed(record + 10, 99).methods, 1);
    // The told start skips the first record.
    let mut late = bytes.clone();
    let told = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four"));
    let first = u32::try_from(46 + deck[0].0.len()).expect("small");
    late[end + 12..end + 16].copy_from_slice(&(told(end + 12) - first).to_le_bytes());
    late[end + 16..end + 20].copy_from_slice(&(told(end + 16) + first).to_le_bytes());
    let late = see(&late);
    assert_eq!((late.told, late.records, late.strays), (all, all - 1, 1));
    let mut longer = bytes.clone();
    longer.push(0);
    assert_eq!((see(&longer).after, see(&longer).apart), (1, false));
    assert!(found(&bytes[..end], MOST).is_err(), "no directory");
    assert!(found(&bytes, 1000).expect("a directory").unread > 0);
}

#[test]
fn any_cut_or_flip_never_panics() {
    let bytes = two(Odd::default());
    for at in 0..bytes.len() {
        let _ = found(&bytes[..at], MOST);
        for bit in 0..8 {
            let mut bytes = bytes.clone();
            bytes[at] ^= 1 << bit;
            let _ = found(&bytes, MOST);
        }
    }
}

fn two(odd: Odd) -> Vec<u8> {
    let parts = [
        ("a.xml".to_owned(), b"first".to_vec()),
        ("b.xml".to_owned(), b"second".to_vec()),
    ];
    package(&parts, odd)
}

/// `two`, `edit`ed, its second record at the given place.
fn seen(odd: Odd, edit: impl Fn(&mut Vec<u8>, usize)) -> Found {
    let mut bytes = two(odd);
    let record = last(&bytes, b"PK\x01\x02");
    edit(&mut bytes, record);
    found(&bytes, MOST).expect("a directory")
}

#[test]
fn a_listed_part_is_never_called_unlisted() {
    // One byte too long, the last runs into the directory.
    let long = seen(Odd::default(), |bytes, record| {
        bytes[record + 20] += 1;
        bytes[record + 24] += 1;
    });
    assert_eq!(
        long,
        Found {
            cut: 1,
            heads: 1,
            ..sound(2)
        }
    );
    // Its record points a byte off its header.
    let off = seen(Odd::default(), |bytes, record| bytes[record + 42] += 1);
    assert_eq!(
        off,
        Found {
            lost: 1,
            gaps: 1,
            strays: 1,
            ..sound(2)
        }
    );
    // Four bytes of a hole are no header.
    let odd = Odd {
        before: 40,
        ..Odd::default()
    };
    let signed = seen(odd, |bytes, _| {
        let hole = last(bytes, b"second") + 6;
        bytes[hole..hole + 4].copy_from_slice(b"PK\x03\x04");
    });
    assert_eq!(
        signed,
        Found {
            gaps: 1,
            ..sound(2)
        }
    );
}

#[test]
fn a_flag_or_zip64_mark_hides_no_difference() {
    // Flagged in the record alone, twelve other bytes behind.
    let odd = Odd {
        before: 12,
        ..Odd::default()
    };
    let flagged = seen(odd, |bytes, record| bytes[record + 8] = 8);
    assert_eq!(
        flagged,
        Found {
            heads: 1,
            gaps: 1,
            ..sound(2)
        }
    );
    // Flagged in both: the descriptor counts only if it agrees.
    let both = |bytes: &mut Vec<u8>, record: usize| {
        let head = last(bytes, b"PK\x03\x04");
        (bytes[record + 8], bytes[head + 6]) = (8, 8);
    };
    assert_eq!(
        seen(odd, both),
        Found {
            bare: 1,
            gaps: 1,
            ..sound(2)
        }
    );
    let described = Odd {
        described: true,
        ..Odd::default()
    };
    assert_eq!(
        seen(described, both),
        Found {
            unflagged: 1,
            ..sound(2)
        }
    );
    let wrong = seen(described, |bytes, record| {
        both(bytes, record);
        let told = last(bytes, b"PK\x07\x08");
        bytes[told + 4] ^= 1;
    });
    assert_eq!((wrong.bare, wrong.gaps, wrong.unflagged), (1, 1, 1));
    // Marked zip64 with no such field: the header disagrees.
    let wide = seen(Odd::default(), |bytes, _| {
        let head = last(bytes, b"PK\x03\x04");
        bytes[head + 18..head + 22].fill(0xFF);
    });
    assert_eq!(
        wide,
        Found {
            heads: 1,
            ..sound(2)
        }
    );
}

#[test]
fn a_zip64_header_is_read_by_its_field() {
    use super::{Entry, head};
    let entry = |size: usize| Entry {
        name: "a".to_owned(),
        flags: 0,
        method: 0,
        crc: 7,
        size,
        plain: size,
        local: 0,
    };
    let mut bytes = b"PK\x03\x04\x14\0\0\0\0\0\0\0\x21\0\x07\0\0\0".to_vec();
    bytes.extend([0xFF; 8]);
    bytes.extend(b"\x01\0\x14\0a\x01\0\x10\0");
    bytes.extend([32_u64.to_le_bytes(), 32_u64.to_le_bytes()].concat());
    let agrees = |size: usize| head(&bytes, &entry(size)).expect("a header").1;
    assert!(agrees(32), "as the field says");
    assert!(!agrees(0), "the record says empty");
}

#[test]
fn too_many_parts_are_not_looked_at() {
    let mut bytes = two(Odd::default());
    let record = last(&bytes, b"PK\x01\x02");
    let end = last(&bytes, b"PK\x05\x06");
    let (one, tail) = (bytes[record..end].to_vec(), bytes[end..].to_vec());
    bytes.truncate(end);
    bytes.extend(one.repeat(PARTS));
    let start = last(&bytes[..record], b"PK\x01\x02");
    let len = u32::try_from(bytes.len() - start).expect("small");
    bytes.extend(tail);
    let end = bytes.len() - 22;
    bytes[end + 12..end + 16].copy_from_slice(&len.to_le_bytes());
    assert_eq!(found(&bytes, MOST), Err("has too many parts"));
}

#[test]
fn bytes_around_the_end_record_are_told_apart() {
    // A comment past the kernel's reach, in good order.
    let behind = seen(Odd::default(), |bytes, _| {
        let end = last(bytes, b"PK\x05\x06");
        bytes[end + 20..end + 22].copy_from_slice(&600_u16.to_le_bytes());
        bytes.extend([b' '; 600]);
    });
    assert_eq!(
        behind,
        Found {
            after: 600,
            ..sound(2)
        }
    );
    let before = seen(Odd::default(), |bytes, _| {
        let end = last(bytes, b"PK\x05\x06");
        bytes.splice(end..end, [0; 30]);
    });
    assert_eq!(
        before,
        Found {
            apart: true,
            ..sound(2)
        }
    );
    // Padding told as directory stops the count, no more.
    let padded = seen(Odd::default(), |bytes, _| {
        let end = last(bytes, b"PK\x05\x06");
        bytes[end + 12] += 30;
        bytes.splice(end..end, [0; 30]);
    });
    assert_eq!(
        padded,
        Found {
            stuck: true,
            ..sound(2)
        }
    );
}

#[test]
fn names_the_kernel_refuses_are_counted() {
    let see = |name: &str| {
        let bytes = package(&[(name.to_owned(), b"x".to_vec())], Odd::default());
        found(&bytes, MOST).expect("a directory")
    };
    for name in [
        "a.png?x=1",
        "a:b",
        "a\"b",
        "a\nb",
        "/a",
        "..",
        "a/../b",
        "a/.",
        "\u{1F600}.png",
    ] {
        let names = Found {
            names: 1,
            ..sound(1)
        };
        assert_eq!(see(name), names, "{name}");
    }
    for name in [
        "a\\b.xml",
        "a/...",
        "a..b/.c",
        "[Content_Types].xml",
        "图.png",
    ] {
        assert_eq!(see(name), sound(1), "{name}");
    }
}

#[test]
fn only_the_flags_the_kernel_compares_count() {
    let head = |byte: usize, bit: u8| {
        seen(Odd::default(), |bytes, _| {
            let head = last(bytes, b"PK\x03\x04");
            bytes[head + 6 + byte] = bit;
        })
    };
    assert_eq!(head(1, 8), sound(2), "the names' encoding");
    assert_eq!(head(0, 6), sound(2), "the packing's effort");
    assert_eq!(head(0, 1).heads, 1, "encrypted");
}

#[test]
fn a_record_that_does_not_read_calls_no_part_unlisted() {
    let parts = ["a", "b", "c"].map(|name| (name.to_owned(), b"x".to_vec()));
    let mut bytes = package(&parts, Odd::default());
    let second = last(&bytes, b"PK\x01\x02") - 47;
    bytes[second] = 0;
    assert_eq!(
        found(&bytes, MOST).expect("a directory"),
        Found {
            told: 3,
            stuck: true,
            ..sound(1)
        }
    );
}

/// Counts the bytes taken from it.
struct Endless<'a>(&'a std::cell::Cell<usize>);

impl std::io::Read for Endless<'_> {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        self.0.set(self.0.get() + into.len());
        Ok(into.len())
    }
}

#[test]
fn a_part_unpacks_one_byte_past_its_told_size_at_most() {
    let taken = std::cell::Cell::new(0);
    assert!(super::sum(Endless(&taken), 3).is_err(), "longer than told");
    assert_eq!(taken.get(), 4);
}

#[test]
fn packed_bytes_count_toward_the_work() {
    let bytes = two(Odd::default());
    let see = |most: usize| found(&bytes, most).expect("a directory").unread;
    // Five and six bytes, stored: twice each.
    assert_eq!([see(22), see(21), see(9)], [0, 1, 2]);
}

#[test]
fn a_cut_part_leaves_what_an_earlier_one_covers() {
    use super::holes;
    // A header no record points to, inside the first part.
    let mut body = [0; 128];
    body[96..100].copy_from_slice(b"PK\x03\x04");
    body[122] = 1;
    let see = |spans: &[(usize, Option<usize>)]| {
        let mut found = Found::default();
        holes(&body, spans.to_vec(), &mut found);
        (found.gaps, found.strays, found.overlaps)
    };
    assert_eq!(
        see(&[(0, Some(128)), (32, None), (64, Some(96))]),
        (0, 0, 2),
        "all of it is the first part's"
    );
    assert_eq!(see(&[(0, None), (64, Some(90))]), (1, 1, 0));
    assert_eq!(see(&[(0, Some(64)), (64, None)]), (0, 0, 0));
}
