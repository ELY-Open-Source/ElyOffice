//! The C shim's calls; each failure leaves a message behind.

use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    io, ptr,
};

#[repr(C)]
pub struct Context {
    _private: [u8; 0],
}

#[repr(C)]
pub struct Document {
    _private: [u8; 0],
}

#[repr(C)]
pub struct DisplayList {
    _private: [u8; 0],
}

unsafe extern "C" {
    fn ely_error() -> *const c_char;
    fn ely_error_code() -> c_int;
    fn ely_init() -> *mut Context;
    fn ely_open(ctx: *mut Context, path: *const c_char, out: *mut *mut Document) -> c_int;
    fn ely_close(ctx: *mut Context, doc: *mut Document);
    fn ely_kind(ctx: *mut Context, doc: *mut Document) -> c_int;
    fn ely_needs_password(ctx: *mut Context, doc: *mut Document) -> c_int;
    fn ely_authenticate(ctx: *mut Context, doc: *mut Document, password: *const c_char) -> c_int;
    fn ely_count_pages(ctx: *mut Context, doc: *mut Document, out: *mut c_int) -> c_int;
    fn ely_page_bounds(ctx: *mut Context, doc: *mut Document, page: c_int, out: *mut f32) -> c_int;
    fn ely_render(
        ctx: *mut Context,
        doc: *mut Document,
        page: c_int,
        scale: f32,
        rotate: c_int,
        tile: *const c_int,
        bgra: *mut u8,
    ) -> c_int;
    fn ely_page_list(
        ctx: *mut Context,
        doc: *mut Document,
        page: c_int,
        max_own: usize,
        max_bytes: usize,
        out: *mut *mut DisplayList,
        bounds: *mut f32,
        cost: *mut usize,
    ) -> c_int;
    fn ely_drop_list(ctx: *mut Context, list: *mut DisplayList);
    fn ely_render_list(
        ctx: *mut Context,
        list: *mut DisplayList,
        bounds: *const f32,
        scale: f32,
        rotate: c_int,
        tile: *const c_int,
        bgra: *mut u8,
    ) -> c_int;
    fn ely_text(
        ctx: *mut Context,
        doc: *mut Document,
        page: c_int,
        data: *mut *mut u8,
        len: *mut usize,
    ) -> c_int;
    fn ely_search(
        ctx: *mut Context,
        doc: *mut Document,
        page: c_int,
        needle: *const c_char,
        data: *mut *mut u8,
        len: *mut usize,
    ) -> c_int;
    fn ely_outline(
        ctx: *mut Context,
        doc: *mut Document,
        data: *mut *mut u8,
        len: *mut usize,
    ) -> c_int;
    fn ely_free(ctx: *mut Context, data: *mut c_void);
    fn ely_script_font(data: *const u8, len: usize);
}

/// Great Vibes (OFL), for typed signatures.
static SCRIPT: &[u8] = include_bytes!("../fonts/GreatVibes-Regular.ttf");

/// Hands MuPDF the script face, alive while the worker is.
pub fn script_font() {
    unsafe { ely_script_font(SCRIPT.as_ptr(), SCRIPT.len()) }
}

fn error() -> io::Error {
    let text = unsafe { CStr::from_ptr(ely_error()) };
    let code = unsafe { ely_error_code() };
    io::Error::other(Failed {
        code,
        text: text.to_string_lossy().into_owned(),
    })
}

/// MuPDF's error: words for replies, class for logs.
#[derive(Debug)]
struct Failed {
    code: c_int,
    text: String,
}

impl std::fmt::Display for Failed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::error::Error for Failed {}

/// MuPDF's class of `error` (fz_error_type), for logs.
pub(crate) fn class(error: &io::Error) -> Option<&'static str> {
    let failed = error.get_ref()?.downcast_ref::<Failed>()?;
    // Names in fz_error_type's order.
    const NAMES: [&str; 12] = [
        "none",
        "generic",
        "system",
        "library",
        "argument",
        "limit",
        "unsupported",
        "format",
        "syntax",
        "try later",
        "abort",
        "repaired",
    ];
    Some(
        usize::try_from(failed.code)
            .ok()
            .and_then(|code| NAMES.get(code).copied())
            .unwrap_or("unknown"),
    )
}

