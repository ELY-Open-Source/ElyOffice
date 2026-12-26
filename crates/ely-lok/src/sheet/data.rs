//! Formats, filters, rules and links read from the kernel.

use std::io;

/// The marked ranges, active cell and selected sheets (0197).
pub const MARKED: &str = ".uno:ElyMarked";

/// The active cell in `MARKED`.
pub fn cursor(json: &str) -> io::Result<String> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|error| io::Error::other(format!("bad marks: {error}")))?;
    value["cursor"]
        .as_str()
        .filter(|text| !text.is_empty())
        .map(str::to_string)
        .ok_or_else(|| io::Error::other(format!("unreadable marks: {value}")))
}

/// Parses `MARKED` into one line; a missing part fails.
pub fn marked(json: &str) -> io::Result<String> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|error| io::Error::other(format!("bad marks: {error}")))?;
    let bad = || io::Error::other(format!("unreadable marks: {value}"));
    let text = |key: &str| {
        value[key]
            .as_str()
            .filter(|text| !text.is_empty())
            .ok_or_else(bad)
    };
    let tabs: Vec<&str> = value["tabs"]
        .as_array()
        .ok_or_else(bad)?
        .iter()
        .map(|tab| tab.as_str().ok_or_else(bad))
        .collect::<io::Result<_>>()?;
    if tabs.is_empty() {
        return Err(bad());
    }
    Ok(format!(
        "{} at {} on {}",
        text("marked")?,
        text("cursor")?,
        tabs.join(",")
    ))
}

/// `MARKED`'s ranges as numbers, with the sheet's bounds.
#[derive(Clone, Debug, PartialEq)]
pub struct Marks {
    /// Sheet, first column, first row, last column, last row.
    pub ranges: Vec<[u32; 5]>,
    pub max_col: u32,
    pub max_row: u32,
}

/// Parses `MARKED`'s numbers; a missing part fails.
pub fn marked_ranges(json: &str) -> io::Result<Marks> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|error| io::Error::other(format!("bad marks: {error}")))?;
    let bad = || io::Error::other(format!("unreadable marks: {value}"));
    let number = |key: &str| {
        value[key]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(bad)
    };
    let range = |item: &serde_json::Value| -> io::Result<[u32; 5]> {
        let parts: Vec<u32> = item
            .as_str()
            .ok_or_else(bad)?
            .split(',')
            .map(|part| part.parse().map_err(|_| bad()))
            .collect::<io::Result<_>>()?;
        parts.try_into().map_err(|_| bad())
    };
    let ranges: Vec<[u32; 5]> = value["ranges"]
        .as_array()
        .ok_or_else(bad)?
        .iter()
        .map(range)
        .collect::<io::Result<_>>()?;
    if ranges.is_empty() {
        return Err(bad());
    }
    Ok(Marks {
        ranges,
        max_col: number("maxCol")?,
        max_row: number("maxRow")?,
    })
}

/// Whether a sheet-qualified cell lies in a pivot table (0211).
pub const PIVOT_AT: &str = ".uno:ElyPivotAt";

/// The `PIVOT_AT` query for `cell`.
pub fn pivot_at_query(cell: &str) -> String {
    format!("{PIVOT_AT}?cell={}", super::encode(cell))
}

/// Parses `PIVOT_AT`; a cell the kernel could not read fails.
pub fn pivot_at(json: &str) -> io::Result<bool> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|error| io::Error::other(format!("bad pivot read: {error}")))?;
    value["pivot"]
        .as_bool()
        .ok_or_else(|| io::Error::other(format!("unreadable pivot read: {value}")))
}

/// The current cell's format code and kind.
pub const NUMBER: &str = ".uno:NumberFormatCode";
/// A filter column's entries.
pub const FILTER: &str = ".uno:AutoFilterValues";
/// A cell's choices: its validation list.
pub const LIST: &str = ".uno:DataSelectValues";
/// The current cell's validation.
pub const VALIDATION: &str = ".uno:Validation";
/// The shown sheet's conditional formats.
pub const FORMATS: &str = ".uno:ConditionalFormats";
/// Cells showing the file's result: their function is unknown.
pub const KEPT: &str = ".uno:KeptResults";
/// A typed copy of the selection for R (0081).
pub const MACRO: &str = ".uno:ElyMacroSelection";
/// Why the last R batch was refused, read once (0081).
pub const MACRO_REFUSAL: &str = ".uno:ElyMacroRefusal";

fn parse(json: &str, what: &str) -> io::Result<serde_json::Value> {
    serde_json::from_str(json).map_err(|error| io::Error::other(format!("bad {what}: {error}")))
}

fn text(value: &serde_json::Value, key: &str) -> io::Result<String> {
    value[key]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| io::Error::other(format!("no {key} in {value}")))
}

fn flag(value: &serde_json::Value, key: &str) -> io::Result<bool> {
    value[key]
        .as_bool()
        .ok_or_else(|| io::Error::other(format!("no {key} in {value}")))
}

