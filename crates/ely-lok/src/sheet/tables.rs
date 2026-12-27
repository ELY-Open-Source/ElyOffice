//! Named tables: database ranges with a header and a filter.

use std::io;

use crate::{Doc, Worker};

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

/// Every named table of the workbook.
pub fn read_tables(worker: &mut Worker, doc: &Doc) -> io::Result<Vec<Table>> {
    tables(&worker.values(doc, TABLES)?)
}

/// Parses `.uno:ElyTables`.
fn tables(json: &str) -> io::Result<Vec<Table>> {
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

/// Whether `name` can name a table, by the kernel's rule.
pub fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_alphabetic() || first == '_') {
        return false;
    }
    name.chars().all(|c| c.is_alphanumeric() || c == '_') && !cell_name(name)
}

/// The next `TableN` no table and no workbook name has.
pub fn next_name(tables: &[Table], names: &[super::Name]) -> String {
    let global = names.iter().filter(|name| name.scope.is_empty());
    let taken: Vec<&str> = (tables.iter().map(|table| table.name.as_str()))
        .chain(global.map(|name| name.name.as_str()))
        .collect();
    (1..)
        .map(|n| format!("Table{n}"))
        .find(|name| !taken.iter().any(|taken| taken.eq_ignore_ascii_case(name)))
        .unwrap_or_else(|| "Table1".into())
}

/// A structured reference to one column.
pub fn reference(table: &str, column: &str) -> String {
    let plain = !column.is_empty() && column.chars().all(|c| c.is_alphanumeric() || c == '_');
    if plain {
        format!("{table}[{column}]")
    } else {
        // Excel puts a quote before these.
        let column: String = column
            .chars()
            .flat_map(|c| {
                let mark = matches!(c, '[' | ']' | '#' | '\'').then_some('\'');
                mark.into_iter().chain([c])
            })
            .collect();
        format!("{table}[[{column}]]")
    }
}

/// `Sheet1` or a quoted sheet name.
pub fn sheet_ref(name: &str) -> String {
    if name.is_ascii() && valid_name(name) {
        name.to_string()
    } else {
        format!("'{}'", name.replace('\'', "''"))
    }
}

/// Whether a name reads as an A1 or R1C1 cell.
fn cell_name(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    if upper.starts_with(['R', 'C'])
        && upper
            .chars()
            .all(|c| matches!(c, 'R' | 'C') || c.is_ascii_digit())
        && upper.matches('R').count() <= 1
        && upper.matches('C').count() <= 1
    {
        return true;
    }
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
        assert!(!valid_name("Sales.Data"));
        assert!(!valid_name("R1C1"));
        assert!(valid_name("Rc_1") && valid_name("Record"));
        assert_eq!(reference("Sales", "Amount"), "Sales[Amount]");
        assert_eq!(reference("Sales", "Unit price"), "Sales[[Unit price]]");
        assert_eq!(reference("Sales", "Net [#]"), "Sales[[Net '['#']]]");
        assert_eq!(sheet_ref("Plan"), "Plan");
        assert_eq!(sheet_ref("2026"), "'2026'");
        assert_eq!(sheet_ref("Ann's"), "'Ann''s'");
        let found = [Table {
            name: "Table1".into(),
            sheet: "S".into(),
            area: (0, 0, 1, 2),
            headers: vec!["Item".into(), "Amount".into()],
            filter: true,
        }];
        assert_eq!(next_name(&found, &[]), "Table2");
        let named = |name: &str, scope: &str| crate::sheet::Name {
            name: name.into(),
            scope: scope.into(),
            formula: String::new(),
            range: String::new(),
            broken: false,
        };
        let names = [named("TABLE2", ""), named("Table3", "S")];
        assert_eq!(next_name(&found, &names), "Table3");
        assert_eq!(found[0].span(), "S!A1:B3");
    }
}
