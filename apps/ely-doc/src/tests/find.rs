use ely_gpui_component::forms::TextInput;
use ely_office::{FindNext, FindPrevious, FindReplace, Finder, OpenReplace, prelude::*};
use gpui::{AppContext as _, Entity, TestAppContext};

use crate::docs::Docs;
mod found;
mod prefill;

use crate::tests::{blank, docs, settle, settled, text_of, type_into, with_window, written};

pub(crate) fn finder<R>(
    cx: &TestAppContext,
    docs: &Entity<Docs>,
    read: impl Fn(&Finder) -> R,
) -> R {
    cx.update(|app| {
        read(
            docs.read(app)
                .core
                .finder
                .as_ref()
                .expect("the finder is open"),
        )
    })
}

pub(crate) fn total(app: &gpui::App, docs: &Entity<Docs>) -> Option<usize> {
    docs.read(app)
        .core
        .finder
        .as_ref()
        .map(|finder| finder.all.len())
}

#[test]
fn find_counts_steps_replaces_and_counts_words() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = super::words::rooted(&mut cx, &docs);
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "cat Cat cat dog");
    settle(&cx, |app| {
        docs.read(app)
            .active_tab()
            .and_then(|tab| tab.extra.counts)
            .is_some_and(|counts| counts.words == 4)
    });
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_find(&FindReplace, window, cx)
    });
    let query = finder(&cx, &docs, |finder| finder.query.clone());
    cx.update(|app| query.update(app, |query, cx| query.set_text("cat", cx)));
    settle(&cx, |app| total(app, &docs) == Some(3));
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.core.finder.as_mut().expect("open").options.case = true;
            docs.count_matches(cx);
        })
    });
    settle(&cx, |app| total(app, &docs) == Some(2));
    cx.update(|app| docs.update(app, |docs, cx| docs.step(true, cx)));
    settle(&cx, |app| {
        docs.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.current == Some(0))
    });
    with_window(&mut cx, &docs, |docs, window, cx| {
        let finder = docs.core.finder.as_mut().expect("open");
        finder.replace = Some(cx.new(|cx| TextInput::new(window, cx)));
    });
    let with = finder(&cx, &docs, |finder| {
        finder.replace.clone().expect("a field")
    });
    cx.update(|app| with.update(app, |with, cx| with.set_text("cow", cx)));
    cx.update(|app| docs.update(app, |docs, cx| docs.replace(false, cx)));
    settle(&cx, |app| total(app, &docs) == Some(1));
    cx.update(|app| docs.update(app, |docs, cx| docs.replace(true, cx)));
    settle(&cx, |app| total(app, &docs) == Some(0));
    let one = cx.update(|app| {
        ely_ui::i18n::counted(app, "office.find.replaced", 1, &[("n", "1")]).to_string()
    });
    settle(&cx, |app| {
        root.read(app)
            .toasts(app)
            .iter()
            .any(|(text, _)| *text == one)
    });
    cx.update(|app| docs.update(app, |docs, cx| docs.replace(true, cx)));
    let none =
        cx.update(|app| ely_ui::i18n::text(app, "office.find.replaced_none", &[]).to_string());
    settle(&cx, |app| {
        root.read(app)
            .toasts(app)
            .iter()
            .any(|(text, _)| *text == none)
    });
    settled(&cx, &docs);
    let path = dir.path().join("found.odt");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    let text = text_of(&mut cx, &docs, &path);
    assert!(text.contains("cow Cat cow dog"), "the cased matches go");
}

#[test]
fn edits_mark_the_count_and_steps_scroll_to_far_matches() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let filler = "<text:p>filler</text:p>".repeat(100);
    let body = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text"><office:body><office:text><text:p>a b c</text:p>{filler}<text:p>needle</text:p></office:text></office:body></office:document>"#
    );
    let path = dir.path().join("long.fodt");
    std::fs::write(&path, body).expect("the file writes");
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.open_file(path.clone(), cx)
    });
    settle(&cx, |app| docs.read(app).core.tabs.len() == 1);
    settled(&cx, &docs);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_find(&FindReplace, window, cx)
    });
    let query = finder(&cx, &docs, |finder| finder.query.clone());
    cx.update(|app| query.update(app, |query, cx| query.set_text(" ", cx)));
    settle(&cx, |app| total(app, &docs) == Some(2));
    cx.update(|app| query.update(app, |query, cx| query.set_text("needle", cx)));
    settle(&cx, |app| total(app, &docs) == Some(1));
    cx.update(|app| docs.update(app, |docs, cx| docs.step(true, cx)));
    settle(&cx, |app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        tab.view.read(app).scroll().1 > 20_000
    });
    type_into(&mut cx, &docs, "needle needle");
    settle(&cx, |app| {
        docs.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.stale)
    });
    cx.update(|app| docs.update(app, |docs, cx| docs.step(true, cx)));
    settle(&cx, |app| {
        let finder = docs.read(app).core.finder.as_ref().expect("open");
        !finder.stale && finder.all.len() == 2
    });
}

