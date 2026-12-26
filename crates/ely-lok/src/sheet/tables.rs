//! Named tables: database ranges with a header and a filter.

use std::io;

/// The workbook's named tables.
pub const TABLES: &str = ".uno:ElyTables";

/// One named table.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub name: String,
    pub sheet: String,
    /// First column, row, last column, row; all from 0.
    pub area: (u32, u32, u32, u32),
    pub headers: Vec<String>,
    pub filter: bool,
}

impl Table {
    /// The table as `Sheet!A1:B3`.
    pub fn span(&self) -> String {
        let (c0, r0, c1, r1) = self.area;
        let from = super::address(c0, r0);
        let range = if (c0, r0) == (c1, r1) {
            from
        } else {
            format!("{from}:{}", super::address(c1, r1))
        };
        format!("{}!{range}", sheet_ref(&self.sheet))
    }
}

/// Parses `.uno:ElyTables`.
pub fn tables(json: &str) -> io::Result<Vec<Table>> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|error| io::Error::other(format!("bad tables: {error}")))?;
    let bad = || io::Error::other(format!("unreadable tables: {value}"));
    value["tables"]
        .as_array()
        .ok_or_else(bad)?
        .iter()
        .map(|entry| {
            let text = |key: &str| entry[key].as_str().map(str::to_string).ok_or_else(bad);
            let number = |key: &str| {
                entry[key]
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or_else(bad)
            };
            let headers = entry["headers"]
                .as_array()
                .ok_or_else(bad)?
                .iter()
                .map(|header| header.as_str().map(str::to_string).ok_or_else(bad))
                .collect::<io::Result<_>>()?;
            Ok(Table {
                name: text("name")?,
                sheet: text("sheet")?,
                area: (
                    number("col")?,
                    number("row")?,
                    number("last_col")?,
                    number("last_row")?,
                ),
                headers,
                filter: entry["filter"].as_bool().ok_or_else(bad)?,
            })
        })
        .collect()
}

/// Whether `name` can name a table.
pub fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_alphabetic() || first == '_') {
        return false;
    }
    name.chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '.')
        && !cell_name(name)
}

/// The next unused `TableN`.
pub fn next_name(tables: &[Table]) -> String {
    (1..)
        .map(|n| format!("Table{n}"))
        .find(|name| {
            !tables
                .iter()
                .any(|table| table.name.eq_ignore_ascii_case(name))
        })
        .unwrap_or_else(|| "Table1".into())
}

/// A structured reference to one column.
pub fn reference(table: &str, column: &str) -> String {
    let plain = !column.is_empty() && column.chars().all(|c| c.is_alphanumeric() || c == '_');
    if plain {
        format!("{table}[{column}]")
    } else {
        format!("{table}[[{}]]", column.replace(']', "]]"))
    }
}

/// `Sheet1` or a quoted sheet name.
pub fn sheet_ref(name: &str) -> String {
    if name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        name.to_string()
    } else {
        format!("'{}'", name.replace('\'', "''"))
    }
}

/// Whether a name looks like an A1 cell.
fn cell_name(name: &str) -> bool {
    let letters = name.chars().take_while(|c| c.is_ascii_alphabetic()).count();
    letters > 0
        && letters <= 3
        && name[letters..].chars().all(|c| c.is_ascii_digit())
        && !name[letters..].is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_references_follow_excel() {
        assert!(valid_name("Sales"));
        assert!(valid_name("Table1"));
        assert!(!valid_name(""));
        assert!(!valid_name("A1"));
        assert!(!valid_name("Sales Data"));
        assert_eq!(reference("Sales", "Amount"), "Sales[Amount]");
        assert_eq!(reference("Sales", "Unit price"), "Sales[[Unit price]]");
        let found = [Table {
            name: "Table1".into(),
            sheet: "S".into(),
            area: (0, 0, 1, 2),
            headers: vec!["Item".into(), "Amount".into()],
            filter: true,
        }];
        assert_eq!(next_name(&found), "Table2");
        assert_eq!(found[0].span(), "S!A1:B3");
    }
}