/// The query that checks a format code.
pub fn number_check_query(code: &str) -> String {
    format!("{NUMBER}?code={}", super::encode(code))
}

/// Parses a code check.
pub fn number_valid(json: &str) -> io::Result<bool> {
    flag(&parse(json, "format check")?, "valid")
}

/// Parses `.uno:NumberFormatCode`: the code and its kind.
pub fn number_format(json: &str) -> io::Result<(String, String)> {
    let value = parse(json, "number format")?;
    Ok((text(&value, "code")?, text(&value, "type")?))
}

/// Decimal step facts: mixed formats and places (0189).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decimals {
    pub mixed: bool,
    pub places: u64,
}

/// Parses `.uno:NumberFormatCode`'s selection fields.
pub fn decimals(json: &str) -> io::Result<Decimals> {
    let value = parse(json, "number format")?;
    let places = value["decimals"]
        .as_u64()
        .ok_or_else(|| io::Error::other(format!("no decimals in {value}")))?;
    Ok(Decimals {
        mixed: flag(&value, "mixed")?,
        places,
    })
}

/// The marked ranges `.uno:NumberFormatCode` saw, with their sheets (0190).
pub fn marks(json: &str) -> io::Result<String> {
    text(&parse(json, "number format")?, "marks")
}

/// The query for a cell's filter entries or choices.
pub fn cell_query(base: &str, column: u32, row: u32) -> String {
    format!("{base}?col={column}&row={row}")
}

/// One filter entry, as the kernel's own menu shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub text: String,
    /// Other columns' filters hide its rows.
    pub hidden: bool,
    /// The column's own filter keeps it.
    pub selected: bool,
    /// Rows in the filter area that hold it.
    pub count: u32,
}

/// A filter column: whether it filters, and its entries.
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    pub filtered: bool,
    pub entries: Vec<Entry>,
}

/// Parses `.uno:AutoFilterValues`.
pub fn filter_values(json: &str) -> io::Result<Filter> {
    let value = parse(json, "filter values")?;
    let entries = value["values"]
        .as_array()
        .ok_or_else(|| io::Error::other(format!("no values in {value}")))?
        .iter()
        .map(|entry| {
            Ok(Entry {
                text: text(entry, "text")?,
                hidden: flag(entry, "hidden")?,
                selected: flag(entry, "selected")?,
                count: entry["count"]
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or_else(|| io::Error::other("an entry has no count"))?,
            })
        })
        .collect::<io::Result<_>>()?;
    Ok(Filter {
        filtered: flag(&value, "filtered")?,
        entries,
    })
}

/// Parses `.uno:KeptResults`: addresses with their sheet.
pub fn kept(json: &str) -> io::Result<Vec<String>> {
    strings(json, "cells")
}

/// The array of strings at `key`.
pub(crate) fn strings(json: &str, key: &str) -> io::Result<Vec<String>> {
    let value = parse(json, key)?;
    value[key]
        .as_array()
        .ok_or_else(|| io::Error::other(format!("no {key} in {value}")))?
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::to_string)
                .ok_or_else(|| io::Error::other(format!("a bad entry in {key}: {item}")))
        })
        .collect()
}

/// Parses `.uno:DataSelectValues`.
pub fn list_values(json: &str) -> io::Result<Vec<String>> {
    let value = parse(json, "choices")?;
    value["values"]
        .as_array()
        .ok_or_else(|| io::Error::other(format!("no values in {value}")))?
        .iter()
        .map(|entry| {
            entry
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| io::Error::other(format!("a bad choice: {entry}")))
        })
        .collect()
}

/// A validation as the kernel reports and takes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Validation {
    /// any, whole, decimal, date, time, textlength, list, custom.
    pub kind: String,
    pub operator: String,
    pub value1: String,
    pub value2: String,
    /// List entries to set; the kernel quotes them.
    pub list: Vec<String>,
    pub dropdown: bool,
    pub ignore_blank: bool,
    pub show_input: bool,
    pub input_title: String,
    pub input_message: String,
    pub show_error: bool,
    pub error_title: String,
    pub error_message: String,
    /// stop, warning or info.
    pub error_style: String,
}

impl Validation {
    /// The rule `rules.validation` takes.
    pub fn to_json(&self) -> String {
        serde_json::json!({
            "type": self.kind,
            "operator": self.operator,
            "value1": self.value1,
            "value2": self.value2,
            "list": self.list,
            "dropdown": self.dropdown,
            "ignoreBlank": self.ignore_blank,
            "showInput": self.show_input,
            "inputTitle": self.input_title,
            "inputMessage": self.input_message,
            "showError": self.show_error,
            "errorTitle": self.error_title,
            "errorMessage": self.error_message,
            "errorStyle": self.error_style,
        })
        .to_string()
    }
}

