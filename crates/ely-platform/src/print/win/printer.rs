//! The printer's settings and the global blocks the dialog trades.

use anyhow::{Context as _, bail};
use windows::{
    Win32::{
        Foundation::{GlobalFree, HGLOBAL, POINT},
        Graphics::{
            Gdi::{
                DEVMODE_DUPLEX, DEVMODEW, DM_COLLATE, DM_COPIES, DM_DUPLEX, DM_IN_BUFFER,
                DM_ORIENTATION, DM_OUT_BUFFER, DM_PAPERLENGTH, DM_PAPERSIZE, DM_PAPERWIDTH,
                DMCOLLATE_TRUE, DMDUP_HORIZONTAL, DMDUP_SIMPLEX, DMDUP_VERTICAL,
                DMORIENT_LANDSCAPE, DMORIENT_PORTRAIT, DMPAPER_USER,
            },
            Printing::{
                ClosePrinter, DocumentPropertiesW, EnumPrintersW, GetDefaultPrinterW, OpenPrinterW,
                PRINTER_ENUM_CONNECTIONS, PRINTER_ENUM_LOCAL, PRINTER_HANDLE, PRINTER_INFO_4W,
            },
        },
        Storage::Xps::{
            DC_COLLATE, DC_COPIES, DC_DUPLEX, DC_PAPERS, DC_PAPERSIZE, DeviceCapabilitiesW,
        },
        System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock},
        UI::Controls::Dialogs::DEVNAMES,
    },
    core::{PCWSTR, PWSTR},
};

use super::{Abilities, wide};
use crate::settings::Sides;

/// `printer`'s settings, set to the paper, sides and copies.
pub(super) fn settings(
    printer: &[u16],
    (width, height): (f64, f64),
    sides: Sides,
    copies: u32,
) -> anyhow::Result<Devmode> {
    let name = PCWSTR(printer.as_ptr());
    let mut handle = PRINTER_HANDLE::default();
    unsafe { OpenPrinterW(name, &mut handle, None) }.with_context(|| {
        format!(
            "the printer {} cannot be opened",
            String::from_utf16_lossy(&printer[..printer.len() - 1])
        )
    })?;
    let set = || -> anyhow::Result<Devmode> {
        let bytes = unsafe { DocumentPropertiesW(None, handle, name, None, None, 0) };
        let mut settings = Devmode::zeroed(
            usize::try_from(bytes)
                .ok()
                .filter(|&b| b >= size_of::<DEVMODEW>())
                .context("the printer gives no settings")?,
        );
        answered(unsafe {
            DocumentPropertiesW(
                None,
                handle,
                name,
                Some(settings.as_mut_ptr()),
                None,
                DM_OUT_BUFFER.0,
            )
        })?;
        // Forms stand upright, in tenths of a millimetre.
        let tenths = |points: f64| (points * 254.0 / 72.0).round();
        let (short, long) = (tenths(width.min(height)), tenths(width.max(height)));
        if long > f64::from(i16::MAX) {
            bail!("the page is larger than any paper");
        }
        let points = |tenths: i32| f64::from(tenths) * 72.0 / 254.0;
        let page = (width.min(height), width.max(height));
        let form = forms(name, &settings)?
            .into_iter()
            .find(|&(_, across, down)| crate::print::holds((points(across), points(down)), page));
        let fields = settings.fields();
        unsafe {
            let paper = &mut fields.Anonymous1.Anonymous1;
            match form {
                Some((id, ..)) => {
                    paper.dmPaperSize = id as i16;
                    fields.dmFields =
                        (fields.dmFields | DM_PAPERSIZE) & !(DM_PAPERWIDTH | DM_PAPERLENGTH);
                }
                None => {
                    paper.dmPaperSize = DMPAPER_USER as i16;
                    paper.dmPaperWidth = short as i16;
                    paper.dmPaperLength = long as i16;
                    fields.dmFields |= DM_PAPERSIZE | DM_PAPERWIDTH | DM_PAPERLENGTH;
                }
            }
            paper.dmOrientation = if width > height {
                DMORIENT_LANDSCAPE
            } else {
                DMORIENT_PORTRAIT
            } as i16;
            // The printer's own default may be more than one.
            paper.dmCopies = i16::try_from(copies).context("too many copies")?;
        }
        fields.dmCollate = DMCOLLATE_TRUE;
        fields.dmFields |= DM_ORIENTATION | DM_COPIES | DM_COLLATE;
        if let Some(duplex) = duplex(sides) {
            fields.dmDuplex = duplex;
            fields.dmFields |= DM_DUPLEX;
        }
        // The driver settles what it cannot do.
        let asked = settings.clone();
        answered(unsafe {
            DocumentPropertiesW(
                None,
                handle,
                name,
                Some(settings.as_mut_ptr()),
                Some(asked.as_ptr()),
                DM_IN_BUFFER.0 | DM_OUT_BUFFER.0,
            )
        })?;
        log::info!(
            "print: sides {sides:?}, the driver keeps duplex {}",
            settings.fields().dmDuplex.0
        );
        Ok(settings)
    };
    let settings = set();
    unsafe { ClosePrinter(handle) }?;
    settings
}

