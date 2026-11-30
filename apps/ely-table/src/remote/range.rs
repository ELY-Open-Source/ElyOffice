//! `range get|set`: a block of cells by address (#107).

use ely_lok::{
    Doc, Worker,
    sheet::range::{self, MOST, Refused},
};
use ely_office::remote::{
    self,
    grid::{EMPTY, grouped, rows},
};

/// The words sent for `range ...`; DATA is checked here.
pub(super) fn request(words: &[&str]) -> Result<Vec<String>, String> {
    Ok(match *words {
        ["get", path, address] => vec!["range.get".into(), remote::absolute(path)?, address.into()],
        ["set", path, address, data] => {
            let rows = rows(data).map_err(|reason| DATA.replace("{reason}", &reason))?;
            let cells = rows.len() as u64 * rows[0].len() as u64;
            if cells > MOST {
                return Err(big(address, cells));
            }
            vec!["range.set".into(), remote::absolute(path)?, address.into(), range::rows_json(&rows)]
        }
        [verb @ ("merge" | "unmerge"), path, address] => super::structure::merge(verb, path, address)?,
        _ => return Err("unknown command".into()),
    })
}

const DATA: &str = "range data must be a JSON array of string rows or TSV: {reason}";
pub(super) const ADDRESS: &str = "{address}: names no range on an existing sheet";

fn big(address: &str, cells: u64) -> String {
    format!("{address}: {} cells exceeds the 1,000,000-cell limit", grouped(cells))
}

fn sized(template: &str, address: &str, rows: usize, columns: usize) -> String {
    template.replace("{address}", address).replace("{rows}", &rows.to_string()).replace("{columns}", &columns.to_string())
}

/// Why the kernel's refusal stops this command.
fn refused(why: Refused, address: &str, rows: usize, columns: usize) -> String {
    match why {
        Refused::Address => ADDRESS.replace("{address}", address),
        Refused::Size(cells) => big(address, cells),
        Refused::Shape => sized("{address}: range does not match data size ({rows} rows, {columns} columns)", address, rows, columns),
        Refused::Edge => sized("{address}: data runs past the end of the sheet ({rows} rows, {columns} columns)", address, rows, columns),
    }
}

/// Reads `address` directly from `doc` as JSON.
pub(super) fn run_get(worker: &mut Worker, doc: &Doc, address: &str) -> Result<String, String> {
    let query = range::read_query(address);
    let read = range::read(&worker.values(doc, &query).map_err(|error| error.to_string())?)
        .map_err(|error| error.to_string())?
        .map_err(|why| refused(why, address, 0, 0))?;
    let rows: Vec<Vec<_>> = read
        .rows
        .iter()
        .map(|row| row.iter().map(|cell| serde_json::json!({ "text": cell.text, "input": cell.input })).collect())
        .collect();
    Ok(serde_json::json!({ "address": read.address, "rows": rows }).to_string())
}

/// Writes JSON `rows` into `address` on `doc`.
pub(super) fn run_set(worker: &mut Worker, doc: &Doc, address: &str, rows: &str) -> Result<String, String> {
    let data: Vec<Vec<String>> = serde_json::from_str(rows).map_err(|error| DATA.replace("{reason}", &error.to_string()))?;
    let (height, width) = (data.len(), data.first().map_or(0, Vec::len));
    if width == 0 {
        return Err(DATA.replace("{reason}", EMPTY));
    }
    let query = range::target_query(address, height, width);
    let to = range::target(&worker.values(doc, &query).map_err(|error| error.to_string())?)
        .map_err(|error| error.to_string())?
        .map_err(|why| refused(why, address, height, width))?;
    worker.run(doc, "range.set", &[&to, rows]).map(|()| String::new()).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_carry_the_file_and_json_rows() {
        let sent = request(&["set", "a.xlsx", "S!B2", "x\ty"]).expect("a request");
        assert_eq!((sent[0].as_str(), sent[2].as_str(), sent[3].as_str()), ("range.set", "S!B2", r#"[["x","y"]]"#));
        assert!(std::path::Path::new(&sent[1]).is_absolute(), "{sent:?}");
        assert_eq!(request(&["get", "a.xlsx", "S"]).expect("a read")[0], "range.get");
        assert!(request(&["get", "a.xlsx"]).is_err(), "too few words");
        let wide = "x\t".repeat(1001) + "x";
        let tall = std::iter::repeat_n(wide.as_str(), 1000).collect::<Vec<_>>().join("\n");
        assert_eq!(request(&["set", "a.xlsx", "S!A1", &tall]), Err("S!A1: 1,002,000 cells exceeds the 1,000,000-cell limit".into()));
    }
}
