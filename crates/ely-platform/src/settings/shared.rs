//! The fields every app reads from the shared file.

use std::{collections::BTreeMap, io};

use serde_json::{Map, Value};

use super::Store;

/// Light, dark, or as the system is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

/// Curated minimalist color palettes for ElyOffice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemePreset {
    #[default]
    Default,
    Paper,
    Nordic,
    Sage,
    Graphite,
    Indigo,
}

/// Per-app theme override; absent follows shared settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppTheme {
    pub preset: ThemePreset,
    pub appearance: Appearance,
}

/// The interface language; System follows the OS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    System,
    /// A tag from `LANGUAGES`.
    Listed(&'static str),
}

/// Each interface language: its locale tag and own name.
pub const LANGUAGES: [(&str, &str); 8] = [
    ("de-DE", "Deutsch"),
    ("en-US", "English"),
    ("es-ES", "Español"),
    ("fr-FR", "Français"),
    ("ja-JP", "日本語"),
    ("ko-KR", "한국어"),
    ("vi-VN", "Tiếng Việt"),
    ("zh-CN", "简体中文"),
];

/// Interface motion; System follows the OS setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Motion {
    #[default]
    System,
    Reduced,
    Full,
}

pub const APPEARANCE: &str = "appearance";
pub const THEME: &str = "theme";
pub const APP_THEME: &str = "app_theme";
pub const LANGUAGE: &str = "language";
pub const MOTION: &str = "motion";
pub const OMARCHY_SYNC: &str = "omarchy_sync";
pub const ALWAYS_SCROLLBARS: &str = "always_scrollbars";
pub const AUTHOR: &str = "author";
pub const CHECK_UPDATES: &str = "check_updates";
pub const UI_FONT: &str = "ui_font";
/// What draws each font this computer lacks (#264).
pub const FONT_PICKS: &str = "font_picks";
/// The cells' font of new workbooks and text imports (#261).
pub const SHEET_FONT: &str = "sheet_font";
pub const UI_TEXT_SIZE: &str = "ui_text_size";
/// Interface text in pixels: least, most, default.
pub const UI_TEXT_SIZES: (u32, u32, u32) = (12, 16, 13);
pub const DOC_ZOOM: &str = "doc_zoom";
/// The percents a document may open at.
pub const DOC_ZOOMS: [u32; 6] = [50, 75, 100, 125, 150, 200];

/// How Doc, Table, Show and PDF open a document.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DocZoom {
    /// Each app's own: 100%, or a whole slide or width.
    #[default]
    Auto,
    Percent(u32),
}

pub const TWO_SIDED: &str = "two_sided";

/// How the print dialog starts out turning pages.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sides {
    /// Whatever the printer is set to.
    #[default]
    Printer,
    One,
    /// Bound on the long edge.
    Long,
    /// Bound on the short edge.
    Short,
}

pub const PAPER: &str = "paper";

/// The paper a new document starts on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Paper {
    /// Letter in the system's Letter regions, else A4.
    #[default]
    Region,
    A4,
    Letter,
}

impl Paper {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Region, "region"),
        (Self::A4, "a4"),
        (Self::Letter, "letter"),
    ];

    /// LibreOffice's Letter regions (i18nutil paper.cxx).
    const LETTER_REGIONS: [&'static str; 14] = [
        "US", "PR", "CA", "VE", "CL", "MX", "CO", "PH", "BZ", "CR", "GT", "NI", "PA", "SV",
    ];

    /// Letter in `region`; an unnamed one gets A4.
    pub fn letter(self, region: Option<&str>) -> bool {
        match self {
            Paper::A4 => false,
            Paper::Letter => true,
            Paper::Region => region.is_some_and(|region| Self::LETTER_REGIONS.contains(&region)),
        }
    }
}

impl Sides {
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Printer, "printer"),
        (Self::One, "one"),
        (Self::Long, "long"),
        (Self::Short, "short"),
    ];
}

impl DocZoom {
    /// As the file stores it.
    pub fn value(self) -> Value {
        match self {
            DocZoom::Auto => Value::String("auto".into()),
            DocZoom::Percent(percent) => percent.into(),
        }
    }
}

