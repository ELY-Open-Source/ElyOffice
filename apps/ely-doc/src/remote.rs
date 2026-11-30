//! Other programs read and edit open documents' text.

use std::{
    io,
    path::{Path, PathBuf},
};

use ely_lok::{Doc, Pdf, Worker, review};
use ely_office::{
    headless::{self, LokHost, LokSpec},
    prelude::*,
    remote::{self, Cli},
};
use ely_platform::AppId;
use ely_ui::Ask;
use gpui::Context;

use crate::docs::Docs;
use crate::output::Format;

mod format;
mod image;
mod table;
mod text;

const BLANKS: &[(&str, &[u8])] = &[("docx", include_bytes!("../../../packaging/windows/new/new.docx"))];

const USAGE: &str = "usage: ely-doc [--headless] docs
       ely-doc [--headless] open FILE
       ely-doc [--headless] new FILE
       ely-doc [--headless] export FILE TARGET
       ely-doc [--headless] save FILE
       ely-doc --headless close FILE | stop | batch JSON
       ely-doc text get FILE [--json]
       ely-doc text replace FILE FIND WITH
       ely-doc text append FILE TEXT [--style STYLE]
       ely-doc format FILE FIND PROPERTY=VALUE ...
       ely-doc table insert FILE DATA [--after FIND] [--header]
       ely-doc image insert FILE IMAGE [--after FIND] [--width SIZE]
