//! Other programs read and edit open decks' text.

use std::{
    io,
    path::{Path, PathBuf},
};

use ely_lok::{Doc, Rect, Worker};
use ely_office::{
    headless::{self, LokHost, LokSpec},
    prelude::*,
    remote::{self, Cli},
};
use ely_platform::AppId;
use ely_ui::Ask;
use gpui::Context;

use crate::deck::Deck;

mod image;
mod slide;
mod text;

const BLANKS: &[(&str, &[u8])] = &[("pptx", include_bytes!("../../../packaging/windows/new/new.pptx"))];

const USAGE: &str = "usage: ely-show [--headless] docs
       ely-show [--headless] open FILE
       ely-show [--headless] new FILE
       ely-show [--headless] export FILE TARGET
       ely-show [--headless] save FILE
       ely-show --headless close FILE | stop | batch JSON
       ely-show text get FILE
       ely-show text replace FILE FIND WITH
       ely-show text set FILE N title|body TEXT
       ely-show notes get FILE N
       ely-show notes set FILE N TEXT
       ely-show slide list FILE
       ely-show slide add FILE [POSITION] [--layout NAME]
       ely-show slide duplicate FILE N
       ely-show slide delete FILE N
       ely-show slide move FILE N TO
       ely-show image insert FILE N IMAGE [--width SIZE]
open and new start ElyShow if needed; the rest require it running (with FILE open).
--headless (or ELY_HEADLESS=1) runs without a window; close frees one file, stop ends the daemon.
batch runs a JSON array of command word lists in one headless call.
text get prints slides (form feed between; no notes/comments).
text replace changes exact FIND; newlines in WITH start new paragraphs (1 undo per text box).
text set: slide N title/body, line/paragraph (refuses mixed formatting; 1 undo, view stays).
notes get/set: slide N notes, line/paragraph (set refuses mixed formatting; 1 undo, view stays).
slide: list prints JSON; add/duplicate/delete/move are 1 undo (view stays; POSITION defaults last).
image insert centers IMAGE on slide N (--width SIZE: cm/mm/in/pt, 1pt-100cm; 1 undo, view stays).
layouts (default title-content): blank, title, title-content, title-2-content, title-only,
centered-text, title-content-2-content, title-2-content-content, title-content-over-content,
title-2-content-over-content, title-4-content, title-6-content.
Any argument written as - is read from standard input, up to 64 MiB.
Exit codes: 0 success, 1 failed, 2 wrong usage, 3 not running.";

/// `ely-show open|new|export|text ...`; its exit code.
pub fn command_line() -> Option<i32> {
    remote::command_line(&Cli {
        app: AppId::Show,
        nouns: &[("text", request), ("notes", text::notes_request), ("slide", slide::request), ("image", image::request)],
        usage: USAGE,
        exact: &[],
        blanks: BLANKS,
        exports: &["pptx", "odp", "pdf"],
        serve: serve_headless,
    })
}

/// Runs ElyShow's headless daemon until `stop`.
fn serve_headless() -> i32 {
    headless::serve(AppId::Show, || {
        LokHost::for_app(LokSpec {
            kind: Deck::KIND,
            blanks: BLANKS,
            run: |worker, doc, work, words| run_on(worker, doc, work, words, None),
            export: export_doc,
        })
    })
}

/// The words sent; the file made absolute.
fn request(words: &[&str]) -> Result<Vec<String>, String> {
    Ok(match *words {
        ["docs"] => vec!["docs".into()],
        ["get", path] => vec!["get".into(), remote::absolute(path)?],
        ["replace", path, find, with] => vec!["replace".into(), remote::absolute(path)?, find.into(), with.into()],
        ["set", path, slide, box_name, text] => text::set_request(path, slide, box_name, text)?,
        ["save", path] => vec!["save".into(), remote::absolute(path)?],
        _ => return Err("unknown command".into()),
    })
}