/// Parses `.uno:Validation`.
pub fn validation(json: &str) -> io::Result<Validation> {
    let value = parse(json, "validation")?;
    let kind = text(&value, "type")?;
    // A cell without a rule reports its type alone.
    if value.get("operator").is_none() {
        return Ok(Validation {
            kind,
            ..Validation::default()
        });
    }
    Ok(Validation {
        kind,
        operator: text(&value, "operator")?,
        value1: text(&value, "value1")?,
        value2: text(&value, "value2")?,
        list: Vec::new(),
        dropdown: flag(&value, "dropdown")?,
        ignore_blank: flag(&value, "ignoreBlank")?,
        show_input: flag(&value, "showInput")?,
        input_title: text(&value, "inputTitle")?,
        input_message: text(&value, "inputMessage")?,
        show_error: flag(&value, "showError")?,
        error_title: text(&value, "errorTitle")?,
        error_message: text(&value, "errorMessage")?,
        error_style: text(&value, "errorStyle")?,
    })
}

/// One conditional format on the shown sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Format {
    pub key: u64,
    pub range: String,
    /// cell, scale, databar, iconset or other.
    pub kind: String,
    /// The cell style a cell rule applies.
    pub style: String,
    pub value: String,
}

/// Parses `.uno:ConditionalFormats`.
pub fn formats(json: &str) -> io::Result<Vec<Format>> {
    let value = parse(json, "conditional formats")?;
    value["formats"]
        .as_array()
        .ok_or_else(|| io::Error::other(format!("no formats in {value}")))?
        .iter()
        .map(|entry| {
            let cell = text(entry, "kind")? == "cell";
            let optional = |key| {
                if cell {
                    text(entry, key)
                } else {
                    Ok(String::new())
                }
            };
            Ok(Format {
                key: entry["key"]
                    .as_u64()
                    .ok_or_else(|| io::Error::other(format!("no key in {entry}")))?,
                range: text(entry, "range")?,
                kind: text(entry, "kind")?,
                style: optional("style")?,
                value: optional("value1")?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_reads_parse() {
        let filter = r#"{"filtered":true,"values":[{"text":"a","hidden":false,"selected":true,"count":3},{"text":"","hidden":true,"selected":false,"count":1}]}"#;
        let filter = filter_values(filter).expect("entries");
        assert!(filter.filtered && filter.entries[1].hidden && !filter.entries[1].selected);
        assert_eq!(filter.entries[0].count, 3);
        let uncounted =
            r#"{"filtered":false,"values":[{"text":"a","hidden":false,"selected":true}]}"#;
        assert!(
            filter_values(uncounted).is_err(),
            "a value without its count is refused"
        );
        assert_eq!(
            list_values(r#"{"values":["Red","Green"]}"#).expect("list"),
            ["Red", "Green"]
        );
        assert_eq!(validation(r#"{"type":"any"}"#).expect("none").kind, "any");
        let help = r#"{"type":"any","operator":"equal","value1":"","value2":"","dropdown":true,"ignoreBlank":true,"showInput":true,"inputTitle":"","inputMessage":"An id","showError":false,"errorTitle":"","errorMessage":"","errorStyle":"stop"}"#;
        assert_eq!(validation(help).expect("help").input_message, "An id");
        assert!(
            validation(r#"{"type":"list","operator":"equal","dropdown":true}"#).is_err(),
            "a part is missing"
        );
        let formats = formats(
            r#"{"formats":[{"key":1,"range":"A1:A3","kind":"cell","style":"Good","value1":"5"},{"key":2,"range":"B1","kind":"scale"}]}"#,
        )
        .expect("formats");
        assert_eq!(
            (formats[0].style.as_str(), formats[1].kind.as_str()),
            ("Good", "scale")
        );
        assert!(
            number_format(r#"{"code":"0.00"}"#).is_err(),
            "a missing kind fails"
        );
        assert_eq!(
            number_check_query("0.0 %"),
            ".uno:NumberFormatCode?code=0.0%20%25"
        );
    }

    #[test]
    fn marks_read_with_their_sheet_and_none_is_an_error() {
        let two = r#"{"commandName":".uno:ElyMarked","marked":"S!$A$1:$B$2,T!$C$3","cursor":"S!$B$1","tabs":["0","1"]}"#;
        assert_eq!(
            marked(two).expect("marks"),
            "S!$A$1:$B$2,T!$C$3 at S!$B$1 on 0,1"
        );
        assert_eq!(cursor(two).expect("cursor"), "S!$B$1");
        assert!(
            marked(r#"{"commandName":".uno:ElyMarked"}"#).is_err(),
            "no view"
        );
        assert!(
            marked(r#"{"marked":"","cursor":"S!$A$1","tabs":["0"]}"#).is_err(),
            "nothing marked"
        );
        assert!(
            marked(r#"{"marked":"S!$A$1","cursor":"S!$A$1","tabs":[]}"#).is_err(),
            "no sheet"
        );
    }
}