open and new start ElyDoc if needed; the rest require it running (with FILE open).
--headless (or ELY_HEADLESS=1) runs without a window; close frees one file, stop ends the daemon.
batch runs a JSON array of command word lists in one headless call.
get prints the body text, one paragraph per line; notes, comments and frames are left out.
With --json, get prints a JSON array of {\"style\", \"text\"} objects.
replace changes every exact, case-matched FIND; newlines in WITH start new paragraphs (one undo).
append adds lines as paragraphs at the end (--style uses English name, e.g. Heading 1; one undo).
format styles every exact, case-matched FIND (one undo): bold, italic, underline (on|off), font,
size (1-999), color (#RRGGBB|none), style (English paragraph style for each matching paragraph).
table insert adds a JSON/TSV table at end or --after FIND (--header repeats row 1; one undo).
image insert embeds IMAGE at end or --after FIND (--width SIZE: cm/mm/in/pt, 1pt-100cm; one undo).
Any argument written as - is read from standard input, up to 64 MiB.
Exit codes: 0 success, 1 failed, 2 wrong usage, 3 not running.";

/// Every page, as the export dialog starts.
const WHOLE: Pdf = Pdf {
    pages: None,
    comments: false,
    changes: true,
    handouts: 0,
};

/// `ely-doc open|new|export|text|format|table|image ...`; its exit code.
pub fn command_line() -> Option<i32> {
    remote::command_line(&Cli {
        app: AppId::Doc,
        nouns: &[("text", request), ("format", format::request), ("table", table::request), ("image", image::request)],
        usage: USAGE,
        exact: &[],
        blanks: BLANKS,
        exports: &crate::output::EXTENSIONS,
        serve: serve_headless,
    })
}

/// Runs ElyDoc's headless daemon until `stop`.
fn serve_headless() -> i32 {
    headless::serve(AppId::Doc, || {
        LokHost::for_app(LokSpec {
            kind: Docs::KIND,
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
        ["get", path] => vec!["get".into(), remote::absolute(path)?],
        ["get", path, "--json"] => vec!["get".into(), remote::absolute(path)?, "--json".into()],
        ["replace", path, find, with] => vec!["replace".into(), remote::absolute(path)?, find.into(), with.into()],
        ["append", path, text] => vec!["append".into(), remote::absolute(path)?, text.into(), String::new()],
        ["append", path, text, "--style", style] => vec!["append".into(), remote::absolute(path)?, text.into(), style.into()],
        ["save", path] => vec!["save".into(), remote::absolute(path)?],
        _ => return Err("unknown command".into()),
    })
}

/// Runs one ElyDoc command directly against `worker` and `doc`.
pub(super) fn run_on(worker: &mut Worker, doc: &Doc, words: &[String]) -> Result<String, String> {
    let failed = |error: io::Error| error.to_string();
    match words.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["get", _, rest @ ..] if rest.len() <= 1 => {
            let paragraphs = body(worker, doc).map_err(failed)?;
            if rest.is_empty() {
                return Ok(joined(&paragraphs));
            }
            let listed: Vec<_> = paragraphs.iter().map(|it| serde_json::json!({ "style": it.style, "text": it.text })).collect();
            Ok(serde_json::Value::from(listed).to_string())
        }
        ["replace", _, find, with] => {
            let (command, mode, find, with) = match text::breaks(find, with) {
                Ok(None) => ("text.replace", "1", (*find).to_owned(), (*with).to_owned()),
                Ok(Some((find, with))) => ("text.replace_breaks", "2", find, with),
                Err(why) => return Err(why.into()),
            };
            worker
                .run(doc, command, &[&find, "false", "3", "0", "0", mode, &with, "true"])
                .map(|()| String::new())
                .map_err(|error| format!("nothing replaced: {error}"))
        }
        ["append", _, lines, style] => {
            let lines = text::lines(lines).map_err(String::from)?;
            // The style is checked first, so nothing half-happens.
            if let Some(why) = text::style_missing(worker, doc, style).map_err(failed)? {
                return Err(why);
            }
            worker.run(doc, "text.append", &[&lines, style]).map(|()| String::new()).map_err(failed)
        }
        ["format", file, find, fields] => {
            let nothing = format::NOTHING.replace("{file}", file).replace("{find}", find);
            if let Some(why) = text::style_missing(worker, doc, format::style(fields)).map_err(failed)? {
                return Err(why);
            }
            // The style exists, so a refusal means no match.
            worker.run(doc, "text.format", &[find, fields]).map(|()| String::new()).map_err(|error| {
                log::info!("doc: another program's format took nothing: {error}");
                nothing
            })
        }
        ["table.insert", file, cells, after, header] => {
            let nothing = format::NOTHING.replace("{file}", file).replace("{find}", after);
            match worker.run(doc, "text.table", &[cells, after, header]) {
                // DATA was checked; a refusal after FIND means no match.
                Err(error) if !after.is_empty() => {
                    log::info!("doc: another program's table found no place: {error}");
                    Err(nothing)
                }
                done => done.map(|()| String::new()).map_err(failed),
            }
        }
        ["image.insert", file, url, after, width, image] => {
            let nothing = format::NOTHING.replace("{file}", file).replace("{find}", after);
            let unread = image::READ.replace("{image}", image);
            // FIND checked first: a refusal means the picture.
            if !after.is_empty() && !joined(&body(worker, doc).map_err(failed)?).contains(after) {
                return Err(nothing);
            }
            worker.run(doc, "text.image", &[url, after, width]).map(|()| String::new()).map_err(|error| {
                log::info!("doc: another program's picture was not read: {error}");
                unread
            })
        }
        _ => Err("unknown command".into()),
    }
}

/// Exports `doc` to `target` by extension.
pub(super) fn export_doc(worker: &mut Worker, doc: &Doc, work: &Path, target: &Path) -> io::Result<()> {
    let ext = target.extension().and_then(|ext| ext.to_str()).unwrap_or_default();
    let Some(format) = Format::of(ext) else {
        return Err(io::Error::other(format!("{}: cannot export to this type", target.display())));
    };
    if format == Format::Markdown && crate::markdown::held_by_mark(target)? {
        return Err(io::Error::other("ElyMark has the target open"));
    }
    remote::export_to(work, target, |copy| {
        let url = ely_lok::file_url(copy);
        match format {
            Format::Pdf => doc.export_pdf(worker, &url, &WHOLE),
            _ => format.write(worker, doc, &url),
        }
    })
}

impl Docs {
    /// Answers a request; the kernel works off the window thread.
    pub fn answer_request(&mut self, ask: Ask, cx: &mut Context<Self>) {
        let Some((id, words, ask)) = self.asked(ask, cx) else {
            return;
        };
        let verb = words.first().map_or("", String::as_str);
        if words.len() == 3 && verb == "export" {
            return self.export_for(id, PathBuf::from(&words[2]), ask, cx);
        }
        if self.tab(id).is_none() {
            return ask.answer(Err(format!("tab {id} closed")));
        }
        let read = verb == "get";
        let work = move |worker: &mut Worker, doc: &Doc| Ok(run_on(worker, doc, &words));
        if read {
            self.read_in(id, work, move |_, done, _, _| ask.answer(done.map_err(|e| e.to_string()).and_then(|out| out)), cx);
        } else {
            self.write_in(id, work, move |_, done, _, _| ask.answer(done.map_err(|e| e.to_string()).and_then(|out| out)), cx);
        }
    }

    /// A copy at `target` by its extension; the tab stays.
    fn export_for(&mut self, id: u64, target: PathBuf, ask: Ask, cx: &mut Context<Self>) {
        if !self.settled(id, cx) {
            return self.when_settled(id, move |docs, _, cx| docs.export_for(id, target, ask, cx));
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

/// The body as the kernel holds it; nothing exported.
fn body(worker: &mut ely_lok::Worker, doc: &ely_lok::Doc) -> std::io::Result<Vec<review::Paragraph>> {
    review::body(&worker.values(doc, review::BODY)?)
}

/// One paragraph a line.
fn joined(paragraphs: &[review::Paragraph]) -> String {
    paragraphs.iter().map(|it| it.text.as_str()).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_words_carry_the_file_made_absolute() {
        let sent = super::request(&["replace", "a.docx", "cat", "dog"]).expect("a request");
        assert_eq!((sent[0].as_str(), sent[2].as_str(), sent[3].as_str()), ("replace", "cat", "dog"));
        assert!(std::path::Path::new(&sent[1]).is_absolute(), "{sent:?}");
        assert!(super::request(&["replace", "a.docx", "cat"]).is_err(), "too few words");
        assert!(super::request(&["set", "a.docx"]).is_err(), "no such verb");
    }

    #[test]
    fn headless_doc_creates_edits_saves_and_reopens() {
        use ely_office::{
            Host as _,
            headless::{Handler as _, LokHost, LokSpec, Scratch, dispatch},
        };

        let Some(_install) = ely_lok::test_install() else {
            return eprintln!("SKIP: no pinned LOK build");
        };
        ely_platform::test_root();
        let dir = Scratch::new().expect("scratch");
        let file = dir.path().join("draft.docx").display().to_string();
        let mut host = LokHost::with_profile(
            LokSpec {
                kind: crate::docs::Docs::KIND,
                blanks: super::BLANKS,
                run: |worker, doc, _, words| super::run_on(worker, doc, words),
                export: super::export_doc,
            },
            dir.path().join("profile"),
        );
        let batch = serde_json::json!([
            ["new", &file],
            ["append", &file, "hello cat", ""],
            ["replace", &file, "cat", "fox"],
            ["get", &file],
            ["save", &file],
            ["close", &file]
        ])
        .to_string();
        let (out, _) = dispatch(&mut host, &["batch".into(), batch]);
        let results: Vec<String> = serde_json::from_str(&out.expect("batch")).expect("json");
        assert!(results[3].contains("hello fox"), "got {:?}", results[3]);
        assert!(dispatch(&mut host, &["open".into(), file.clone()]).0.is_ok());
        let text = dispatch(&mut host, &["get".into(), file]).0.expect("read");
        assert!(text.contains("hello fox"), "reopened: {text:?}");
        host.shutdown();
    }
}