#[test]
fn a_step_asked_during_a_count_waits_for_it() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "cat cat cat");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_find(&FindReplace, window, cx)
    });
    let query = finder(&cx, &docs, |finder| finder.query.clone());
    cx.update(|app| query.update(app, |query, cx| query.set_text("cat", cx)));
    cx.update(|app| docs.update(app, |docs, cx| docs.step(true, cx)));
    cx.update(|app| docs.update(app, |docs, cx| docs.step(true, cx)));
    assert_eq!(
        finder(&cx, &docs, |finder| finder.queued.len()),
        2,
        "both steps wait for the count"
    );
    settle(&cx, |app| {
        docs.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.all.len() == 3 && finder.current == Some(1))
    });
    cx.update(|app| query.update(app, |query, cx| query.set_text("ca", cx)));
    cx.update(|app| query.update(app, |query, cx| query.set_text("", cx)));
    settle(&cx, |app| {
        docs.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.pending.is_empty())
    });
    assert_eq!(
        finder(&cx, &docs, |finder| finder.all.len()),
        0,
        "a cleared query voids the count on its way"
    );
}

#[test]
fn a_search_leaves_a_saved_document_saved() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let body = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text"><office:body><office:text><text:p>cat dog cat</text:p></office:text></office:body></office:document>"#;
    let path = dir.path().join("saved.fodt");
    std::fs::write(&path, body).expect("the file writes");
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.open_file(path.clone(), cx)
    });
    settle(&cx, |app| docs.read(app).core.tabs.len() == 1);
    settled(&cx, &docs);
    let state = |app: &gpui::App| docs.read(app).active_tab().expect("a tab").state_key(app);
    assert_eq!(
        cx.update(|app| state(app)),
        "office.state.saved",
        "the file opens saved"
    );
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_find(&FindReplace, window, cx)
    });
    let query = finder(&cx, &docs, |finder| finder.query.clone());
    cx.update(|app| query.update(app, |query, cx| query.set_text("cat", cx)));
    settle(&cx, |app| total(app, &docs) == Some(2));
    cx.update(|app| docs.update(app, |docs, cx| docs.step(true, cx)));
    settle(&cx, |app| {
        docs.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.current == Some(0))
    });
    settled(&cx, &docs);
    assert_eq!(
        cx.update(|app| state(app)),
        "office.state.saved",
        "finding marked the file as edited"
    );
}

#[test]
fn replacing_one_far_down_keeps_the_view_there() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let filler = "<text:p>filler</text:p>".repeat(100);
    let body = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text"><office:body><office:text><text:p>cat</text:p>{filler}<text:p>cat</text:p>{filler}<text:p>cat</text:p></office:text></office:body></office:document>"#
    );
    let path = dir.path().join("far.fodt");
    std::fs::write(&path, body).expect("the file writes");
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.open_file(path.clone(), cx)
    });
    settle(&cx, |app| docs.read(app).core.tabs.len() == 1);
    settled(&cx, &docs);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_find(&FindReplace, window, cx)
    });
    let query = finder(&cx, &docs, |finder| finder.query.clone());
    cx.update(|app| query.update(app, |query, cx| query.set_text("cat", cx)));
    settle(&cx, |app| total(app, &docs) == Some(3));
    for at in [0, 1] {
        cx.update(|app| docs.update(app, |docs, cx| docs.step(true, cx)));
        settle(&cx, |app| {
            docs.read(app)
                .core
                .finder
                .as_ref()
                .is_some_and(|finder| finder.current == Some(at))
        });
    }
    let scroll = |app: &gpui::App| {
        docs.read(app)
            .active_tab()
            .expect("a tab")
            .view
            .read(app)
            .scroll()
            .1
    };
    let there = cx.update(|app| scroll(app));
    assert!(there > 20_000, "the second match is far down: {there}");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.core.finder.as_mut().expect("open").replace =
            Some(cx.new(|cx| TextInput::new(window, cx)));
    });
    let with = finder(&cx, &docs, |finder| {
        finder.replace.clone().expect("a field")
    });
    cx.update(|app| with.update(app, |with, cx| with.set_text("dog", cx)));
    cx.update(|app| docs.update(app, |docs, cx| docs.replace(false, cx)));
    settle(&cx, |app| total(app, &docs) == Some(2));
    settled(&cx, &docs);
    let after = cx.update(|app| scroll(app));
    // The recount must not pull the view to the top.
    assert!(after > there / 2, "the view went from {there} to {after}");
}