/// Fails when the driver changed the sides or copies asked.
pub(super) fn kept(settings: &mut Devmode, sides: Sides, copies: u32) -> anyhow::Result<()> {
    let now = settings.duplex();
    if duplex(sides).is_some_and(|asked| asked != now) {
        bail!("the printer does not keep the sides chosen");
    }
    if settings.copies() != (i16::try_from(copies)?, true) {
        bail!("the printer does not keep the copies chosen");
    }
    Ok(())
}

/// Sets one side in the dialog's `settings`; the rest stays.
pub(super) fn one_sided(printer: &[u16], settings: &mut Devmode) -> anyhow::Result<()> {
    let name = PCWSTR(printer.as_ptr());
    let copies = settings.copies();
    let fields = settings.fields();
    fields.dmDuplex = DMDUP_SIMPLEX;
    fields.dmFields |= DM_DUPLEX;
    let mut handle = PRINTER_HANDLE::default();
    unsafe { OpenPrinterW(name, &mut handle, None) }.context("the printer cannot be opened")?;
    let set = || -> anyhow::Result<Devmode> {
        // The driver may have changed since the dialog.
        let bytes = unsafe { DocumentPropertiesW(None, handle, name, None, None, 0) };
        let bytes = usize::try_from(bytes).context("the printer gives no settings")?;
        let mut merged = Devmode::zeroed(bytes.max(settings.bytes));
        answered(unsafe {
            DocumentPropertiesW(
                None,
                handle,
                name,
                Some(merged.as_mut_ptr()),
                Some(settings.as_ptr()),
                DM_IN_BUFFER.0 | DM_OUT_BUFFER.0,
            )
        })?;
        Ok(merged)
    };
    let merged = set();
    unsafe { ClosePrinter(handle) }?;
    *settings = merged?;
    if settings.duplex() != DMDUP_SIMPLEX {
        bail!("the printer does not keep the sides chosen");
    }
    if settings.copies() != copies {
        bail!("the printer does not keep the copies chosen");
    }
    Ok(())
}

/// Windows calls long-edge binding vertical.
fn duplex(sides: Sides) -> Option<DEVMODE_DUPLEX> {
    match sides {
        Sides::Printer => None,
        Sides::One => Some(DMDUP_SIMPLEX),
        Sides::Long => Some(DMDUP_VERTICAL),
        Sides::Short => Some(DMDUP_HORIZONTAL),
    }
}

/// Ids are 16 bits: more forms would repeat one.
const FORMS: usize = 1 << 16;

/// The printer's forms: id, then size in tenth millimetres.
fn forms(printer: PCWSTR, settings: &Devmode) -> anyhow::Result<Vec<(u16, i32, i32)>> {
    // Neither answer takes a length, and forms come and go.
    let mut ids = vec![0u16; FORMS];
    let mut sizes = vec![POINT::default(); FORMS];
    let ask = |what, into| unsafe {
        DeviceCapabilitiesW(
            printer,
            PCWSTR::null(),
            what,
            Some(into),
            Some(settings.as_ptr()),
        )
    };
    let listed = ask(DC_PAPERS, PWSTR(ids.as_mut_ptr()));
    let sized = ask(DC_PAPERSIZE, PWSTR(sizes.as_mut_ptr().cast()));
    let count = usize::try_from(listed).context("the printer lists no forms")?;
    if listed != sized {
        bail!("the printer's forms changed while read");
    }
    Ok(ids
        .into_iter()
        .zip(sizes)
        .take(count)
        .map(|(id, size)| (id, size.x, size.y))
        .collect())
}

/// What the driver does on `paper`; fails when away.
pub(super) fn speaks(printer: &[u16], paper: (f64, f64)) -> anyhow::Result<Abilities> {
    let ask = |what| unsafe {
        DeviceCapabilitiesW(PCWSTR(printer.as_ptr()), PCWSTR::null(), what, None, None)
    };
    let two_sided = match ask(DC_DUPLEX) {
        0 => false,
        1 => true,
        _ => bail!("the printer does not answer"),
    };
    let copies = match ask(DC_COLLATE) {
        1 => ask(DC_COPIES).max(1) as u32,
        _ => 1,
    };
    // An envelope may have one side where A4 has two.
    let mut own = settings(printer, paper, Sides::Printer, 1)?;
    let both = two_sided && own.duplex() != DMDUP_SIMPLEX;
    Ok(Abilities {
        two_sided,
        both,
        copies,
    })
}

