//! Currently only support utf8 mode

#![no_std]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

#[cfg(feature = "std")]
use std::io::{self, Write};

const UTF8_START: &[u8] = &[0x1B, 0x25, 0x47];
const UTF8_END: &[u8] = &[0x1B, 0x25, 0x40];

/// Wrapper for reduce allocation
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct CText<'s> {
    utf8: &'s str,
}

impl<'s> fmt::Debug for CText<'s> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.utf8)
    }
}

impl<'s> fmt::Display for CText<'s> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.utf8)
    }
}

impl<'s> CText<'s> {
    pub const fn new(utf8: &'s str) -> Self {
        Self { utf8 }
    }

    pub const fn len(self) -> usize {
        self.utf8.len() + UTF8_START.len() + UTF8_END.len()
    }

    #[cfg(feature = "std")]
    pub fn write(self, mut out: impl Write) -> io::Result<usize> {
        let mut writed = 0;
        writed += out.write(UTF8_START)?;
        writed += out.write(self.utf8.as_bytes())?;
        writed += out.write(UTF8_END)?;
        Ok(writed)
    }
}

/// Encoding utf8 to COMPOUND_TEXT with utf8 escape
pub fn utf8_to_compound_text(text: &str) -> Vec<u8> {
    let mut ret = Vec::with_capacity(text.len() + 6);
    ret.extend_from_slice(UTF8_START);
    ret.extend_from_slice(text.as_bytes());
    ret.extend_from_slice(UTF8_END);
    ret
}

#[derive(Debug, Clone)]
pub enum DecodeError {
    InvalidEncoding,
    UnsupportedEncoding,
    Utf8Error(alloc::string::FromUtf8Error),
}

impl From<alloc::string::FromUtf8Error> for DecodeError {
    fn from(err: alloc::string::FromUtf8Error) -> Self {
        DecodeError::Utf8Error(err)
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEncoding => write!(f, "Invalid compound text"),
            Self::UnsupportedEncoding => write!(f, "This encoding is not supported yet"),
            Self::Utf8Error(e) => write!(f, "Not a valid utf8 {}", e),
        }
    }
}