/// The shared settings; absent fields take their defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shared {
    pub appearance: Appearance,
    pub theme: ThemePreset,
    pub language: Language,
    pub motion: Motion,
    pub omarchy_sync: bool,
    /// Scrollbars stay shown instead of fading.
    pub always_scrollbars: bool,
    /// Signs comments and changes; empty means the account name.
    pub author: String,
    /// Asks for a newer release at launch; off unless chosen.
    pub check_updates: bool,
    /// A system font family; empty is the system's interface font.
    pub ui_font: String,
    /// Missing font families, and the family picked for each.
    pub font_picks: BTreeMap<String, String>,
    /// Empty is the document engine's default font.
    pub sheet_font: String,
    /// Pixels of the interface's body text.
    pub ui_text_size: u32,
    pub doc_zoom: DocZoom,
    pub two_sided: Sides,
    pub paper: Paper,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            appearance: Appearance::System,
            theme: ThemePreset::Default,
            language: Language::System,
            motion: Motion::System,
            omarchy_sync: true,
            always_scrollbars: false,
            author: String::new(),
            check_updates: false,
            ui_font: String::new(),
            font_picks: BTreeMap::new(),
            sheet_font: String::new(),
            ui_text_size: UI_TEXT_SIZES.2,
            doc_zoom: DocZoom::Auto,
            two_sided: Sides::Printer,
            paper: Paper::Region,
        }
    }
}

impl Appearance {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::System, "system"),
        (Self::Light, "light"),
        (Self::Dark, "dark"),
    ];
}

impl ThemePreset {
    pub const ALL: [(Self, &'static str); 6] = [
        (Self::Default, "default"),
        (Self::Paper, "paper"),
        (Self::Nordic, "nordic"),
        (Self::Sage, "sage"),
        (Self::Graphite, "graphite"),
        (Self::Indigo, "indigo"),
    ];

    /// Stored word for this preset.
    pub fn word(self) -> &'static str {
        word(&Self::ALL, &self)
    }

    /// Preset named `text`, if listed.
    pub fn of(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(_, name)| *name == text)
            .map(|(preset, _)| *preset)
    }
}

impl AppTheme {
    /// Parses a per-app override; null means follow shared.
    pub fn parse(value: Option<&Value>) -> io::Result<Option<Self>> {
        match value {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Object(fields)) => Ok(Some(Self {
                preset: pick(fields, THEME, &ThemePreset::ALL)?.unwrap_or(ThemePreset::Default),
                appearance: pick(fields, APPEARANCE, &Appearance::ALL)?
                    .unwrap_or(Appearance::System),
            })),
            Some(other) => Err(wrong(APP_THEME, other)),
        }
    }

    /// Encodes the override for `settings.json`.
    pub fn to_value(self) -> Value {
        serde_json::json!({
            THEME: self.preset.word(),
            APPEARANCE: word(&Appearance::ALL, &self.appearance),
        })
    }
}

impl Language {
    /// As the file stores it.
    pub fn word(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Listed(tag) => tag,
        }
    }

    /// The language stored as `word`, if any.
    fn of(word: &str) -> Option<Self> {
        std::iter::once(Self::System)
            .chain(LANGUAGES.map(|(tag, _)| Self::Listed(tag)))
            .find(|language| language.word() == word)
    }
}

impl Motion {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::System, "system"),
        (Self::Reduced, "reduce"),
        (Self::Full, "full"),
    ];
}