pub(crate) fn checked(code: c_int) -> io::Result<c_int> {
    match code {
        -1 => Err(error()),
        other => Ok(other),
    }
}

pub(crate) fn text(value: &str) -> io::Result<CString> {
    CString::new(value).map_err(|_| io::Error::other("text with a NUL byte"))
}

pub(crate) fn page(number: usize) -> io::Result<c_int> {
    c_int::try_from(number).map_err(|_| io::Error::other("a page number too large"))
}

/// The one MuPDF context; the worker is single threaded.
pub struct Mupdf {
    pub(crate) ctx: *mut Context,
}

/// An open document, closed by `Mupdf::close`.
pub struct Open(pub(crate) *mut Document);

/// A cached page display list, dropped by `Mupdf::drop_list`.
pub struct PageList {
    ptr: *mut DisplayList,
    bounds: [f32; 4],
    pub(crate) cost: usize,
}

impl Mupdf {
    pub fn new() -> io::Result<Self> {
        let ctx = unsafe { ely_init() };
        match ctx.is_null() {
            true => Err(error()),
            false => Ok(Mupdf { ctx }),
        }
    }

    pub fn open(&self, path: &str) -> io::Result<Open> {
        let path = text(path)?;
        let mut doc = ptr::null_mut();
        checked(unsafe { ely_open(self.ctx, path.as_ptr(), &mut doc) })?;
        Ok(Open(doc))
    }

    /// 1 for a PDF, 2 for an EPUB, 0 otherwise.
    pub fn kind(&self, doc: &Open) -> io::Result<c_int> {
        checked(unsafe { ely_kind(self.ctx, doc.0) })
    }

    pub fn close(&self, doc: Open) {
        unsafe { ely_close(self.ctx, doc.0) }
    }

    pub fn locked(&self, doc: &Open) -> io::Result<bool> {
        checked(unsafe { ely_needs_password(self.ctx, doc.0) }).map(|locked| locked != 0)
    }

    /// MuPDF's access bits; 0 is refused, 4 the owner.
    pub fn unlock(&self, doc: &Open, password: &str) -> io::Result<u32> {
        let password = text(password)?;
        checked(unsafe { ely_authenticate(self.ctx, doc.0, password.as_ptr()) })
            .map(|access| access as u32)
    }

    pub fn pages(&self, doc: &Open) -> io::Result<usize> {
        let mut count = 0;
        checked(unsafe { ely_count_pages(self.ctx, doc.0, &mut count) })?;
        usize::try_from(count).map_err(io::Error::other)
    }

    pub fn bounds(&self, doc: &Open, number: usize) -> io::Result<[f32; 4]> {
        let mut out = [0f32; 4];
        checked(unsafe { ely_page_bounds(self.ctx, doc.0, page(number)?, out.as_mut_ptr()) })?;
        Ok(out)
    }

    pub fn render(
        &self,
        doc: &Open,
        number: usize,
        (scale, rotate): (f32, i32),
        tile: [i32; 4],
    ) -> io::Result<Vec<u8>> {
        let (Ok(w), Ok(h)) = (usize::try_from(tile[2]), usize::try_from(tile[3])) else {
            return Err(io::Error::other("a tile of negative size"));
        };
        let bytes = w
            .checked_mul(h)
            .and_then(|pixels| pixels.checked_mul(4))
            .ok_or_else(|| io::Error::other("a tile too large"))?;
        let mut pixels = vec![0u8; bytes];
        let code = unsafe {
            ely_render(
                self.ctx,
                doc.0,
                page(number)?,
                scale,
                rotate,
                tile.as_ptr(),
                pixels.as_mut_ptr(),
            )
        };
        checked(code)?;
        Ok(pixels)
    }

