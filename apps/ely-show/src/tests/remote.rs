//! Another program reads, replaces and saves the slides' text.

use std::cell::RefCell;

use ely_office::prelude::*;
use gpui::{Entity, TestAppContext};

use super::{quiet, settle, update};
use crate::deck::Deck;

pub(super) const DECK: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0" xmlns:officeooo="http://openoffice.org/2009/office" xmlns:dc="http://purl.org/dc/elements/1.1/" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.presentation">
 <office:body><office:presentation>
  <draw:page draw:name="One"><draw:frame svg:x="2cm" svg:y="2cm" svg:width="20cm" svg:height="3cm"><draw:text-box><text:p>cat Cat 世界 😀 cat</text:p></draw:text-box></draw:frame><presentation:notes><draw:frame svg:x="2cm" svg:y="12cm" svg:width="16cm" svg:height="8cm" presentation:class="notes"><draw:text-box><text:p>cat in the notes</text:p></draw:text-box></draw:frame></presentation:notes></draw:page>
  <draw:page draw:name="Two"><draw:frame svg:x="2cm" svg:y="2cm" svg:width="8cm" svg:height="2cm"><table:table><table:table-column/><table:table-row><table:table-cell><text:p>cat cell</text:p></table:table-cell></table:table-row></table:table></draw:frame><draw:g><draw:frame svg:x="2cm" svg:y="8cm" svg:width="8cm" svg:height="2cm"><draw:text-box><text:p>grouped cat</text:p></draw:text-box></draw:frame></draw:g><officeooo:annotation svg:x="1cm" svg:y="1cm" svg:width="1cm" svg:height="1cm"><dc:creator>Ely</dc:creator><text:p>cat in a comment</text:p></officeooo:annotation></draw:page>
 </office:presentation></office:body>
</office:document>"#;

/// The answer to `words`, once it comes.
pub(super) fn ask(
    cx: &mut TestAppContext,
    deck: &Entity<Deck>,
    words: &[&str],
) -> Result<String, String> {
    let (ask, answered) = ely_ui::Ask::for_tests(&serde_json::json!(words).to_string());
    update(cx, deck, |deck, cx| deck.answer_request(ask, cx));
    let answer = RefCell::new(None);
    settle(cx, |_| {
        let mut got = answer.borrow_mut();
        if got.is_none() {
            *got = answered.try_recv().ok();
        }
        got.is_some()
    });
    answer.into_inner().expect("answered")
}

/// Indices of the selected objects on the shown slide.
pub(super) fn marked(app: &gpui::App, deck: &Entity<Deck>) -> Vec<usize> {
    let objects = deck
        .read(app)
        .active_tab()
        .and_then(|tab| tab.extra.objects.as_ref());
    objects.map_or(Vec::new(), |found| {
        found
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.selected)
            .map(|(at, _)| at)
            .collect()
    })
}

pub(super) fn current(cx: &mut TestAppContext, deck: &Entity<Deck>) -> Option<usize> {
    cx.update(|app| {
        deck.read(app)
            .active_tab()
            .map(|tab| tab.extra.slides.current)
    })
}

/// Reads done and the revision read, of tab `id`.
fn reads(app: &gpui::App, deck: &Entity<Deck>, id: u64) -> (u64, Option<ely_lok::Doc>) {
    let tab = deck.read(app).tab(id).expect("the tab");
    (tab.extra.reads, tab.extra.read_at.clone())
}