/// A character set a compound text segment designates.
#[derive(Clone, Copy)]
enum Set {
    Ascii,
    /// JIS X 0201 Roman: yen and overline replace backslash and tilde.
    JisRoman,
    Latin1,
    /// GB2312, JIS X 0208 or KS C 5601, read as their EUC form.
    Double(&'static encoding_rs::Encoding),
}

/// What one escape sequence does.
enum Escape {
    Gl(Set),
    Gr(Set),
    Utf8,
}

/// The escape at the start of `bytes` and its length.
fn escape(bytes: &[u8]) -> Result<(usize, Escape), DecodeError> {
    let double = |last: Option<&u8>| match last {
        Some(b'A') => Ok(Set::Double(encoding_rs::GBK)),
        Some(b'B') => Ok(Set::Double(encoding_rs::EUC_JP)),
        Some(b'C') => Ok(Set::Double(encoding_rs::EUC_KR)),
        Some(_) => Err(DecodeError::UnsupportedEncoding),
        None => Err(DecodeError::InvalidEncoding),
    };
    match bytes.get(1..3).ok_or(DecodeError::InvalidEncoding)? {
        [b'(', b'B'] => Ok((3, Escape::Gl(Set::Ascii))),
        [b'(', b'J'] => Ok((3, Escape::Gl(Set::JisRoman))),
        [b'-', b'A'] => Ok((3, Escape::Gr(Set::Latin1))),
        [b'$', b'('] => Ok((4, Escape::Gl(double(bytes.get(3))?))),
        [b'$', b')'] => Ok((4, Escape::Gr(double(bytes.get(3))?))),
        [b'%', b'G'] => Ok((3, Escape::Utf8)),
        _ => Err(DecodeError::UnsupportedEncoding),
    }
}

/// Appends a run of bytes from one half, GL or GR, read in `set`.
fn decode_run(set: Set, run: &[u8], out: &mut String) -> Result<(), DecodeError> {
    match set {
        Set::Ascii => out.extend(run.iter().map(|&b| char::from(b))),
        Set::JisRoman => out.extend(run.iter().map(|&b| match b {
            0x5C => '\u{A5}',
            0x7E => '\u{203E}',
            b => char::from(b),
        })),
        Set::Latin1 if run.iter().all(|&b| b >= 0xA0) => out.extend(run.iter().map(|&b| char::from(b))),
        Set::Latin1 => return Err(DecodeError::InvalidEncoding),
        Set::Double(encoding) => {
            let mut pending = Vec::new();
            for &b in run {
                // Controls and space stay single bytes.
                if b & 0x7F <= 0x20 || b & 0x7F == 0x7F {
                    double(encoding, &pending, out)?;
                    pending.clear();
                    if b >= 0x80 {
                        return Err(DecodeError::InvalidEncoding);
                    }
                    out.push(char::from(b));
                } else {
                    pending.push(b | 0x80);
                }
            }
            double(encoding, &pending, out)?;
        }
    }
    Ok(())
}

fn double(encoding: &'static encoding_rs::Encoding, euc: &[u8], out: &mut String) -> Result<(), DecodeError> {
    let text = encoding
        .decode_without_bom_handling_and_without_replacement(euc)
        .ok_or(DecodeError::InvalidEncoding)?;
    out.push_str(&text);
    Ok(())
}

/// Decodes COMPOUND_TEXT: GL starts as ASCII, GR as Latin-1.
pub fn compound_text_to_utf8(bytes: &[u8]) -> Result<String, DecodeError> {
    let (mut gl, mut gr) = (Set::Ascii, Set::Latin1);
    let mut out = String::with_capacity(bytes.len());
    let mut rest = bytes;
    while let Some(&first) = rest.first() {
        if first == 0x1B {
            let (len, change) = escape(rest)?;
            rest = &rest[len..];
            match change {
                Escape::Gl(set) => gl = set,
                Escape::Gr(set) => gr = set,
                Escape::Utf8 => {
                    let end = rest
                        .windows(UTF8_END.len())
                        .position(|window| window == UTF8_END)
                        .ok_or(DecodeError::InvalidEncoding)?;
                    out.push_str(&String::from_utf8(rest[..end].to_vec())?);
                    rest = &rest[end + UTF8_END.len()..];
                }
            }
            continue;
        }
        let high = first >= 0x80;
        let run = rest.iter().take_while(|&&b| b != 0x1B && (b >= 0x80) == high).count();
        decode_run(if high { gr } else { gl }, &rest[..run], &mut out)?;
        rest = &rest[run..];
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn korean() {
        const UTF8: &str = "가나다";
        const COMP: &[u8] = &[
            27, 37, 71, 234, 176, 128, 235, 130, 152, 235, 139, 164, 27, 37, 64,
        ];
        assert_eq!(crate::utf8_to_compound_text(UTF8), COMP);
        assert_eq!(crate::compound_text_to_utf8(COMP).unwrap(), UTF8);
    }

    #[test]
    fn gb2312_in_gl_and_gr() {
        const GL: &[u8] = &[27, 36, 40, 65, 0x32, 0x62, 0x4A, 0x54];
        const GR: &[u8] = &[27, 36, 41, 65, 0xB2, 0xE2, 0xCA, 0xD4];
        assert_eq!(crate::compound_text_to_utf8(GL).unwrap(), "测试");
        assert_eq!(crate::compound_text_to_utf8(GR).unwrap(), "测试");
    }

    #[test]
    fn segments_mix() {
        let mut bytes = b"ab ".to_vec();
        bytes.extend_from_slice(&[27, 36, 41, 65, 0xB2, 0xE2, b' ', 0xCA, 0xD4, b'c']);
        bytes.extend_from_slice(&[27, 37, 71, 0xEA, 0xB0, 0x80, 27, 37, 64, 27, 45, 65, 0xE9]);
        assert_eq!(crate::compound_text_to_utf8(&bytes).unwrap(), "ab 测 试c가é");
    }

    #[test]
    fn jis_roman() {
        const COMP: &[u8] = &[27, 40, 74, 0x5C, b'1', 0x7E, 27, 40, 66, 0x5C];
        assert_eq!(crate::compound_text_to_utf8(COMP).unwrap(), "\u{A5}1\u{203E}\\");
    }

    #[test]
    fn ksc5601() {
        const COMP: &[u8] = &[27, 36, 41, 67, 0xB0, 0xA1];
        assert_eq!(crate::compound_text_to_utf8(COMP).unwrap(), "가");
    }

    #[test]
    fn bad_input_is_an_error() {
        use crate::DecodeError::*;
        let decode = |bytes: &[u8]| crate::compound_text_to_utf8(bytes).unwrap_err();
        assert!(matches!(decode(&[27, 45, 66, 0xA1]), UnsupportedEncoding));
        assert!(matches!(decode(&[27, 37, 71, b'a']), InvalidEncoding));
        assert!(matches!(decode(&[27, 37]), InvalidEncoding));
        assert!(matches!(decode(&[27, 36, 41, 65, 0xB2]), InvalidEncoding));
        assert!(matches!(decode(&[0x85]), InvalidEncoding));
    }

    #[test]
    fn iso_2011_jp() {
        const UTF8: &str = "東京";
        const COMP: &[u8] = &[27, 36, 40, 66, 69, 108, 53, 126];
        assert_eq!(crate::compound_text_to_utf8(COMP).unwrap(), UTF8);
    }
}
