//! Tests leave out the font of the SYSTEM account's dialogs.

/// Windows' alias; no test document may name it.
const DIALOGS: &str = "MS Shell Dlg";

/// The missing fonts a test's document asked for.
pub fn document_fonts(missing: &[(String, Vec<String>)]) -> Vec<(String, Vec<String>)> {
    (missing.iter())
        .filter(|(name, _)| !cfg!(windows) || name != DIALOGS)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::document_fonts;

    #[test]
    fn only_the_dialog_alias_is_left_out() {
        let kept = ["Segoe UI", "Malgun Gothic", "Inter", "MS Shell Dlg 2"];
        let of = |names: &[&str]| -> Vec<(String, Vec<String>)> {
            (names.iter())
                .map(|name| (name.to_string(), vec!["DejaVu Sans".to_string()]))
                .collect()
        };
        let all = of(&[&kept[..], &["MS Shell Dlg"]].concat());
        let left = if cfg!(windows) {
            of(&kept)
        } else {
            all.clone()
        };
        assert_eq!(document_fonts(&all), left);
    }
}