#[test]
fn a_hidden_deck_edited_from_outside_reads_nothing_until_shown() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = super::deck(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let path = dir.path().join("deck.fodp");
    std::fs::write(&path, DECK).expect("writes the deck");
    update(&mut cx, &deck, |deck, cx| deck.open_file(path.clone(), cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 2)
    });
    quiet(&cx, &deck);
    let hidden = cx
        .update(|app| deck.read(app).core.active())
        .expect("a tab");
    update(&mut cx, &deck, |deck, cx| deck.new_blank(cx));
    settle(&cx, |app| deck.read(app).core.active() != Some(hidden));
    quiet(&cx, &deck);
    let before = cx.update(|app| reads(app, &deck, hidden));
    let view = |app: &gpui::App| {
        deck.read(app)
            .tab(hidden)
            .expect("the tab")
            .view
            .read(app)
            .read_at()
    };
    let seen = cx.update(|app| view(app));
    let file = path.display().to_string();
    for (find, with) in [("cat", "dog"), ("dog", "cow")] {
        assert_eq!(
            ask(&mut cx, &deck, &["replace", &file, find, with]),
            Ok(String::new())
        );
    }
    // The hidden view takes the kernel's report first.
    settle(&cx, |app| view(app).newer_than(&seen));
    cx.run_until_parked();
    // A hundred hidden decks rereading would hold the engine.
    assert_eq!(
        cx.update(|app| reads(app, &deck, hidden)),
        before,
        "a hidden deck reads nothing"
    );
    assert!(ask(&mut cx, &deck, &["save", &file]).is_ok(), "saved");
    let on_disk = std::fs::read_to_string(&path).expect("reads the saved deck");
    let after = "cow Cat 世界 😀 cow\x0ccow cell\ngrouped cow";
    assert_eq!(
        ely_office::remote::slide_text(on_disk.as_bytes())
            .ok()
            .as_deref(),
        Some(after),
        "both edits saved"
    );
    update(&mut cx, &deck, |deck, cx| {
        deck.core.set_active(Some(hidden));
        cx.notify();
    });
    // Shown, it reads the state the edits left.
    settle(&cx, |app| {
        let (done, at) = reads(app, &deck, hidden);
        let seen = deck
            .read(app)
            .tab(hidden)
            .expect("the tab")
            .view
            .read(app)
            .read_at();
        done > before.0 && at.is_some_and(|at| !seen.newer_than(&at))
    });
}

