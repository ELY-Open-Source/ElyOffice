//! Insert Symbol's characters, by name, character or code.

use ely_ui::i18n;
use gpui::{App, SharedString};
use unicase::UniCase;

/// Symbol categories shown in the Insert Symbol dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    All,
    Punctuation,
    Currency,
    Math,
    Arrows,
    Greek,
    Marks,
}

impl Group {
    pub const ALL: [Group; 7] = [
        Group::All,
        Group::Punctuation,
        Group::Currency,
        Group::Math,
        Group::Arrows,
        Group::Greek,
        Group::Marks,
    ];

    pub const fn label_key(self) -> &'static str {
        match self {
            Group::All => "doc.symbol.all",
            Group::Punctuation => "doc.symbol.punctuation",
            Group::Currency => "doc.symbol.currency",
            Group::Math => "doc.symbol.math",
            Group::Arrows => "doc.symbol.arrows",
            Group::Greek => "doc.symbol.greek",
            Group::Marks => "doc.symbol.marks",
        }
    }
}

const SYMBOLS: [(Group, &str); 6] = [
    (Group::Punctuation, "©®™§¶†‡•…‰′″–—«»‹›“”‘’„‚¡¿"),
    (Group::Currency, "€£¥¢₹₩₽₿¤ƒ฿₫₴₺₪₱"),
    (Group::Math, "°±×÷≠≈≤≥∞√∑∏∫∂∆∇∈∉∩∪⊂⊃⊆⊇∧∨¬∀∃∴½⅓⅔¼¾⅛⅜⅝⅞²³µ"),
    (Group::Arrows, "←↑→↓↔↕↖↗↘↙⇐⇑⇒⇓⇔↩↪↺↻"),
    (
        Group::Greek,
        "αβγδεζηθικλμνξοπρστυφχψωΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩ",
    ),
    (Group::Marks, "✓✔✗✘★☆♠♣♥♦♪♫☺☎☑☐⚠⌘⌥⇧⏎"),
];

/// The symbols of `group` that `query` finds.
pub fn filtered(group: Group, query: &str, cx: &App) -> Vec<char> {
    let needle = folded(query.trim());
    SYMBOLS
        .into_iter()
        .filter(|(each, _)| group == Group::All || *each == group)
        .flat_map(|(_, symbols)| symbols.chars())
        .filter(|&symbol| needle.is_empty() || matches(symbol, &needle, cx))
        .collect()
}

/// `text` case-folded: ß and ẞ read as ss.
fn folded(text: &str) -> String {
    UniCase::new(text).to_folded_case()
}

/// Whether folded `needle` finds `symbol`.
fn matches(symbol: char, needle: &str, cx: &App) -> bool {
    let code = format!("{:04x}", symbol as u32);
    let coded = match needle.strip_prefix("u+") {
        Some(start) => !start.is_empty() && code.starts_with(start),
        None => code == needle,
    };
    coded
        || folded(&symbol.to_string()) == needle
        || folded(&spoken(symbol, cx)).contains(needle)
        || english(symbol).is_some_and(|name| folded(&name).contains(needle))
}

/// The key of `symbol`'s name, and a Greek letter's case.
fn keys(symbol: char) -> (String, Option<&'static str>) {
    let key = |symbol: char| format!("doc.symbol.name.{:04x}", symbol as u32);
    if !('Α'..='ω').contains(&symbol) {
        return (key(symbol), None);
    }
    let case = if symbol.is_lowercase() {
        "doc.symbol.greek.small"
    } else {
        "doc.symbol.greek.capital"
    };
    (symbol.to_lowercase().map(key).collect(), Some(case))
}

/// The name of `symbol` in the interface's language.
fn spoken(symbol: char, cx: &App) -> SharedString {
    let (key, case) = keys(symbol);
    let name = i18n::text(cx, &key, &[]);
    match case {
        Some(case) => i18n::text(cx, case, &[("name", &name)]),
        None => name,
    }
}

/// The English name of `symbol`.
fn english(symbol: char) -> Option<String> {
    let (key, case) = keys(symbol);
    let name = i18n::english(&key)?;
    Some(match case {
        Some(case) => i18n::english(case)?.replace("{name}", name),
        None => name.to_string(),
    })
}

/// The tooltip of `symbol`: its name and code.
pub fn tip(symbol: char, cx: &App) -> SharedString {
    format!("{} (U+{:04X})", spoken(symbol, cx), symbol as u32).into()
}