/// Each installed printer's name, ending in a nul.
pub(super) fn listed() -> anyhow::Result<Vec<Vec<u16>>> {
    let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
    let (mut needed, mut count) = (0, 0);
    // Level 4 comes from the registry; no printer is asked.
    let _ = unsafe { EnumPrintersW(flags, PCWSTR::null(), 4, None, &mut needed, &mut count) };
    if needed == 0 {
        return Ok(Vec::new());
    }
    let mut buffer = vec![0u64; (needed as usize).div_ceil(8)];
    let bytes = unsafe {
        std::slice::from_raw_parts_mut(buffer.as_mut_ptr().cast::<u8>(), needed as usize)
    };
    unsafe {
        EnumPrintersW(
            flags,
            PCWSTR::null(),
            4,
            Some(bytes),
            &mut needed,
            &mut count,
        )
    }
    .context("the printers cannot be listed")?;
    let infos = unsafe {
        std::slice::from_raw_parts(buffer.as_ptr().cast::<PRINTER_INFO_4W>(), count as usize)
    };
    Ok(infos
        .iter()
        .map(|info| {
            let name = unsafe { info.pPrinterName.as_wide() };
            name.iter().copied().chain([0]).collect()
        })
        .collect())
}

/// The default printer's name, ending in a nul.
pub(super) fn default_printer() -> anyhow::Result<Vec<u16>> {
    let mut length = 0;
    // Asked with no buffer, it fails and gives the length.
    let _ = unsafe { GetDefaultPrinterW(None, &mut length) };
    if length == 0 {
        bail!("no default printer is set up");
    }
    let mut name = vec![0u16; length as usize];
    if !unsafe { GetDefaultPrinterW(Some(PWSTR(name.as_mut_ptr())), &mut length) }.as_bool() {
        bail!(
            "the default printer cannot be read: {}",
            std::io::Error::last_os_error()
        );
    }
    Ok(name)
}

/// Names `printer`, so the dialog keeps our settings.
pub(super) fn names(printer: &[u16]) -> Vec<u8> {
    let driver = wide("winspool");
    let header = (size_of::<DEVNAMES>() / 2) as u16;
    let offsets = [
        header,
        header + driver.len() as u16,
        header + (driver.len() + printer.len()) as u16,
        0,
    ];
    let words = offsets
        .into_iter()
        .chain(driver)
        .chain(printer.iter().copied())
        .chain([0]);
    words.flat_map(u16::to_le_bytes).collect()
}

/// A DEVNAMES block's device name, ending in a nul.
pub(super) fn device(names: HGLOBAL) -> anyhow::Result<Vec<u16>> {
    let base = lock(names)?.cast::<u16>();
    let offset = unsafe { (*base.cast::<DEVNAMES>()).wDeviceOffset } as usize;
    let start = unsafe { base.add(offset) };
    let length = (0..).take_while(|&n| unsafe { *start.add(n) } != 0).count();
    let name = unsafe { std::slice::from_raw_parts(start, length + 1) }.to_vec();
    unlock(names);
    Ok(name)
}

/// A DEVMODE with its driver's tail, kept aligned.
#[derive(Clone)]
pub(super) struct Devmode {
    words: Vec<u64>,
    bytes: usize,
}

impl Devmode {
    fn zeroed(bytes: usize) -> Self {
        Self {
            words: vec![0; bytes.div_ceil(8)],
            bytes,
        }
    }

    /// A copy of the DEVMODE in `block`.
    pub(super) fn copied(block: HGLOBAL) -> anyhow::Result<Self> {
        let bytes = unsafe { GlobalSize(block) };
        if bytes < size_of::<DEVMODEW>() {
            bail!("the dialog gave no printer settings");
        }
        let mut settings = Self::zeroed(bytes);
        let source = lock(block)?;
        unsafe {
            std::ptr::copy_nonoverlapping(
                source.cast::<u8>(),
                settings.words.as_mut_ptr().cast(),
                bytes,
            )
        };
        unlock(block);
        let fields = settings.fields();
        if usize::from(fields.dmSize) + usize::from(fields.dmDriverExtra) > bytes {
            bail!("the dialog gave broken printer settings");
        }
        Ok(settings)
    }

    pub(super) fn as_ptr(&self) -> *const DEVMODEW {
        self.words.as_ptr().cast()
    }

    fn as_mut_ptr(&mut self) -> *mut DEVMODEW {
        self.words.as_mut_ptr().cast()
    }

    /// The sides it prints; unset or unknown is one.
    fn duplex(&mut self) -> DEVMODE_DUPLEX {
        let fields = self.fields();
        match fields.dmDuplex {
            both @ (DMDUP_VERTICAL | DMDUP_HORIZONTAL) if fields.dmFields.contains(DM_DUPLEX) => {
                both
            }
            _ => DMDUP_SIMPLEX,
        }
    }