#[test]
fn slide_text_reads_replaces_and_saves_leaving_notes_and_the_slide() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = super::deck(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let path = dir.path().join("deck.fodp");
    std::fs::write(&path, DECK).expect("writes the deck");
    update(&mut cx, &deck, |deck, cx| deck.open_file(path.clone(), cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 2)
    });
    quiet(&cx, &deck);
    let file = path.display().to_string();
    let listed: Vec<String> =
        serde_json::from_str(&ask(&mut cx, &deck, &["docs"]).expect("docs")).expect("a JSON list");
    let canonical: Vec<_> = listed
        .iter()
        .map(|file| std::fs::canonicalize(file).ok())
        .collect();
    assert_eq!(canonical, [std::fs::canonicalize(&path).ok()], "{listed:?}");
    assert_eq!(
        ask(&mut cx, &deck, &["get", &file]),
        Ok("cat Cat 世界 😀 cat\x0ccat cell\ngrouped cat".into())
    );
    update(&mut cx, &deck, |deck, cx| deck.go_to_finding(1, cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.current == 1)
    });
    // A selected table: matches elsewhere still change.
    update(&mut cx, &deck, |deck, cx| {
        deck.select_objects(&["0".into()], cx)
    });
    settle(&cx, |app| marked(app, &deck) == vec![0]);
    settle(&cx, |app| super::counts(app, &deck) == (2, 2));
    let picture = |app: &gpui::App| {
        let extra = &deck.read(app).active_tab().expect("a tab").extra;
        let first = &extra.slides.list[0].name;
        extra.thumbs.get(first).map(|picture| picture.id)
    };
    let before = cx.update(|app| picture(app));
    assert_eq!(
        ask(&mut cx, &deck, &["replace", &file, "cat", "dog"]),
        Ok(String::new())
    );
    settle(&cx, |app| picture(app) != before);
    let after = "dog Cat 世界 😀 dog\x0cdog cell\ngrouped dog";
    assert_eq!(ask(&mut cx, &deck, &["get", &file]), Ok(after.into()));
    quiet(&cx, &deck);
    assert_eq!(current(&mut cx, &deck), Some(1), "the user's slide stays");
    update(&mut cx, &deck, |deck, cx| {
        deck.force_reread(deck.core.active().expect("a tab"), cx)
    });
    quiet(&cx, &deck);
    assert_eq!(
        cx.update(|app| marked(app, &deck)),
        vec![0],
        "the selection stays"
    );
    cx.update(|app| {
        let tab = deck.read(app).active_tab().expect("a tab");
        assert!(tab.dirty(app), "a read leaves the edit unsaved");
        assert_eq!(
            tab.session.path().map(std::path::PathBuf::from),
            Some(path.clone()),
            "a read keeps the file"
        );
    });
    // One undo takes back every changed box (patch 0262).
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("edit.undo", &[], cx)
    });
    quiet(&cx, &deck);
    assert_eq!(
        ask(&mut cx, &deck, &["get", &file]),
        Ok("cat Cat 世界 😀 cat\x0ccat cell\ngrouped cat".into())
    );
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("edit.redo", &[], cx)
    });
    quiet(&cx, &deck);
    assert_eq!(ask(&mut cx, &deck, &["get", &file]), Ok(after.into()));
    let missing = ask(&mut cx, &deck, &["replace", &file, "zebra", "x"]);
    assert!(
        missing
            .as_ref()
            .is_err_and(|why| why.starts_with("nothing replaced")),
        "{missing:?}"
    );
    assert!(
        ask(&mut cx, &deck, &["replace", &file, "a\nb", "x"]).is_err(),
        "a break in FIND"
    );
    let other = dir.path().join("other.odp");
    std::fs::write(&other, b"x").expect("a stray file");
    assert!(
        ask(&mut cx, &deck, &["get", &other.display().to_string()]).is_err(),
        "a file not open"
    );
    let saved: String =
        serde_json::from_str(&ask(&mut cx, &deck, &["save", &file]).expect("saved"))
            .expect("a JSON path");
    assert_eq!(
        std::fs::canonicalize(&saved).ok(),
        std::fs::canonicalize(&path).ok()
    );
    let on_disk = std::fs::read_to_string(&path).expect("reads the saved deck");
    assert_eq!(
        ely_office::remote::slide_text(on_disk.as_bytes())
            .ok()
            .as_deref(),
        Some(after),
        "on disk at the answer"
    );
    assert!(on_disk.contains("cat in the notes"), "notes untouched");
    assert!(on_disk.contains("cat in a comment"), "comments untouched");
    assert_eq!(
        ask(&mut cx, &deck, &["replace", &file, " ", "\t"]),
        Ok(String::new())
    );
    assert_eq!(
        ask(&mut cx, &deck, &["get", &file]),
        Ok(after.replace(' ', "\t"))
    );
    // A shape picked inside the entered group (F3): refused, unchanged.
    let id = cx
        .update(|app| deck.read(app).core.active())
        .expect("a tab");
    // Picks by number need a read after the replaces.
    update(&mut cx, &deck, |deck, cx| deck.force_reread(id, cx));
    quiet(&cx, &deck);
    update(&mut cx, &deck, |deck, cx| {
        deck.select_objects(&["1".into()], cx)
    });
    settle(&cx, |app| marked(app, &deck) == vec![1]);
    update(&mut cx, &deck, |deck, cx| {
        deck.read_in(
            id,
            |worker, doc| worker.post_key(doc, 0, 770),
            |_, _, _, _| {},
            cx,
        )
    });
    update(&mut cx, &deck, |deck, cx| deck.force_reread(id, cx));
    quiet(&cx, &deck);
    let refused = ask(&mut cx, &deck, &["replace", &file, "dog", "cat"]);
    assert!(
        refused
            .as_ref()
            .is_err_and(|why| why.contains("inside a group")),
        "{refused:?}"
    );
    assert_eq!(
        ask(&mut cx, &deck, &["get", &file]),
        Ok(after.replace(' ', "\t")),
        "nothing replaced"
    );
}