#[test]
fn a_refused_write_leaves_a_saved_document_saved() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let body = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text"><office:body><office:text><text:p>cat dog cat</text:p></office:text></office:body></office:document>"#;
    let path = dir.path().join("saved.fodt");
    std::fs::write(&path, body).expect("the file writes");
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.open_file(path.clone(), cx)
    });
    settle(&cx, |app| docs.read(app).core.tabs.len() == 1);
    settled(&cx, &docs);
    let state = |app: &gpui::App| docs.read(app).active_tab().expect("a tab").state_key(app);
    assert_eq!(
        cx.update(|app| state(app)),
        "office.state.saved",
        "the file opens saved"
    );
    let id = cx.update(|app| docs.read(app).core.tabs[0].id);
    // A selection moves the revision past the last modified report.
    let view = cx.update(|app| docs.read(app).core.tabs[0].view.clone());
    cx.update(|app| {
        view.update(app, |view, _| {
            view.run("edit.select_all", &[]).expect("queued")
        })
    });
    settled(&cx, &docs);
    let answers = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let (replaced, checked) = (answers.clone(), answers.clone());
    // A replace with no match: the kernel refuses it.
    let replace = |worker: &mut ely_lok::Worker, doc: &ely_lok::Doc| {
        worker.run(
            doc,
            "text.replace",
            &["bird", "false", "3", "0", "0", "1", "fish", "true"],
        )
    };
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.write_in(
            id,
            replace,
            std::io::Result::is_ok,
            move |_, done, _, _| replaced.lock().expect("the list").push(done.is_err()),
            cx,
        )
    });
    // A write whose own check finds nothing to do.
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.write_in(
            id,
            |_, _| Ok(false),
            ely_office::wrote_if,
            move |_, done, _, _| checked.lock().expect("the list").push(done.is_err()),
            cx,
        )
    });
    settle(&cx, |_| answers.lock().expect("the list").len() == 2);
    settled(&cx, &docs);
    assert_eq!(
        *answers.lock().expect("the list"),
        [true, false],
        "the replace failed, the check answered"
    );
    assert_eq!(
        cx.update(|app| state(app)),
        "office.state.saved",
        "neither marked the file as edited"
    );
}

#[test]
fn a_write_that_fails_after_a_change_counts_as_an_edit() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let body = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text"><office:body><office:text><text:p>cat dog cat</text:p></office:text></office:body></office:document>"#;
    let path = dir.path().join("saved.fodt");
    std::fs::write(&path, body).expect("the file writes");
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.open_file(path.clone(), cx)
    });
    settle(&cx, |app| docs.read(app).core.tabs.len() == 1);
    settled(&cx, &docs);
    let (id, view) = cx.update(|app| {
        (
            docs.read(app).core.tabs[0].id,
            docs.read(app).core.tabs[0].view.clone(),
        )
    });
    let before = cx.update(|app| view.read(app).edited());
    // The replace lands, then a later step fails.
    let write = |worker: &mut ely_lok::Worker, doc: &ely_lok::Doc| -> std::io::Result<()> {
        worker.run(
            doc,
            "text.replace",
            &["cat", "false", "3", "0", "0", "1", "cow", "true"],
        )?;
        Err(std::io::Error::other("a later step failed"))
    };
    let failed = std::sync::Arc::new(std::sync::Mutex::new(None));
    let seen = failed.clone();
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.write_in(
            id,
            write,
            ely_office::wrote,
            move |_, done, _, _| *seen.lock().expect("the slot") = Some(done.is_err()),
            cx,
        )
    });
    settle(&cx, |_| failed.lock().expect("the slot").is_some());
    settled(&cx, &docs);
    assert_eq!(
        *failed.lock().expect("the slot"),
        Some(true),
        "the app hears the failure"
    );
    assert_eq!(
        cx.update(|app| view.read(app).edited()),
        before + 1,
        "the change before it counts"
    );
}