    /// How many copies, and whether each stays together.
    fn copies(&mut self) -> (i16, bool) {
        let fields = self.fields();
        let made = match fields.dmFields.contains(DM_COPIES) {
            true => unsafe { fields.Anonymous1.Anonymous1.dmCopies },
            false => 1,
        };
        let together = fields.dmFields.contains(DM_COLLATE) && fields.dmCollate == DMCOLLATE_TRUE;
        (made, together || made == 1)
    }

    fn fields(&mut self) -> &mut DEVMODEW {
        unsafe { &mut *self.as_mut_ptr() }
    }

    pub(super) fn bytes(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.words.as_ptr().cast(), self.bytes) }
    }
}

/// A movable global block holding `bytes`.
pub(super) fn global(bytes: &[u8]) -> anyhow::Result<HGLOBAL> {
    let block = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes.len()) }?;
    let target = lock(block)?;
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), target.cast(), bytes.len()) };
    unlock(block);
    Ok(block)
}

fn lock(block: HGLOBAL) -> anyhow::Result<*mut core::ffi::c_void> {
    let pointer = unsafe { GlobalLock(block) };
    if pointer.is_null() {
        bail!(
            "a printer block cannot be read: {}",
            std::io::Error::last_os_error()
        );
    }
    Ok(pointer)
}

fn unlock(block: HGLOBAL) {
    // An error here only says the block is now unlocked.
    if let Err(error) = unsafe { GlobalUnlock(block) }
        && error.code().is_err()
    {
        log::warn!("print: a printer block stays locked: {error}");
    }
}

pub(super) fn free(block: HGLOBAL) -> anyhow::Result<()> {
    if block.is_invalid() {
        return Ok(());
    }
    // Freed, it answers null; windows-rs calls that an error.
    match unsafe { GlobalFree(Some(block)) } {
        Err(error) if error.code().is_ok() => Ok(()),
        Err(error) => Err(error.into()),
        Ok(_) => bail!(
            "a printer block cannot be freed: {}",
            std::io::Error::last_os_error()
        ),
    }
}

/// DocumentProperties answers IDOK on success.
fn answered(code: i32) -> anyhow::Result<()> {
    if code < 0 {
        bail!("the printer refused its settings");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use windows::Win32::Graphics::Gdi::{DMDUP_HORIZONTAL, DMDUP_SIMPLEX, DMDUP_VERTICAL};

    use super::{duplex, kept, listed, one_sided, settings, speaks};
    use crate::settings::Sides;

    const A4: (f64, f64) = (595.0, 842.0);

    /// An installed printer whose driver prints both sides.
    fn two_sided() -> Option<Vec<u16>> {
        let mut printers = listed().expect("printers listed").into_iter();
        printers.find(|name| speaks(name, A4).is_ok_and(|able| able.two_sided))
    }

    #[test]
    fn a_two_sided_printer_starts_on_the_sides_chosen() {
        let Some(printer) = two_sided() else {
            return eprintln!("SKIP: no printer here prints both sides");
        };
        for (sides, duplex) in [
            (Sides::Long, DMDUP_VERTICAL),
            (Sides::Short, DMDUP_HORIZONTAL),
            (Sides::One, DMDUP_SIMPLEX),
        ] {
            let mut settings = settings(&printer, A4, sides, 1).expect("settings");
            assert_eq!(settings.fields().dmDuplex, duplex, "{sides:?}");
            kept(&mut settings, sides, 1).expect("the driver keeps them");
            let other = match sides {
                Sides::One => Sides::Long,
                _ => Sides::One,
            };
            kept(&mut settings, other, 1).expect_err("other sides than set");
            one_sided(&printer, &mut settings).expect("one side again");
            kept(&mut settings, Sides::One, 1).expect("whatever the dialog set");
            let most = speaks(&printer, A4).expect("answers").copies.min(3);
            let mut settings = super::settings(&printer, A4, sides, most).expect("settings");
            one_sided(&printer, &mut settings).expect("one side again");
            kept(&mut settings, Sides::One, most).expect("the copies stay");
        }
        assert_eq!(duplex(Sides::Printer), None, "the printer's own stays");
    }

    #[test]
    fn a_printer_keeps_the_copies_it_says_it_makes() {
        for printer in listed().expect("printers listed") {
            let Ok(able) = speaks(&printer, A4) else {
                continue;
            };
            let copies = able.copies.min(3);
            let mut settings = settings(&printer, A4, Sides::One, copies).expect("settings");
            kept(&mut settings, Sides::One, copies).expect("copies kept together");
            kept(&mut settings, Sides::One, copies + 1).expect_err("another count");
        }
    }
}