#[test]
fn refusals_moves_in_place_and_the_master_view_leave_a_saved_deck_saved() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = super::deck(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let path = dir.path().join("deck.fodp");
    std::fs::write(&path, DECK).expect("writes the deck");
    update(&mut cx, &deck, |deck, cx| deck.open_file(path.clone(), cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 2)
    });
    quiet(&cx, &deck);
    let dirty = |cx: &mut TestAppContext| {
        cx.update(|app| deck.read(app).active_tab().expect("a tab").dirty(app))
    };
    assert!(!dirty(&mut cx), "the file opens saved");
    let file = path.display().to_string();
    let missing = ask(&mut cx, &deck, &["replace", &file, "zebra", "x"]);
    assert!(
        missing
            .as_ref()
            .is_err_and(|why| why.starts_with("nothing replaced")),
        "{missing:?}"
    );
    assert_eq!(
        ask(&mut cx, &deck, &["slide.move", &file, "2", "2"]),
        Ok(String::new()),
        "onto itself"
    );
    quiet(&cx, &deck);
    for _ in 0..2 {
        update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
        quiet(&cx, &deck);
    }
    assert!(!dirty(&mut cx), "none marked the deck as edited");
}

/// Types `text` into the shown deck as the window does.
fn typed(cx: &mut TestAppContext, deck: &Entity<Deck>, text: &str) {
    cx.update(|app| {
        let deck = deck.read(app);
        let doc = deck.active_tab().expect("a tab").doc.clone();
        let mut worker = deck.core.worker.lock().expect("the worker lock");
        worker.post_text(&doc, false, text).expect("types");
        worker.post_text(&doc, true, "").expect("commits");
    });
}

#[test]
fn typing_in_a_box_goes_on_after_another_program_replaces() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = super::deck(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let path = dir.path().join("deck.fodp");
    std::fs::write(&path, DECK).expect("writes the deck");
    update(&mut cx, &deck, |deck, cx| deck.open_file(path.clone(), cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 2)
    });
    quiet(&cx, &deck);
    let caret = |app: &gpui::App| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).caret())
    };
    // A key opens the picked box; Ctrl+Home leaves its end.
    cx.update(|app| {
        let deck = deck.read(app);
        let doc = deck.active_tab().expect("a tab").doc.clone();
        let mut worker = deck.core.worker.lock().expect("the worker lock");
        for kind in [0, 1] {
            worker
                .post_mouse(
                    &doc,
                    ely_lok::Mouse {
                        kind,
                        x: 11000,
                        y: 1500,
                        count: 1,
                        buttons: 1,
                        modifiers: 0,
                    },
                )
                .expect("clicks");
        }
        worker.post_key(&doc, 'a' as u32, 0).expect("types");
        worker
            .post_key(&doc, 0, 0x2000 | 1028)
            .expect("to the start");
    });
    settle(&cx, caret);
    typed(&mut cx, &deck, "b");
    quiet(&cx, &deck);
    let file = path.display().to_string();
    // A match on the other slide, then before the caret.
    for (find, with, key, text) in [("cell", "CELL", "c", "bccat"), ("Cat", "Lion", "d", "d")] {
        assert_eq!(
            ask(&mut cx, &deck, &["replace", &file, find, with]),
            Ok(String::new())
        );
        quiet(&cx, &deck);
        typed(&mut cx, &deck, key);
        quiet(&cx, &deck);
        let read = ask(&mut cx, &deck, &["get", &file]).expect("the text");
        let first = read.split('\x0c').next().expect("a slide");
        assert!(
            first.contains(text) && read.contains(with),
            "after {find}: {read:?}"
        );
        assert!(
            cx.update(|app| caret(app)),
            "after {find}: the box is no longer typed in"
        );
    }
    assert_eq!(current(&mut cx, &deck), Some(0), "the user's slide stays");
}

