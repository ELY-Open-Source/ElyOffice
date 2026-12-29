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
        || [
            name(symbol, |key, args| spoken(key, args, cx)),
            name(symbol, english),
        ]
        .iter()
        .flatten()
        .any(|name| folded(name).contains(needle))
}

type Args<'a> = &'a [(&'a str, &'a str)];

fn spoken(key: &str, args: Args, cx: &App) -> Option<String> {
    Some(i18n::text(cx, key, args).to_string())
}

fn english(key: &str, args: Args) -> Option<String> {
    let message = i18n::english(key)?.to_string();
    Some(args.iter().fold(message, |said, (name, value)| {
        said.replace(&format!("{{{name}}}"), value)
    }))
}

/// The name of `symbol`, in the messages `say` reads.
fn name(symbol: char, say: impl Fn(&str, Args) -> Option<String>) -> Option<String> {
    let key = |symbol: char| format!("doc.symbol.name.{:04x}", symbol as u32);
    if !('Α'..='ω').contains(&symbol) {
        return say(&key(symbol), &[]);
    }
    let small = symbol.to_lowercase().next()?;
    let case = if small == symbol {
        "doc.symbol.greek.small"
    } else {
        "doc.symbol.greek.capital"
    };
    say(case, &[("name", &say(&key(small), &[])?)])
}

/// The tooltip of `symbol`: its name and code.
pub fn tip(symbol: char, cx: &App) -> SharedString {
    let code = format!("U+{:04X}", symbol as u32);
    match name(symbol, |key, args| spoken(key, args, cx)) {
        Some(name) => format!("{name} ({code})").into(),
        None => code.into(),
    }
}
