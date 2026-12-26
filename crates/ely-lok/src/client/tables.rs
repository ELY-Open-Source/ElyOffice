//! Named tables, from the kernel or by reading their formulas.

use std::io;

use super::{Doc, Worker};
use crate::sheet::{self, Table};

impl Worker {
    /// Every named table. An older kernel is read by formula.
    pub fn tables(&mut self, doc: &Doc) -> io::Result<Vec<Table>> {
        if let Ok(json) = self.values(doc, sheet::TABLES)
            && json.contains("\"tables\"")
        {
            return sheet::tables(&json);
        }
        self.tables_by_formula(doc)
    }

    /// Finds `TableN` ranges without changing the undo history.
    fn tables_by_formula(&mut self, doc: &Doc) -> io::Result<Vec<Table>> {
        let sheets = doc.sheets(self)?;
        let sheet = sheets
            .list
            .get(sheets.current)
            .map(|sheet| sheet.name.clone())
            .ok_or_else(|| io::Error::other("the workbook has no sheet"))?;
        let cursor = sheet::marked(&self.values(doc, sheet::MARKED)?)?;
        let scratch = far_cell(self, doc, &sheet)?;
        let mut writes = 0u32;
        let found = (1..64)
            .map(|n| format!("Table{n}"))
            .map(|name| self.read_table(doc, &scratch, &name, &sheets, &mut writes))
            .collect::<io::Result<Vec<_>>>();
        for _ in 0..writes {
            self.run(doc, "edit.undo", &[])?;
        }
        self.run(doc, "cell.goto", &[&cursor_cell(&cursor, &sheet)])?;
        Ok(found?.into_iter().flatten().collect())
    }

    /// One table, or none when the name is free.
    fn read_table(
        &mut self,
        doc: &Doc,
        scratch: &str,
        name: &str,
        sheets: &crate::Sheets,
        writes: &mut u32,
    ) -> io::Result<Option<Table>> {
        let width = self.ask(doc, scratch, &format!("=COLUMNS({name}[#Headers])"), writes)?;
        let Ok(cols) = width.parse::<u32>() else {
            return Ok(None);
        };
        let rows = self
            .ask(doc, scratch, &format!("=ROWS({name}[#All])"), writes)?
            .parse::<u32>()
            .map_err(|_| io::Error::other(format!("{name} has no rows")))?;
        if cols == 0 || rows == 0 {
            return Ok(None);
        }
        let mut headers = Vec::new();
        for col in 1..=cols {
            headers.push(self.ask(
                doc,
                scratch,
                &format!("=INDEX({name}[#Headers],1,{col})"),
                writes,
            )?);
        }
        let sheet_n = self
            .ask(doc, scratch, &format!("=SHEET({name})"), writes)?
            .parse::<usize>()
            .map_err(|_| io::Error::other(format!("{name} has no sheet")))?;
        let row = self
            .ask(doc, scratch, &format!("=ROW({name}[#Headers])"), writes)?
            .parse::<u32>()
            .map_err(|_| io::Error::other(format!("{name} has no row")))?;
        let col = self
            .ask(doc, scratch, &format!("=COLUMN({name}[#Headers])"), writes)?
            .parse::<u32>()
            .map_err(|_| io::Error::other(format!("{name} has no column")))?;
        let Some(sheet) = sheets.list.get(sheet_n.saturating_sub(1)) else {
            return Ok(None);
        };
        if row == 0 || col == 0 {
            return Ok(None);
        }
        let area = (col - 1, row - 1, col - 1 + cols - 1, row - 1 + rows - 1);
        let filter = self.filter_at(doc, &sheet.name, area.0, area.1)?;
        Ok(Some(Table {
            name: name.into(),
            sheet: sheet.name.clone(),
            area,
            headers,
            filter,
        }))
    }

    /// Writes `formula` in `scratch` and reads its text.
    fn ask(
        &mut self,
        doc: &Doc,
        scratch: &str,
        formula: &str,
        writes: &mut u32,
    ) -> io::Result<String> {
        self.run(doc, "cell.set", &[scratch, formula])?;
        *writes += 1;
        Ok(sheet::cell_at(&self.values(doc, &sheet::cell_at_query(scratch))?)?.text)
    }

    /// Whether the header cell offers a filter list.
    fn filter_at(&mut self, doc: &Doc, sheet: &str, col: u32, row: u32) -> io::Result<bool> {
        self.run(
            doc,
            "cell.goto",
            &[&format!(
                "{}!{}",
                sheet::sheet_ref(sheet),
                sheet::address(col, row)
            )],
        )?;
        let json = self.values(doc, &sheet::cell_query(sheet::FILTER, col, row))?;
        Ok(!sheet::filter_values(&json)?.entries.is_empty())
    }
}

/// The far corner of the current sheet.
fn far_cell(worker: &mut Worker, doc: &Doc, sheet: &str) -> io::Result<String> {
    let geometry = sheet::geometry(&worker.values(doc, sheet::GEOMETRY)?)?;
    let col = geometry.columns.count().saturating_sub(1);
    let row = geometry.rows.count().saturating_sub(1);
    Ok(format!(
        "{}!{}",
        sheet::sheet_ref(sheet),
        sheet::address(col, row)
    ))
}

/// The first marked cell, with its sheet.
fn cursor_cell(marked: &str, sheet: &str) -> String {
    let address = marked
        .split_whitespace()
        .nth(2)
        .unwrap_or("A1")
        .split(':')
        .next()
        .unwrap_or("A1");
    if address.contains('!') {
        address.to_string()
    } else {
        format!("{}!{address}", sheet::sheet_ref(sheet))
    }
}