#[test]
fn a_replace_before_the_caret_is_told_leaves_the_box_typed_in() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = super::deck(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let path = dir.path().join("deck.fodp");
    std::fs::write(&path, DECK).expect("writes the deck");
    update(&mut cx, &deck, |deck, cx| deck.open_file(path.clone(), cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 2)
    });
    quiet(&cx, &deck);
    cx.update(|app| {
        let deck = deck.read(app);
        let doc = deck.active_tab().expect("a tab").doc.clone();
        let mut worker = deck.core.worker.lock().expect("the worker lock");
        for kind in [0, 1] {
            worker
                .post_mouse(
                    &doc,
                    ely_lok::Mouse {
                        kind,
                        x: 11000,
                        y: 1500,
                        count: 1,
                        buttons: 1,
                        modifiers: 0,
                    },
                )
                .expect("clicks");
        }
        worker.post_key(&doc, 'a' as u32, 0).expect("types");
        let editing = |worker: &mut ely_lok::Worker| {
            let objects = ely_lok::show::objects(
                &worker
                    .values(&doc, ely_lok::show::OBJECTS)
                    .expect("the objects"),
            )
            .expect("parses");
            objects.selection.is_some_and(|selection| selection.editing)
        };
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !editing(&mut worker) {
            assert!(
                std::time::Instant::now() < until,
                "the box never entered text edit"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        // The caret is told after the next paint.
        crate::remote::replace_all(&mut worker, &doc, "cell", "CELL", None)
            .expect("runs")
            .expect("replaces");
    });
    quiet(&cx, &deck);
    typed(&mut cx, &deck, "z");
    quiet(&cx, &deck);
    let read = ask(&mut cx, &deck, &["get", &path.display().to_string()]).expect("the text");
    let first = read.split('\x0c').next().expect("a slide");
    assert!(
        first.contains('z') && read.contains("CELL"),
        "the key after the replace is lost: {read:?}"
    );
}

#[test]
fn a_replace_after_escape_leaves_the_edit_closed_though_the_view_still_shows_a_caret() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = super::deck(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let path = dir.path().join("deck.fodp");
    std::fs::write(&path, DECK).expect("writes the deck");
    update(&mut cx, &deck, |deck, cx| deck.open_file(path.clone(), cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 2)
    });
    quiet(&cx, &deck);
    cx.update(|app| {
        let deck = deck.read(app);
        let doc = deck.active_tab().expect("a tab").doc.clone();
        let mut worker = deck.core.worker.lock().expect("the worker lock");
        for kind in [0, 1] {
            worker
                .post_mouse(
                    &doc,
                    ely_lok::Mouse {
                        kind,
                        x: 11000,
                        y: 1500,
                        count: 1,
                        buttons: 1,
                        modifiers: 0,
                    },
                )
                .expect("clicks");
        }
        worker.post_key(&doc, 'a' as u32, 0).expect("types");
    });
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .expect("a tab")
            .view
            .read(app)
            .caret()
    });
    cx.update(|app| {
        let deck = deck.read(app);
        let tab = deck.active_tab().expect("a tab");
        let caret = tab.view.read(app).cursor();
        let mut worker = deck.core.worker.lock().expect("the worker lock");
        let editing = |worker: &mut ely_lok::Worker| {
            let objects = ely_lok::show::objects(
                &worker
                    .values(&tab.doc, ely_lok::show::OBJECTS)
                    .expect("the objects"),
            )
            .expect("parses");
            objects.selection.is_some_and(|selection| selection.editing)
        };
        // Escape, before the view hears the caret hide.
        worker.post_key(&tab.doc, 0, 1281).expect("escapes");
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while editing(&mut worker) {
            assert!(
                std::time::Instant::now() < until,
                "Escape never ended the edit"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(
            caret.is_some() && tab.view.read(app).caret(),
            "the view still shows the caret"
        );
        crate::remote::replace_all(&mut worker, &tab.doc, "cell", "CELL", caret)
            .expect("runs")
            .expect("replaces");
        assert!(
            !editing(&mut worker),
            "the replace reopened the edit Escape closed"
        );
    });
}