    /// A page's list; `None` past a budget draws directly.
    pub fn page_list(
        &self,
        doc: &Open,
        number: usize,
        (max_own, max_bytes): (usize, usize),
    ) -> io::Result<Option<PageList>> {
        let (mut ptr, mut bounds, mut cost) = (ptr::null_mut(), [0f32; 4], usize::MAX);
        checked(unsafe {
            ely_page_list(
                self.ctx,
                doc.0,
                page(number)?,
                max_own,
                max_bytes,
                &mut ptr,
                bounds.as_mut_ptr(),
                &mut cost,
            )
        })?;
        Ok((!ptr.is_null()).then_some(PageList { ptr, bounds, cost }))
    }

    pub fn drop_list(&self, list: PageList) {
        unsafe { ely_drop_list(self.ctx, list.ptr) }
    }

    pub fn render_list(
        &self,
        list: &PageList,
        (scale, rotate): (f32, i32),
        tile: [i32; 4],
    ) -> io::Result<Vec<u8>> {
        let (Ok(w), Ok(h)) = (usize::try_from(tile[2]), usize::try_from(tile[3])) else {
            return Err(io::Error::other("a tile of negative size"));
        };
        let bytes = w
            .checked_mul(h)
            .and_then(|pixels| pixels.checked_mul(4))
            .ok_or_else(|| io::Error::other("a tile too large"))?;
        let mut pixels = vec![0u8; bytes];
        let code = unsafe {
            ely_render_list(
                self.ctx,
                list.ptr,
                list.bounds.as_ptr(),
                scale,
                rotate,
                tile.as_ptr(),
                pixels.as_mut_ptr(),
            )
        };
        checked(code)?;
        Ok(pixels)
    }

    /// Frees memory the shim handed over.
    pub(crate) fn free(&self, data: *mut u8) {
        unsafe { ely_free(self.ctx, data.cast()) }
    }

    /// Takes a buffer the shim made, then frees it.
    pub(crate) fn owned(
        &self,
        call: impl FnOnce(*mut *mut u8, *mut usize) -> c_int,
    ) -> io::Result<Vec<u8>> {
        let (mut data, mut len) = (ptr::null_mut(), 0usize);
        checked(call(&mut data, &mut len))?;
        let bytes = match data.is_null() {
            true => Vec::new(),
            false => unsafe { std::slice::from_raw_parts(data, len) }.to_vec(),
        };
        unsafe { ely_free(self.ctx, data.cast()) };
        Ok(bytes)
    }

    pub fn text(&self, doc: &Open, number: usize) -> io::Result<Vec<u8>> {
        let number = page(number)?;
        self.owned(|data, len| unsafe { ely_text(self.ctx, doc.0, number, data, len) })
    }

    pub fn outline(&self, doc: &Open) -> io::Result<Vec<u8>> {
        self.owned(|data, len| unsafe { ely_outline(self.ctx, doc.0, data, len) })
    }

    /// Each hit as its quad count, then its quads.
    pub fn search(&self, doc: &Open, number: usize, needle: &str) -> io::Result<Vec<u8>> {
        let (needle, number) = (text(needle)?, page(number)?);
        self.owned(|data, len| unsafe {
            ely_search(self.ctx, doc.0, number, needle.as_ptr(), data, len)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Keeps `path` open with no sharing while it lives.
    #[cfg(windows)]
    fn unreadable(path: &std::path::Path) -> std::fs::File {
        use std::os::windows::fs::OpenOptionsExt;
        std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path)
            .expect("held")
    }

    /// Takes every permission from `path`; the old ones return.
    #[cfg(unix)]
    fn unreadable(path: &std::path::Path) -> std::fs::Permissions {
        use std::os::unix::fs::PermissionsExt;
        let old = std::fs::metadata(path).expect("its metadata").permissions();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o000))
            .expect("no permissions");
        old
    }

