//! Formula reference picking while editing the formula bar.

use std::ops::Range;

/// Whether the formula expects a cell reference at `cursor`.
pub(super) fn can_pick(text: &str, cursor: usize) -> bool {
    if !text.starts_with('=') {
        return false;
    }
    let end = clamp_boundary(text, cursor);
    let prefix = text[..end].trim_end_matches(' ');
    prefix
        .chars()
        .next_back()
        .is_some_and(|c| matches!(c, '=' | '(' | ',' | ';' | '+' | '-' | '*' | '/' | '^' | '&' | ':' | '<' | '>'))
}

/// Replaces `span` in `text` with `reference`.
pub(super) fn apply_pick(text: &str, span: Range<usize>, reference: &str) -> (String, Range<usize>) {
    let start = clamp_boundary(text, span.start);
    let end = clamp_boundary(text, span.end).max(start);
    let mut out = String::with_capacity(text.len() - (end - start) + reference.len());
    out.push_str(&text[..start]);
    out.push_str(reference);
    out.push_str(&text[end..]);
    (out, start..start + reference.len())
}

fn clamp_boundary(text: &str, mut index: usize) -> usize {
    index = index.min(text.len());
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_picking_activates_only_after_formula_operators() {
        assert!(can_pick("=", 1));
        assert!(can_pick("=SUM(", 5));
        assert!(can_pick("=A1 + ", 6));
        assert!(can_pick("=SUM(A1,", 8));
        assert!(can_pick("=SUM()", 5));
        assert!(!can_pick("=A1", 3));
        assert!(!can_pick("hello=", 6));
        assert!(!can_pick("", 0));
    }

    #[test]
    fn picking_inserts_and_updates_range_as_drag_grows() {
        let (first, span) = apply_pick("=SUM()", 5..5, "B2");
        assert_eq!(first, "=SUM(B2)");
        assert_eq!(span, 5..7);
        let (dragged, span) = apply_pick(&first, span, "B2:B5");
        assert_eq!(dragged, "=SUM(B2:B5)");
        assert_eq!(span, 5..10);
    }
}
