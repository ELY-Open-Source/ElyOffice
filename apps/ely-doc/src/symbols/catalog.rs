//! Named symbol catalog grouped by category for search and tooltips.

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

    pub const fn id(self) -> &'static str {
        match self {
            Group::All => "all",
            Group::Punctuation => "punctuation",
            Group::Currency => "currency",
            Group::Math => "math",
            Group::Arrows => "arrows",
            Group::Greek => "greek",
            Group::Marks => "marks",
        }
    }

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

/// One symbol entry with its category and searchable name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Symbol {
    pub ch: char,
    pub name: &'static str,
    pub group: Group,
}

const fn s(ch: char, name: &'static str, group: Group) -> Symbol {
    Symbol { ch, name, group }
}

pub const SYMBOLS: &[Symbol] = &[
    // Punctuation and typography.
    s('©', "Copyright Sign", Group::Punctuation),
    s('®', "Registered Sign", Group::Punctuation),
    s('™', "Trade Mark Sign", Group::Punctuation),
    s('§', "Section Sign", Group::Punctuation),
    s('¶', "Pilcrow Paragraph Sign", Group::Punctuation),
    s('†', "Dagger", Group::Punctuation),
    s('‡', "Double Dagger", Group::Punctuation),
    s('•', "Bullet", Group::Punctuation),
    s('…', "Horizontal Ellipsis", Group::Punctuation),
    s('‰', "Per Mille Sign", Group::Punctuation),
    s('′', "Prime", Group::Punctuation),
    s('″', "Double Prime", Group::Punctuation),
    s('–', "En Dash", Group::Punctuation),
    s('—', "Em Dash", Group::Punctuation),
    s('«', "Left Guillemet", Group::Punctuation),
    s('»', "Right Guillemet", Group::Punctuation),
    s('‹', "Single Left Angle Quote", Group::Punctuation),
    s('›', "Single Right Angle Quote", Group::Punctuation),
    s('“', "Left Double Quotation Mark", Group::Punctuation),
    s('”', "Right Double Quotation Mark", Group::Punctuation),
    s('‘', "Left Single Quotation Mark", Group::Punctuation),
    s('’', "Right Single Quotation Mark", Group::Punctuation),
    s('„', "Double Low Quotation Mark", Group::Punctuation),
    s('‚', "Single Low Quotation Mark", Group::Punctuation),
    s('¡', "Inverted Exclamation Mark", Group::Punctuation),
    s('¿', "Inverted Question Mark", Group::Punctuation),
    // Currency.
    s('€', "Euro Sign", Group::Currency),
    s('£', "Pound Sign", Group::Currency),
    s('¥', "Yen Sign", Group::Currency),
    s('¢', "Cent Sign", Group::Currency),
    s('₹', "Indian Rupee Sign", Group::Currency),
    s('₩', "Won Sign", Group::Currency),
    s('₽', "Ruble Sign", Group::Currency),
    s('₿', "Bitcoin Sign", Group::Currency),
    s('¤', "Currency Sign", Group::Currency),
    s('ƒ', "Florin Sign", Group::Currency),
    s('฿', "Thai Baht Sign", Group::Currency),
    s('₫', "Dong Sign", Group::Currency),
    s('₴', "Hryvnia Sign", Group::Currency),
    s('₺', "Turkish Lira Sign", Group::Currency),
    s('₪', "New Sheqel Sign", Group::Currency),
    s('₱', "Peso Sign", Group::Currency),
    // Math and fractions.
    s('°', "Degree Sign", Group::Math),
    s('±', "Plus-Minus Sign", Group::Math),
    s('×', "Multiplication Sign", Group::Math),
    s('÷', "Division Sign", Group::Math),
    s('≠', "Not Equal To", Group::Math),
    s('≈', "Almost Equal To", Group::Math),
    s('≤', "Less-Than or Equal To", Group::Math),
    s('≥', "Greater-Than or Equal To", Group::Math),
    s('∞', "Infinity", Group::Math),
    s('√', "Square Root", Group::Math),
    s('∑', "N-Ary Summation", Group::Math),
    s('∏', "N-Ary Product", Group::Math),
    s('∫', "Integral", Group::Math),
    s('∂', "Partial Differential", Group::Math),
    s('∆', "Increment Delta", Group::Math),
    s('∇', "Nabla", Group::Math),
    s('∈', "Element Of", Group::Math),
    s('∉', "Not an Element Of", Group::Math),
    s('∩', "Intersection", Group::Math),
    s('∪', "Union", Group::Math),
    s('⊂', "Subset Of", Group::Math),
    s('⊃', "Superset Of", Group::Math),
    s('⊆', "Subset of or Equal To", Group::Math),
    s('⊇', "Superset of or Equal To", Group::Math),
    s('∧', "Logical And", Group::Math),
    s('∨', "Logical Or", Group::Math),
    s('¬', "Not Sign", Group::Math),
    s('∀', "For All", Group::Math),
    s('∃', "There Exists", Group::Math),
    s('∴', "Therefore", Group::Math),
    s('½', "Fraction One Half", Group::Math),
    s('⅓', "Fraction One Third", Group::Math),
    s('⅔', "Fraction Two Thirds", Group::Math),
    s('¼', "Fraction One Quarter", Group::Math),
    s('¾', "Fraction Three Quarters", Group::Math),
    s('⅛', "Fraction One Eighth", Group::Math),
    s('⅜', "Fraction Three Eighths", Group::Math),
    s('⅝', "Fraction Five Eighths", Group::Math),
    s('⅞', "Fraction Seven Eighths", Group::Math),
    s('²', "Superscript Two", Group::Math),
    s('³', "Superscript Three", Group::Math),
    s('µ', "Micro Sign", Group::Math),
    // Arrows.
    s('←', "Leftwards Arrow", Group::Arrows),
    s('↑', "Upwards Arrow", Group::Arrows),
    s('→', "Rightwards Arrow", Group::Arrows),
    s('↓', "Downwards Arrow", Group::Arrows),
    s('↔', "Left Right Arrow", Group::Arrows),
    s('↕', "Up Down Arrow", Group::Arrows),
    s('↖', "North West Arrow", Group::Arrows),
    s('↗', "North East Arrow", Group::Arrows),
    s('↘', "South East Arrow", Group::Arrows),
    s('↙', "South West Arrow", Group::Arrows),
    s('⇐', "Leftwards Double Arrow", Group::Arrows),
    s('⇑', "Upwards Double Arrow", Group::Arrows),
    s('⇒', "Rightwards Double Arrow", Group::Arrows),
    s('⇓', "Downwards Double Arrow", Group::Arrows),
    s('⇔', "Left Right Double Arrow", Group::Arrows),
    s('↩', "Leftwards Arrow with Hook", Group::Arrows),
    s('↪', "Rightwards Arrow with Hook", Group::Arrows),
    s('↺', "Anticlockwise Open Circle Arrow", Group::Arrows),
    s('↻', "Clockwise Open Circle Arrow", Group::Arrows),
    // Greek alphabet.
    s('α', "Greek Small Letter Alpha", Group::Greek),
    s('β', "Greek Small Letter Beta", Group::Greek),
    s('γ', "Greek Small Letter Gamma", Group::Greek),
    s('δ', "Greek Small Letter Delta", Group::Greek),
    s('ε', "Greek Small Letter Epsilon", Group::Greek),
    s('ζ', "Greek Small Letter Zeta", Group::Greek),
    s('η', "Greek Small Letter Eta", Group::Greek),
    s('θ', "Greek Small Letter Theta", Group::Greek),
    s('ι', "Greek Small Letter Iota", Group::Greek),
    s('κ', "Greek Small Letter Kappa", Group::Greek),
    s('λ', "Greek Small Letter Lambda", Group::Greek),
    s('μ', "Greek Small Letter Mu", Group::Greek),
    s('ν', "Greek Small Letter Nu", Group::Greek),
    s('ξ', "Greek Small Letter Xi", Group::Greek),
    s('ο', "Greek Small Letter Omicron", Group::Greek),
    s('π', "Greek Small Letter Pi", Group::Greek),
    s('ρ', "Greek Small Letter Rho", Group::Greek),
    s('σ', "Greek Small Letter Sigma", Group::Greek),
    s('τ', "Greek Small Letter Tau", Group::Greek),
    s('υ', "Greek Small Letter Upsilon", Group::Greek),
    s('φ', "Greek Small Letter Phi", Group::Greek),
    s('χ', "Greek Small Letter Chi", Group::Greek),
    s('ψ', "Greek Small Letter Psi", Group::Greek),
    s('ω', "Greek Small Letter Omega", Group::Greek),
    s('Α', "Greek Capital Letter Alpha", Group::Greek),
    s('Β', "Greek Capital Letter Beta", Group::Greek),
    s('Γ', "Greek Capital Letter Gamma", Group::Greek),
    s('Δ', "Greek Capital Letter Delta", Group::Greek),
    s('Ε', "Greek Capital Letter Epsilon", Group::Greek),
    s('Ζ', "Greek Capital Letter Zeta", Group::Greek),
    s('Η', "Greek Capital Letter Eta", Group::Greek),
    s('Θ', "Greek Capital Letter Theta", Group::Greek),
    s('Ι', "Greek Capital Letter Iota", Group::Greek),
    s('Κ', "Greek Capital Letter Kappa", Group::Greek),
    s('Λ', "Greek Capital Letter Lambda", Group::Greek),
    s('Μ', "Greek Capital Letter Mu", Group::Greek),
    s('Ν', "Greek Capital Letter Nu", Group::Greek),
    s('Ξ', "Greek Capital Letter Xi", Group::Greek),
    s('Ο', "Greek Capital Letter Omicron", Group::Greek),
    s('Π', "Greek Capital Letter Pi", Group::Greek),
    s('Ρ', "Greek Capital Letter Rho", Group::Greek),
    s('Σ', "Greek Capital Letter Sigma", Group::Greek),
    s('Τ', "Greek Capital Letter Tau", Group::Greek),
    s('Υ', "Greek Capital Letter Upsilon", Group::Greek),
    s('Φ', "Greek Capital Letter Phi", Group::Greek),
    s('Χ', "Greek Capital Letter Chi", Group::Greek),
    s('Ψ', "Greek Capital Letter Psi", Group::Greek),
    s('Ω', "Greek Capital Letter Omega", Group::Greek),
    // Marks and technical symbols.
    s('✓', "Check Mark", Group::Marks),
    s('✔', "Heavy Check Mark", Group::Marks),
    s('✗', "Ballot X", Group::Marks),
    s('✘', "Heavy Ballot X", Group::Marks),
    s('★', "Black Star", Group::Marks),
    s('☆', "White Star", Group::Marks),
    s('♠', "Black Spade Suit", Group::Marks),
    s('♣', "Black Club Suit", Group::Marks),
    s('♥', "Black Heart Suit", Group::Marks),
    s('♦', "Black Diamond Suit", Group::Marks),
    s('♪', "Eighth Note", Group::Marks),
    s('♫', "Beamed Eighth Notes", Group::Marks),
    s('☺', "White Smiling Face", Group::Marks),
    s('☎', "Black Telephone", Group::Marks),
    s('☑', "Ballot Box with Check", Group::Marks),
    s('☐', "Ballot Box", Group::Marks),
    s('⚠', "Warning Sign", Group::Marks),
    s('⌘', "Place of Interest Command", Group::Marks),
    s('⌥', "Option Key", Group::Marks),
    s('⇧', "Shift Arrow", Group::Marks),
    s('⏎', "Return Symbol", Group::Marks),
];

/// Filters symbols by category, name, glyph, or codepoint.
pub fn filtered(group: Group, query: &str) -> Vec<&'static Symbol> {
    let needle = query.trim().to_ascii_lowercase();
    let hex_needle = needle.strip_prefix("u+").unwrap_or(&needle);
    SYMBOLS
        .iter()
        .filter(|sym| group == Group::All || sym.group == group)
        .filter(|sym| {
            if needle.is_empty() {
                return true;
            }
            if sym.name.to_ascii_lowercase().contains(&needle) {
                return true;
            }
            let mut buf = [0u8; 4];
            if sym.ch.encode_utf8(&mut buf).to_lowercase() == needle {
                return true;
            }
            let code = format!("{:04x}", sym.ch as u32);
            !hex_needle.is_empty() && code.contains(hex_needle)
        })
        .collect()
}

/// Tooltip text naming `ch` and its Unicode codepoint.
pub fn tip(ch: char) -> String {
    let code = format!("U+{:04X}", ch as u32);
    match SYMBOLS.iter().find(|sym| sym.ch == ch) {
        Some(sym) => format!("{} ({code})", sym.name),
        None => code,
    }
}