    /// MuPDF's class for opening `path`, which must fail.
    fn refused(mupdf: &Mupdf, path: &std::path::Path) -> Option<&'static str> {
        match mupdf.open(path.to_str().expect("utf-8")) {
            Ok(open) => {
                mupdf.close(open);
                panic!("{} opened", path.display())
            }
            Err(error) => class(&error),
        }
    }

    #[test]
    fn a_read_failure_is_told_from_a_bad_file() {
        let mupdf = Mupdf::new().expect("MuPDF");
        let dir = tempfile::tempdir().expect("a temp dir");
        // A file no one else may read: a system error.
        let held = dir.path().join("held.pdf");
        std::fs::write(&held, b"%PDF-1.7").expect("written");
        let _guard = unreadable(&held);
        assert_eq!(refused(&mupdf, &held), Some("system"));
        // Bytes that read but parse as no PDF.
        let cut = dir.path().join("cut.pdf");
        std::fs::write(
            &cut,
            b"%PDF-1.7
1 0 obj <<",
        )
        .expect("written");
        let class = refused(&mupdf, &cut);
        assert!(class.is_some() && class != Some("system"), "{class:?}");
    }

    /// Runs `first`, `second` on another thread, then `last`.
    fn interleaved<T: Send>(
        first: impl FnOnce(&Mupdf) + Send,
        second: impl FnOnce(&Mupdf) + Send,
        last: impl FnOnce(&Mupdf) -> T + Send,
    ) -> T {
        let (went, go) = std::sync::mpsc::channel();
        let (done, back) = std::sync::mpsc::channel();
        std::thread::scope(|scope| {
            let mine = scope.spawn(move || {
                let mupdf = Mupdf::new().expect("MuPDF");
                first(&mupdf);
                went.send(()).expect("sent");
                back.recv().expect("the other thread");
                last(&mupdf)
            });
            scope.spawn(move || {
                go.recv().expect("the first thread");
                second(&Mupdf::new().expect("MuPDF"));
                done.send(()).expect("sent");
            });
            mine.join().expect("the first thread")
        })
    }

    /// Opens and closes `path` without reading the error back.
    fn open_raw(mupdf: &Mupdf, path: &std::path::Path) -> c_int {
        let path = text(path.to_str().expect("utf-8")).expect("a path");
        let mut doc = ptr::null_mut();
        let code = unsafe { ely_open(mupdf.ctx, path.as_ptr(), &mut doc) };
        if code == 0 {
            unsafe { ely_close(mupdf.ctx, doc) };
        }
        code
    }

    #[test]
    fn each_thread_reads_its_own_last_error() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let (one, two) = (dir.path().join("one.pdf"), dir.path().join("two.pdf"));
        let said = interleaved(
            |mupdf| assert_ne!(open_raw(mupdf, &one), 0, "one is missing"),
            |mupdf| assert_ne!(open_raw(mupdf, &two), 0, "two is missing"),
            |_| error().to_string(),
        );
        assert!(said.contains("one.pdf"), "{said}");
    }

    #[test]
    fn each_thread_reads_its_own_open_warnings() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let page: &[(f32, f32, &[&str])] = &[(612.0, 792.0, &["Text"])];
        let good = ely_pdf_engine::sample::pdf(page, &[]);
        let at = good
            .windows(10)
            .rposition(|w| {
                w == b"startxref
"
            })
            .expect("startxref")
            + 10;
        let mut broken = good[..at].to_vec();
        broken.extend_from_slice(
            b"9
%%EOF
",
        );
        let (bad, fine) = (dir.path().join("bad.pdf"), dir.path().join("fine.pdf"));
        std::fs::write(&bad, broken).expect("written");
        std::fs::write(&fine, good).expect("written");
        let warned = interleaved(
            |mupdf| assert_eq!(open_raw(mupdf, &bad), 0, "bad opens repaired"),
            |mupdf| assert_eq!(open_raw(mupdf, &fine), 0, "fine opens"),
            |_| crate::output::open_warnings(),
        );
        assert!(!warned.is_empty(), "the repair warnings stay");
    }
}