/// The stored word for `choice` among `all`.
pub fn word<T: PartialEq>(all: &[(T, &'static str)], choice: &T) -> &'static str {
    all.iter()
        .find(|(each, _)| each == choice)
        .map(|(_, word)| *word)
        .expect("every choice has a word")
}

impl Shared {
    /// The shared file as read now.
    pub fn load() -> io::Result<Self> {
        Self::from_fields(&Store::shared()?.read()?)
    }

    /// Known fields, typed; a wrong value is an error.
    pub fn from_fields(fields: &Map<String, Value>) -> io::Result<Self> {
        let defaults = Self::default();
        Ok(Self {
            appearance: pick(fields, APPEARANCE, &Appearance::ALL)?.unwrap_or(defaults.appearance),
            theme: pick(fields, THEME, &ThemePreset::ALL)?.unwrap_or(defaults.theme),
            language: match fields.get(LANGUAGE) {
                None => defaults.language,
                Some(value) => value
                    .as_str()
                    .and_then(Language::of)
                    .ok_or_else(|| wrong(LANGUAGE, value))?,
            },
            motion: pick(fields, MOTION, &Motion::ALL)?.unwrap_or(defaults.motion),
            check_updates: match fields.get(CHECK_UPDATES) {
                None => defaults.check_updates,
                Some(Value::Bool(on)) => *on,
                Some(other) => return Err(wrong(CHECK_UPDATES, other)),
            },
            omarchy_sync: match fields.get(OMARCHY_SYNC) {
                None => defaults.omarchy_sync,
                Some(Value::Bool(on)) => *on,
                Some(other) => return Err(wrong(OMARCHY_SYNC, other)),
            },
            always_scrollbars: match fields.get(ALWAYS_SCROLLBARS) {
                None => defaults.always_scrollbars,
                Some(Value::Bool(on)) => *on,
                Some(other) => return Err(wrong(ALWAYS_SCROLLBARS, other)),
            },
            author: match fields.get(AUTHOR) {
                None => defaults.author,
                Some(Value::String(name)) => name.trim().to_string(),
                Some(other) => return Err(wrong(AUTHOR, other)),
            },
            ui_font: match fields.get(UI_FONT) {
                None => defaults.ui_font,
                Some(Value::String(family)) => family.trim().to_string(),
                Some(other) => return Err(wrong(UI_FONT, other)),
            },
            font_picks: match fields.get(FONT_PICKS) {
                None => defaults.font_picks,
                Some(value) => {
                    serde_json::from_value(value.clone()).map_err(|_| wrong(FONT_PICKS, value))?
                }
            },
            sheet_font: match fields.get(SHEET_FONT) {
                None => defaults.sheet_font,
                Some(Value::String(family)) => family.trim().to_string(),
                Some(other) => return Err(wrong(SHEET_FONT, other)),
            },
            ui_text_size: match fields.get(UI_TEXT_SIZE) {
                None => defaults.ui_text_size,
                Some(value) => value
                    .as_u64()
                    .filter(|size| (UI_TEXT_SIZES.0 as u64..=UI_TEXT_SIZES.1 as u64).contains(size))
                    .ok_or_else(|| wrong(UI_TEXT_SIZE, value))?
                    as u32,
            },
            doc_zoom: match fields.get(DOC_ZOOM) {
                None => defaults.doc_zoom,
                Some(Value::String(word)) if word == "auto" => DocZoom::Auto,
                Some(value) => value
                    .as_u64()
                    .and_then(|percent| {
                        DOC_ZOOMS
                            .into_iter()
                            .find(|listed| *listed as u64 == percent)
                    })
                    .map(DocZoom::Percent)
                    .ok_or_else(|| wrong(DOC_ZOOM, value))?,
            },
            two_sided: pick(fields, TWO_SIDED, &Sides::ALL)?.unwrap_or(defaults.two_sided),
            paper: pick(fields, PAPER, &Paper::ALL)?.unwrap_or(defaults.paper),
        })
    }
}

fn pick<T: Copy>(
    fields: &Map<String, Value>,
    key: &str,
    all: &[(T, &'static str)],
) -> io::Result<Option<T>> {
    match fields.get(key) {
        None => Ok(None),
        Some(Value::String(word)) => match all.iter().find(|(_, each)| each == word) {
            Some((choice, _)) => Ok(Some(*choice)),
            None => Err(wrong(key, &Value::String(word.clone()))),
        },
        Some(other) => Err(wrong(key, other)),
    }
}

fn wrong(key: &str, value: &Value) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("settings: {key} cannot be {value}"),
    )
}
