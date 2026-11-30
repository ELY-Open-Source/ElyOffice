//! Other programs read and write open workbooks (GitHub #19).

use std::{
    io,
    path::{Path, PathBuf},
};

use ely_lok::{Doc, Worker, sheet};
use ely_office::{
    headless::{self, LokHost, LokSpec},
    prelude::*,
    remote::{self, Cli, pairs},
};
use ely_platform::AppId;
use ely_ui::Ask;
use gpui::Context;

use crate::book::Book;

mod format;
mod range;
mod structure;

const BLANKS: &[(&str, &[u8])] = &[("xlsx", include_bytes!("../../../packaging/windows/new/new.xlsx"))];

const USAGE: &str = "usage: ely-table [--headless] docs | open FILE | new FILE | export FILE TARGET | save FILE
       ely-table --headless close FILE | stop | batch JSON
       ely-table cell get FILE ADDRESS | cell set FILE ADDRESS TEXT
       ely-table range get FILE ADDRESS | range set FILE ADDRESS DATA
       ely-table range merge|unmerge FILE ADDRESS
       ely-table format FILE ADDRESS PROPERTY=VALUE ...
       ely-table sheet list FILE
       ely-table sheet add FILE NAME [POSITION]
       ely-table sheet remove FILE SHEET
       ely-table sheet rename FILE SHEET NAME
       ely-table sheet freeze FILE ADDRESS
       ely-table rows insert|delete FILE ADDRESS
       ely-table rows height FILE ADDRESS SIZE
       ely-table columns insert|delete FILE ADDRESS
       ely-table columns width FILE ADDRESS SIZE
       ely-table calc auto FILE on|off | calc now FILE | calc all FILE
open and new start ElyTable if needed; the rest require it running (with FILE open).
--headless (or ELY_HEADLESS=1) runs without a window; close frees one file, stop ends the daemon.
batch runs a JSON array of command word lists in one headless call.
ADDRESS names its sheet (Sheet1!A1, Sheet1!5:7, Sheet1!C:E); each write is one undo step.
cell get prints JSON; cell set writes TEXT (= for a formula).
range: bare sheet = used area; DATA is a JSON 2-D array or TSV (- for stdin); \"\" clears a cell.
range merge keeps hidden cell values for unmerge.
format sets PROPERTY=VALUE ... in one undo step: bold, italic, underline, wrap, font, size, color,
background, number, align, valign, border, border-left|top|right|bottom|inner-h|inner-v.
border: all|outer|none; border-*: none or style:width:#RRGGBB (width pt/mm, max 2mm).
sheet: list prints JSON; POSITION starts at 1; freeze locks above/left of ADDRESS (A1 unfreezes).
calc: auto toggles automatic calculation; now recalculates dirty formulas; all recalculates hard.
SIZE is a number with cm, mm, in or pt (e.g. 2.5cm), or auto.
Any argument written as - is read from standard input, up to 64 MiB.
Exit codes: 0 success, 1 failed, 2 wrong usage, 3 not running.";

/// `ely-table open|new|export|cell|range|format|sheet|rows|columns|calc ...`; its exit code.
pub fn command_line() -> Option<i32> {
    remote::command_line(&Cli {
        app: AppId::Table,
        nouns: &[
            ("cell", request),
            ("range", range::request),
            ("format", format::request),
            ("sheet", structure::sheet),
            ("rows", structure::rows),
            ("columns", structure::columns),
            ("calc", calc_request),
        ],
        usage: USAGE,
        exact: &[],
        blanks: BLANKS,
        exports: &["xlsx", "ods", "pdf", "csv", "tsv"],
        serve: serve_headless,
    })
}

/// Runs ElyTable's headless daemon until `stop`.
fn serve_headless() -> i32 {
    headless::serve(AppId::Table, || {
        LokHost::for_app(LokSpec {
            kind: Book::KIND,
            blanks: BLANKS,
            run: |worker, doc, _, words| run_on(worker, doc, words),
            export: export_doc,
        })
    })
}

/// The words sent; the file made absolute.
fn request(words: &[&str]) -> Result<Vec<String>, String> {
    Ok(match *words {
        ["docs"] => vec!["docs".into()],
        ["get", path, address] => vec!["get".into(), remote::absolute(path)?, address.into()],
        ["set", path, address, text] => vec!["set".into(), remote::absolute(path)?, address.into(), text.into()],
        ["save", path] => vec!["save".into(), remote::absolute(path)?],
        _ => return Err("unknown command".into()),
    })
}

