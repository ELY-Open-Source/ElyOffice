//! Packages laid out as other programs leave them, for tests.

/// How a package strays from the kernel's strict reading.
#[derive(Clone, Copy, Default)]
pub struct Odd {
    /// Zero bytes after each part.
    pub between: usize,
    /// Zero bytes before the directory.
    pub before: usize,
    /// A data descriptor follows, its flag unset.
    pub described: bool,
    /// The parts' own headers name no checksum.
    pub heads: bool,
    /// Records the end leaves out of its count.
    pub fewer: u16,
}

/// The parts of a sound package, in its order.
pub fn parts(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let names = super::super::names(bytes).expect("a sound package");
    names
        .into_iter()
        .filter(|name| !name.ends_with('/'))
        .map(|name| {
            let part = super::super::read(bytes, &name).expect("it reads");
            (name, part.expect("it is there"))
        })
        .collect()
}

/// A stored package of `parts`, as `odd` says.
pub fn package(parts: &[(String, Vec<u8>)], odd: Odd) -> Vec<u8> {
    let (mut out, mut dir) = (Vec::new(), Vec::new());
    for (name, part) in parts {
        let mut crc = flate2::Crc::new();
        crc.update(part);
        let (crc, len) = (crc.sum(), part.len() as u32);
        let facts = |crc: u32| {
            // Version, flags, stored, time and date.
            let mut facts = vec![20, 0, 0, 0, 0, 0, 0, 0, 33, 0];
            for word in [crc, len, len] {
                facts.extend(word.to_le_bytes());
            }
            facts.extend((name.len() as u16).to_le_bytes());
            facts.extend([0, 0]);
            facts
        };
        dir.extend(b"PK\x01\x02\x14\0");
        dir.extend(facts(crc));
        dir.extend([0; 10]);
        dir.extend((out.len() as u32).to_le_bytes());
        dir.extend(name.as_bytes());
        out.extend(b"PK\x03\x04");
        out.extend(facts(if odd.heads { 0 } else { crc }));
        out.extend(name.as_bytes());
        out.extend(part);
        if odd.described {
            out.extend(b"PK\x07\x08");
            for word in [crc, len, len] {
                out.extend(word.to_le_bytes());
            }
        }
        out.extend(vec![0; odd.between]);
    }
    out.extend(vec![0; odd.before]);
    let start = out.len() as u32;
    out.extend(&dir);
    out.extend(b"PK\x05\x06\0\0\0\0");
    let count = (parts.len() as u16 - odd.fewer).to_le_bytes();
    out.extend([count, count].concat());
    out.extend((dir.len() as u32).to_le_bytes());
    out.extend(start.to_le_bytes());
    out.extend([0, 0]);
    out
}