/// Runs one ElyShow command directly against `worker` and `doc`.
pub(super) fn run_on(
    worker: &mut Worker,
    doc: &Doc,
    work: &Path,
    words: &[String],
    caret: Option<Rect>,
) -> Result<String, String> {
    let failed = |error: io::Error| error.to_string();
    match words.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["get", _] => {
            let copy = work.join("text.fodp");
            remote::slide_text(&remote::copy::<ely_office::Lok>(worker, doc, &copy, "fodp").map_err(failed)?).map_err(failed)
        }
        ["replace", _, find, with] => {
            if find.is_empty() || find.contains(['\n', '\r']) {
                return Err(text::FIND_BREAK.into());
            }
            let with = text::lines(with);
            replace_all(worker, doc, find, &with, caret).map(|()| String::new()).map_err(failed)
        }
        ["set", _, slide_num, box_name, content] => {
            let content = text::lines(content);
            let slides = ely_lok::show::slides(&worker.values(doc, ely_lok::show::SLIDES).map_err(failed)?).map_err(failed)?;
            let at = text::writable(&slides, slide_num, box_name)?.to_string();
            worker.run(doc, "slide.text", &[&at, box_name, &content]).map(|()| String::new()).map_err(failed)
        }
        ["notes.get", _, slide_num] => {
            let slides = ely_lok::show::slides(&worker.values(doc, ely_lok::show::SLIDES).map_err(failed)?).map_err(failed)?;
            text::slide_at(&slides, slide_num).map(|(_, found)| found.notes.clone())
        }
        ["notes.set", _, slide_num, content] => {
            let content = text::lines(content);
            let slides = ely_lok::show::slides(&worker.values(doc, ely_lok::show::SLIDES).map_err(failed)?).map_err(failed)?;
            let at = text::writable(&slides, slide_num, "notes")?.to_string();
            // The notes command holds only at a fresh read.
            let now = worker.now(doc).map_err(failed)?;
            worker.run(&now, "notes.set", &[&content, &at]).map(|()| String::new()).map_err(failed)
        }
        ["slide.list", _] => {
            let slides = ely_lok::show::slides(&worker.values(doc, ely_lok::show::SLIDES).map_err(failed)?).map_err(failed)?;
            Ok(slide::listed(&slides))
        }
        [verb, _, numbers @ ..] if verb.starts_with("slide.") => {
            let sub = &verb["slide.".len()..];
            let numbers: Vec<String> = numbers.iter().map(|s| (*s).to_owned()).collect();
            // Numbers are checked against the deck as it stands.
            let count = ely_lok::show::slides(&worker.values(doc, ely_lok::show::SLIDES).map_err(failed)?)
                .map_err(failed)?
                .len();
            let [verb, at, value] = slide::checked(sub, &numbers, count)?;
            // A move onto itself changes nothing.
            if verb == "move" && at == value {
                return Ok(String::new());
            }
            worker.run(doc, "slide.at", &[&verb, &at, &value]).map(|()| String::new()).map_err(failed)
        }
        ["image.insert", _, slide_num, url, width, image] => {
            let unread = image::READ.replace("{image}", image);
            let slides = ely_lok::show::slides(&worker.values(doc, ely_lok::show::SLIDES).map_err(failed)?).map_err(failed)?;
            let at = text::slide_at(&slides, slide_num)?.0.to_string();
            worker.run(doc, "slide.image", &[&at, url, width]).map(|()| String::new()).map_err(|error| {
                log::info!("show: another program's picture was not read: {error}");
                unread
            })
        }
        _ => Err("unknown command".into()),
    }
}

/// Exports `doc` to `target` by extension.
pub(super) fn export_doc(worker: &mut Worker, doc: &Doc, work: &Path, target: &Path) -> io::Result<()> {
    let format = ely_office::files::save_as_format(&Deck::KIND, target);
    remote::export_to(work, target, |copy| match format {
        Some(format) => doc.save_as(worker, &ely_lok::file_url(copy), format),
        None => crate::output::whole_pdf(worker, doc, &work.join("export.odp"), &ely_lok::file_url(copy)),
    })
}

impl Deck {
    /// Answers a request; the kernel works off the window thread.
    pub fn answer_request(&mut self, ask: Ask, cx: &mut Context<Self>) {
        let Some((id, words, ask)) = self.asked(ask, cx) else {
            return;
        };
        let verb = words.first().map_or("", String::as_str);
        if words.len() == 3 && verb == "export" {
            return self.export_for(id, PathBuf::from(&words[2]), ask, cx);
        }
        let Some(work_dir) = self.tab(id).map(|tab| tab.work.clone()) else {
            return ask.answer(Err(format!("tab {id} closed")));
        };
        // A box being typed in: where its caret shows.
        let caret = self.tab(id).map(|tab| tab.view.read(cx)).filter(|view| view.caret()).and_then(|view| view.cursor());
        let read = matches!(verb, "get" | "notes.get" | "slide.list");
        let work = move |worker: &mut Worker, doc: &Doc| Ok(run_on(worker, doc, &work_dir, &words, caret));
        if read {
            self.read_in(id, work, move |_, done, _, _| ask.answer(done.map_err(|e| e.to_string()).and_then(|out| out)), cx);
        } else {
            self.write_in(id, work, move |_, done, _, _| ask.answer(done.map_err(|e| e.to_string()).and_then(|out| out)), cx);
        }
    }