/// The words sent for `calc ...`.
fn calc_request(words: &[&str]) -> Result<Vec<String>, String> {
    Ok(match *words {
        ["auto", path, value] => {
            let on = pairs::switch("auto", value)?;
            vec!["calc.auto".into(), remote::absolute(path)?, on.to_string()]
        }
        ["now", path] => vec!["calc.now".into(), remote::absolute(path)?],
        ["all", path] => vec!["calc.all".into(), remote::absolute(path)?],
        _ => return Err("unknown command".into()),
    })
}

/// Runs one ElyTable command directly against `worker` and `doc`.
pub(super) fn run_on(worker: &mut Worker, doc: &Doc, words: &[String]) -> Result<String, String> {
    let failed = |error: io::Error| error.to_string();
    match words.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["get", _, address] => {
            let query = sheet::cell_at_query(address);
            let cell = sheet::cell_at(&worker.values(doc, &query).map_err(failed)?).map_err(failed)?;
            Ok(serde_json::json!({ "address": cell.address, "text": cell.text, "input": cell.input }).to_string())
        }
        ["set", _, address, text] => worker.run(doc, "cell.set", &[address, text]).map(|()| String::new()).map_err(failed),
        ["range.get", _, address] => range::run_get(worker, doc, address),
        ["range.set", _, address, rows] => range::run_set(worker, doc, address, rows),
        ["sheet.list", _] => structure::run_list(worker, doc),
        [verb, _, address, value]
            if ["sheet.", "rows.", "columns."].iter().any(|noun| verb.starts_with(noun))
                || ["range.merge", "range.unmerge", "range.format"].contains(verb) =>
        {
            structure::run_structure(worker, doc, verb, address, value)
        }
        ["calc.auto", _, value] => worker.run(doc, "calc.auto", &[value]).map(|()| String::new()).map_err(failed),
        ["calc.now", _] => worker.run(doc, "calc.now", &[]).map(|()| String::new()).map_err(failed),
        ["calc.all", _] => worker.run(doc, "calc.all", &[]).map(|()| String::new()).map_err(failed),
        _ => Err("unknown command".into()),
    }
}

/// Exports `doc` to `target` by extension.
pub(super) fn export_doc(worker: &mut Worker, doc: &Doc, work: &Path, target: &Path) -> io::Result<()> {
    let format = ely_office::files::save_as_format(&Book::KIND, target);
    let ext = target.extension().map(|ext| ext.to_string_lossy().to_lowercase()).unwrap_or_default();
    remote::export_to(work, target, |copy| {
        let url = ely_lok::file_url(copy);
        match (format, ext.as_str()) {
            (Some(format), _) => doc.save_as(worker, &url, format),
            (None, "csv") => doc.export_text(worker, &url, ','),
            (None, "tsv") => doc.export_text(worker, &url, '\t'),
            (None, _) => doc.export_pdf(worker, &url, &crate::output::WHOLE),
        }
    })
}

/// Whether `verb` only reads without changing document state.
fn is_read(verb: &str) -> bool {
    matches!(verb, "get" | "range.get" | "sheet.list")
}

impl Book {
    /// Answers a request; the kernel works off the window thread.
    pub fn answer(&mut self, ask: Ask, cx: &mut Context<Self>) {
        let Some((id, words, ask)) = self.asked(ask, cx) else {
            return;
        };
        let verb = words.first().map_or("", String::as_str);
        // A waiting file has loaded by now.
        if words.len() == 2 && verb == "score.load" {
            return ask.answer(Ok(String::new()));
        }
        if words.len() == 3 && verb == "export" {
            return self.export_for(id, PathBuf::from(&words[2]), ask, cx);
        }
        let read = is_read(verb);
        let work = move |worker: &mut Worker, doc: &Doc| Ok(run_on(worker, doc, &words));
        if read {
            self.read_in(id, work, move |_, done, _, _| ask.answer(done.map_err(|e| e.to_string()).and_then(|out| out)), cx);
        } else {
            self.write_in(id, work, move |_, done, _, _| ask.answer(done.map_err(|e| e.to_string()).and_then(|out| out)), cx);
        }
    }

