//! The characters Insert Symbol offers, found by name, character or code.

use ely_ui::i18n;
use gpui::{App, SharedString};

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

/// The symbols of `group` that `query` names, in the dialog's order.
pub fn filtered(group: Group, query: &str, cx: &App) -> Vec<char> {
    let needle = folded(query.trim());
    SYMBOLS
        .into_iter()
        .filter(|(each, _)| group == Group::All || *each == group)
        .flat_map(|(_, symbols)| symbols.chars())
        .filter(|&symbol| needle.is_empty() || matches(symbol, &needle, cx))
        .collect()
}

/// `text` in one case: ß reads as ss, a final ς as σ.
fn folded(text: &str) -> String {
    text.chars()
        .flat_map(char::to_uppercase)
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether folded `needle` is `symbol`, its code or in its name.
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
        .any(|name| folded(name).contains(needle))
}

type Args<'a> = &'a [(&'a str, &'a str)];

fn spoken(key: &str, args: Args, cx: &App) -> String {
    i18n::text(cx, key, args).to_string()
}

fn english(key: &str, args: Args) -> String {
    let message = i18n::english(key).expect("every symbol has a name");
    args.iter()
        .fold(message.to_string(), |said, (name, value)| {
            said.replace(&format!("{{{name}}}"), value)
        })
}

/// The name of `symbol` as `say` words it; a Greek letter's tells its case.
fn name(symbol: char, say: impl Fn(&str, Args) -> String) -> String {
    let key = |symbol: char| format!("doc.symbol.name.{:04x}", symbol as u32);
    if !('Α'..='ω').contains(&symbol) {
        return say(&key(symbol), &[]);
    }
    let small = symbol.to_lowercase().next().expect("a letter");
    let case = if small == symbol {
        "doc.symbol.greek.small"
    } else {
        "doc.symbol.greek.capital"
    };
    say(case, &[("name", &say(&key(small), &[]))])
}

/// The tooltip of `symbol`: its name and code.
pub fn tip(symbol: char, cx: &App) -> SharedString {
    let name = name(symbol, |key, args| spoken(key, args, cx));
    format!("{name} (U+{:04X})", symbol as u32).into()
}