#[test]
fn open_replace_prefills_selection_and_steps_with_f3() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "alpha");
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    cx.update(|app| {
        view.update(app, |view, _| {
            view.run("edit.select_all", &[]).expect("select all")
        })
    });
    settle(&cx, |app| !view.read(app).selection().is_empty());
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_replace(&OpenReplace, window, cx)
    });
    assert!(
        finder(&cx, &docs, |finder| finder.replace.is_some()),
        "replace field opens immediately"
    );
    settle(&cx, |app| {
        docs.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.query.read(app).text() == "alpha" && finder.all.len() == 1)
    });
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_find_next(&FindNext, window, cx)
    });
    settle(&cx, |app| {
        docs.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.current == Some(0))
    });
    let with = finder(&cx, &docs, |finder| {
        finder.replace.clone().expect("a replace field")
    });
    cx.update(|app| with.update(app, |field, cx| field.set_text("omega omega", cx)));
    cx.update(|app| docs.update(app, |docs, cx| docs.replace(false, cx)));
    settle(&cx, |app| total(app, &docs) == Some(0));
    let query = finder(&cx, &docs, |finder| finder.query.clone());
    cx.update(|app| query.update(app, |field, cx| field.set_text("omega", cx)));
    settle(&cx, |app| total(app, &docs) == Some(2));
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_find_next(&FindNext, window, cx)
    });
    settle(&cx, |app| {
        docs.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.current == Some(0))
    });
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_find_next(&FindNext, window, cx)
    });
    settle(&cx, |app| {
        docs.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.current == Some(1))
    });
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_find_previous(&FindPrevious, window, cx)
    });
    settle(&cx, |app| {
        docs.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.current == Some(0))
    });
    settled(&cx, &docs);
    let path = dir.path().join("replaced.odt");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    assert!(
        text_of(&mut cx, &docs, &path).contains("omega omega"),
        "the prefilled match is replaced"
    );
}

#[test]
fn a_prefill_leaves_the_keyboard_where_the_user_went() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = crate::props::bar_tests::typed(&mut cx, dir.path(), "alpha")
    else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    cx.update(|app| docs.update(app, |docs, cx| docs.run_active("edit.select_all", &[], cx)));
    settle(&cx, |app| !view.read(app).selection().is_empty());
    let filled = |app: &gpui::App| {
        let finder = docs.read(app).core.finder.as_ref();
        finder.is_some_and(|finder| finder.query.read(app).text() == "alpha")
    };
    for stays in [true, false] {
        shown.update(|window, app| {
            let page = view.read(app).focus_handle().clone();
            window.focus(&page, app);
        });
        if stays {
            shown.simulate_keystrokes(ely_office::REPLACE_KEYS);
        } else {
            // Keystrokes run until idle; the answer would come first.
            shown.update(|window, app| {
                docs.update(app, |docs, cx| docs.open_find(true, window, cx));
                let page = view.read(app).focus_handle().clone();
                window.focus(&page, app);
                assert!(!filled(app), "the words come later");
            });
        }
        settle(&cx, |app| filled(app));
        let (page, field) = shown.update(|window, app| {
            let finder = docs.read(app).core.finder.as_ref().expect("open");
            let field = finder.replace.as_ref().expect("a Replace field");
            (
                view.read(app).focus_handle().is_focused(window),
                gpui::Focusable::focus_handle(field, app).is_focused(window),
            )
        });
        assert_eq!((page, field), (!stays, stays));
        shown.update(|window, app| docs.update(app, |docs, cx| docs.close_find(window, cx)));
        settled(&cx, &docs);
        cx.update(|app| docs.update(app, |docs, cx| docs.run_active("edit.select_all", &[], cx)));
        settle(&cx, |app| !view.read(app).selection().is_empty());
    }
}
