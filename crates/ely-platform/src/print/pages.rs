//! Which pages print, and on how many sheets.

use std::collections::BTreeSet;

/// Odd or even pages alone, to turn paper by hand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Subset {
    #[default]
    All,
    Odd,
    Even,
}

impl Subset {
    /// Whether page `n`, counted from zero, is in it.
    pub fn holds(self, n: u32) -> bool {
        match self {
            Subset::All => true,
            Subset::Odd => n.is_multiple_of(2),
            Subset::Even => !n.is_multiple_of(2),
        }
    }
}

/// The pages `1-5, 8` names, from zero, each once.
pub fn named(text: &str, count: u32) -> Option<Vec<u32>> {
    let mut pages = BTreeSet::new();
    let parts = text.split([',', '，', '、', ';', '；']).map(str::trim);
    for part in parts.filter(|part| !part.is_empty()) {
        let (from, to) = part.split_once(['-', '–']).unwrap_or((part, part));
        let (from, to): (u32, u32) = (from.trim().parse().ok()?, to.trim().parse().ok()?);
        if from == 0 || from > to {
            return None;
        }
        pages.extend(from - 1..to.min(count));
    }
    (!pages.is_empty()).then(|| pages.into_iter().collect())
}

/// Sheets that `pages` take.
pub fn sheets(pages: usize, two_sided: bool) -> usize {
    match two_sided {
        true => pages.div_ceil(2),
        false => pages,
    }
}

/// Runs of `pages`, first and last, counted from one.
pub(super) fn runs(pages: &[u32]) -> Vec<(u32, u32)> {
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for n in pages.iter().map(|n| n + 1) {
        match runs.last_mut() {
            Some((_, last)) if *last + 1 == n => *last = n,
            _ => runs.push((n, n)),
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::{Subset, named, runs, sheets};

    #[test]
    fn a_range_names_each_page_once_in_order() {
        assert_eq!(named("8, 1-3，2", 9), Some(vec![0, 1, 2, 7]));
        assert_eq!(named(" 2 – 40 ", 4), Some(vec![1, 2, 3]));
        for wrong in ["", " , ", "0", "3-1", "x", "1-", "9", "1 2"] {
            assert_eq!(named(wrong, 8), None, "{wrong:?}");
        }
    }

    #[test]
    fn odd_and_even_go_by_the_page_number_shown() {
        let pick = |subset: Subset| (9..14).filter(|&n| subset.holds(n)).collect::<Vec<_>>();
        assert_eq!(pick(Subset::Odd), [10, 12], "pages 11 and 13");
        assert_eq!(pick(Subset::Even), [9, 11, 13], "pages 10, 12 and 14");
        assert_eq!(pick(Subset::All).len(), 5);
    }

    #[test]
    fn two_sides_halve_the_sheets() {
        assert_eq!((sheets(5, false), sheets(5, true)), (5, 3));
        assert_eq!(sheets(0, true), 0);
    }

    #[test]
    fn pages_in_a_row_make_one_run() {
        assert_eq!(runs(&[0, 1, 2, 7]), [(1, 3), (8, 8)]);
        assert_eq!(runs(&[]), []);
    }
}