    /// Copies to `target`; CSV and TSV take the shown sheet.
    fn export_for(&mut self, id: u64, target: PathBuf, ask: Ask, cx: &mut Context<Self>) {
        if !self.settled(id, cx) {
            return self.when_settled(id, move |book, _, cx| book.export_for(id, target, ask, cx));
        }
        let Some(work) = self.tab(id).map(|tab| tab.work.clone()) else {
            return ask.answer(Err(format!("tab {id} closed")));
        };
        let named = remote::path_json(&target.display().to_string());
        self.read_in(
            id,
            move |worker, doc| export_doc(worker, doc, &work, &target),
            move |_, done, _, _| ask.answer(done.map(|()| named).map_err(|error| error.to_string())),
            cx,
        );
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_words_carry_the_file_made_absolute() {
        let sent = super::request(&["get", "a.xlsx", "S!A1"]).expect("a request");
        assert_eq!((sent[0].as_str(), sent[2].as_str()), ("get", "S!A1"));
        assert!(std::path::Path::new(&sent[1]).is_absolute(), "{sent:?}");
        assert!(super::request(&["get", "a.xlsx"]).is_err(), "too few words");
        assert!(super::request(&["drop", "a.xlsx"]).is_err(), "no such verb");
        let auto = super::calc_request(&["auto", "a.xlsx", "off"]).expect("calc auto");
        assert_eq!((auto[0].as_str(), auto[2].as_str()), ("calc.auto", "false"));
        assert_eq!(super::calc_request(&["now", "a.xlsx"]).expect("now")[0], "calc.now");
        assert_eq!(super::calc_request(&["all", "a.xlsx"]).expect("all")[0], "calc.all");
        assert!(super::calc_request(&["auto", "a.xlsx", "maybe"]).is_err());
    }

    #[test]
    fn headless_table_runs_batch_calc_save_export_and_conflict_check() {
        use ely_office::{
            Host as _,
            headless::{LokHost, LokSpec, Scratch, dispatch},
        };

        let Some(_install) = ely_lok::test_install() else {
            return eprintln!("SKIP: no pinned LOK build");
        };
        ely_platform::test_root();
        let dir = Scratch::new().expect("scratch");
        let file = dir.path().join("book.xlsx").display().to_string();
        let csv = dir.path().join("out.csv").display().to_string();
        let mut host = LokHost::with_profile(
            LokSpec {
                kind: crate::book::Book::KIND,
                blanks: super::BLANKS,
                run: |worker, doc, _, words| super::run_on(worker, doc, words),
                export: super::export_doc,
            },
            dir.path().join("profile"),
        );
        let rows = r#"[["10","=A1*2"],["20","=A2*3"]]"#;
        let batch = serde_json::json!([
            ["new", &file],
            ["calc.auto", &file, "false"],
            ["range.set", &file, "Sheet1!A1", rows],
            ["cell.set", &file, "Sheet1!A1", "15"],
            ["get", &file, "Sheet1!B1"],
            ["calc.all", &file],
            ["get", &file, "Sheet1!B1"],
            ["sheet.add", &file, "Extra", ""],
            ["sheet.list", &file],
            ["save", &file],
            ["export", &file, &csv],
            ["close", &file]
        ])
        .to_string();
        // `cell.set` maps to `set` in the protocol.
        let batch = batch.replace(r#""cell.set""#, r#""set""#);
        let (out, stop) = dispatch(&mut host, &["batch".into(), batch]);
        assert!(!stop);
        let results: Vec<String> = serde_json::from_str(&out.expect("batch succeeded")).expect("json");
        let before: serde_json::Value = serde_json::from_str(&results[4]).expect("before json");
        let after: serde_json::Value = serde_json::from_str(&results[6]).expect("after json");
        assert_eq!(before["text"], "20", "manual calc waits before calc.all");
        assert_eq!(after["text"], "30", "calc.all recalculates formula");
        assert!(results[8].contains("Extra"), "sheet added: {}", results[8]);
        assert!(std::fs::read_to_string(&csv).expect("csv").contains("30"));
        assert!(dispatch(&mut host, &["open".into(), file.clone()]).0.is_ok());
        let saved = dispatch(&mut host, &["get".into(), file.clone(), "Sheet1!B1".into()]).0.expect("reopened");
        let reopened: serde_json::Value = serde_json::from_str(&saved).expect("json");
        assert_eq!(reopened["text"], "30", "persisted on disk");
        std::fs::write(dir.path().join("book.xlsx"), b"outside").expect("tamper");
        let conflict = dispatch(&mut host, &["save".into(), file.clone()]).0.expect_err("conflict");
        assert!(conflict.contains("changed on disk"), "{conflict}");
        let (_, stopped) = dispatch(&mut host, &["stop".into()]);
        assert!(stopped);
        ely_office::headless::Handler::shutdown(&mut host);
    }
}