    /// A copy at `target` by its extension; the tab stays.
    fn export_for(&mut self, id: u64, target: PathBuf, ask: Ask, cx: &mut Context<Self>) {
        if !self.settled(id, cx) {
            return self.when_settled(id, move |deck, _, cx| deck.export_for(id, target, ask, cx));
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

/// Impress narrows Replace All to marked objects; unmark, then restore.
pub(crate) fn replace_all(worker: &mut ely_lok::Worker, doc: &ely_lok::Doc, find: &str, with: &str, caret: Option<ely_lok::Rect>) -> std::io::Result<()> {
    let read = |worker: &mut ely_lok::Worker, doc: &ely_lok::Doc| {
        ely_lok::show::objects(&worker.values(doc, ely_lok::show::OBJECTS)?)
    };
    let shown = read(worker, doc)?;
    let editing = shown.selection.as_ref().is_some_and(|selection| selection.editing);
    let before = shown.objects;
    let marked: Vec<String> =
        before.iter().enumerate().filter(|(_, object)| object.selected).map(|(at, _)| at.to_string()).collect();
    // Marks inside a group have no index to restore.
    if shown.selection.as_ref().map_or(0, |selection| selection.count) != marked.len() {
        return Err(std::io::Error::other("an object inside a group is selected in ElyShow; leave the group first"));
    }
    if !marked.is_empty() {
        worker.run(doc, "object.deselect", &["false"])?;
    }
    let replaced = worker.run(doc, "text.replace", &[find, "false", "3", "0", "0", "1", with, "true"]);
    if !marked.is_empty() {
        let now = worker.now(doc)?;
        let same = |a: &[ely_lok::show::Object], b: &[ely_lok::show::Object]| {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (&a.kind, &a.placeholder) == (&b.kind, &b.placeholder))
        };
        if !same(&before, &read(worker, &now)?.objects) {
            return Err(std::io::Error::other("the slide's objects changed; the selection was not restored"));
        }
        let picks: Vec<[&str; 2]> =
            marked.iter().enumerate().map(|(n, at)| [at.as_str(), if n > 0 { "true" } else { "false" }]).collect();
        let commands: Vec<(&str, &[&str])> = picks.iter().map(|values| ("object.select", values.as_slice())).collect();
        worker.run_all(&now, &commands)?;
        // Unmarking ended the edit; a click reopens it.
        match (caret, marked.as_slice()) {
            // The view's caret may outlive an Escape.
            (Some((x, y, width, height)), [_]) if editing => {
                log::info!("show: the text edit a replace ended opens again at its caret");
                for kind in [0, 1] {
                    let at = ely_lok::Mouse { kind, x: x + width / 2, y: y + height / 2, count: 1, buttons: 1, modifiers: 0 };
                    worker.post_mouse(&now, at)?;
                }
            }
            // Just entered: its caret, not yet told, is the end.
            (None, [at]) if editing => {
                log::info!("show: the text edit a replace ended opens again at its end");
                let marked = worker.now(doc)?;
                worker.run(&marked, "object.edit", &[at.as_str(), "false", "true"])?;
            }
            _ => {}
        }
    }
    replaced.map_err(|error| std::io::Error::other(format!("nothing replaced: {error}")))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_words_carry_the_file_made_absolute() {
        let sent = super::request(&["replace", "a.pptx", "cat", "dog"]).expect("a request");
        assert_eq!((sent[0].as_str(), sent[2].as_str(), sent[3].as_str()), ("replace", "cat", "dog"));
        assert!(std::path::Path::new(&sent[1]).is_absolute(), "{sent:?}");
        assert!(super::request(&["replace", "a.pptx", "cat"]).is_err(), "too few words");
        assert!(super::request(&["set", "a.pptx"]).is_err(), "too few words");
        assert!(super::request(&["cut", "a.pptx"]).is_err(), "no such verb");
    }

    #[test]
    fn headless_show_creates_adds_slide_sets_notes_and_reopens() {
        use ely_office::{
            Host as _,
            headless::{Handler as _, LokHost, LokSpec, Scratch, dispatch},
        };

        let Some(_install) = ely_lok::test_install() else {
            return eprintln!("SKIP: no pinned LOK build");
        };
        ely_platform::test_root();
        let dir = Scratch::new().expect("scratch");
        let file = dir.path().join("deck.pptx").display().to_string();
        let mut host = LokHost::with_profile(
            LokSpec {
                kind: crate::deck::Deck::KIND,
                blanks: super::BLANKS,
                run: |worker, doc, work, words| super::run_on(worker, doc, work, words, None),
                export: super::export_doc,
            },
            dir.path().join("profile"),
        );
        let add = super::slide::request(&["add", &file, "--layout", "title-content"]).expect("add");
        let batch = serde_json::json!([
            ["new", &file],
            add,
            ["set", &file, "2", "title", "Headless Slide"],
            ["notes.set", &file, "2", "Speaker note"],
            ["notes.get", &file, "2"],
            ["slide.list", &file],
            ["save", &file],
            ["close", &file]
        ])
        .to_string();
        let (out, _) = dispatch(&mut host, &["batch".into(), batch]);
        let results: Vec<String> = serde_json::from_str(&out.expect("batch")).expect("json");
        assert_eq!(results[4], "Speaker note");
        assert!(results[5].contains("Headless Slide"), "slides: {}", results[5]);
        assert!(dispatch(&mut host, &["open".into(), file.clone()]).0.is_ok());
        let notes = dispatch(&mut host, &["notes.get".into(), file, "2".into()]).0.expect("notes");
        assert_eq!(notes, "Speaker note");
        host.shutdown();
    }
}
