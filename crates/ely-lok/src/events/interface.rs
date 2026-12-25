//! The system's interface fonts, which no document asked for.

type Missing = Vec<(String, Vec<String>)>;

/// The missing fonts, without the system's own.
pub(super) fn asked(missing: Missing) -> Missing {
    without(missing, &families())
}

fn without(mut missing: Missing, own: &[String]) -> Missing {
    missing.retain(|(name, _)| !own.contains(name));
    missing
}

/// The families Windows draws menus, captions and dialogs in.
#[cfg(windows)]
fn families() -> Vec<String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        NONCLIENTMETRICSW, SPI_GETNONCLIENTMETRICS, SystemParametersInfoW,
    };
    let size = size_of::<NONCLIENTMETRICSW>() as u32;
    let mut metrics = NONCLIENTMETRICSW {
        cbSize: size,
        ..Default::default()
    };
    let read = unsafe {
        SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, size, (&raw mut metrics).cast(), 0)
    };
    if read == 0 {
        let error = std::io::Error::last_os_error();
        log::warn!("lok-worker: the interface fonts are unread: {error}");
        return Vec::new();
    }
    [
        metrics.lfMenuFont,
        metrics.lfCaptionFont,
        metrics.lfSmCaptionFont,
        metrics.lfStatusFont,
        metrics.lfMessageFont,
    ]
    .iter()
    .map(|font| {
        let name = &font.lfFaceName;
        let end = name.iter().position(|unit| *unit == 0);
        String::from_utf16_lossy(&name[..end.unwrap_or(name.len())])
    })
    .collect()
}

#[cfg(not(windows))]
fn families() -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::{Missing, without};

    #[test]
    fn the_systems_own_font_is_not_a_documents_missing_font() {
        let missing: Missing = ["MS Shell Dlg", "Nowhere Sans"]
            .map(|name| (name.to_string(), vec!["DejaVu Sans".to_string()]))
            .into();
        let left = without(missing.clone(), &["MS Shell Dlg".to_string()]);
        assert_eq!(left, missing[1..], "only the document's font stays");
        let named = without(missing.clone(), &["Segoe UI".to_string()]);
        assert_eq!(named, missing, "a document may name a dialog font");
    }

    #[cfg(windows)]
    #[test]
    fn windows_names_its_interface_fonts() {
        let families = super::families();
        assert_eq!(families.len(), 5, "{families:?}");
        assert!(families.iter().all(|name| !name.is_empty()), "{families:?}");
    }
}
