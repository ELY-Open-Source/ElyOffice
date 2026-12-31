use gpui::{Entity, TestAppContext};

use super::ask::refuse;
use super::formula::written as formula_of;
use super::*;
use crate::tests::{blank, docs, settle, settled, text_of, type_into, with_window, written};

/// The open prompt's request and field.
fn asked(cx: &TestAppContext, docs: &Entity<Docs>) -> (Ask, Entity<TextInput>) {
    // Prompts open once their kernel read comes back.
    cx.run_until_parked();
    cx.update(|app| match &docs.read(app).dialog {
        Some(Dialog::Ask { ask, field, .. }) => (ask.clone(), field.clone()),
        _ => panic!("a prompt is open"),
    })
}

fn answer(cx: &mut TestAppContext, docs: &Entity<Docs>, text: &str) {
    let (ask, _) = asked(cx, docs);
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.answer(&ask, text, &crate::status::asked::front_of(docs, cx), cx)
        })
    });
    settled(cx, docs);
}

/// The open formula box: whether it edits, and its field.
fn boxed(cx: &TestAppContext, docs: &Entity<Docs>) -> (bool, Entity<TextInput>) {
    // The kernel answers from another process.
    settle(cx, |app| docs.read(app).dialog.is_some());
    cx.update(|app| match &docs.read(app).dialog {
        Some(Dialog::Formula { edits, field, .. }) => (*edits, field.clone()),
        _ => panic!("the formula box is open"),
    })
}

/// Picks the syntax, writes `text` and presses Enter.
fn write_formula(cx: &mut TestAppContext, docs: &Entity<Docs>, latex: bool, text: &str) {
    let (_, field) = boxed(cx, docs);
    with_window(cx, docs, |docs, _, cx| {
        let Some(Dialog::Formula { latex: picked, .. }) = &mut docs.dialog else {
            panic!("the formula box is open");
        };
        *picked = latex;
        field.update(cx, |field, cx| field.set_text(text, cx));
        let opened = (docs.dialog.as_ref())
            .and_then(Dialog::opened)
            .expect("it is asked");
        docs.send_formula(opened, cx);
    });
    settled(cx, docs);
}

fn graphic(app: &gpui::App, docs: &Entity<Docs>) -> bool {
    let tab = docs.read(app).active_tab().expect("a tab");
    tab.view.read(app).graphic().is_some()
}

#[test]
fn references_go_in_through_their_dialogs() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Start");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_reference(&InsertReference, window, cx)
    });
    cx.run_until_parked();
    assert!(
        cx.update(|app| docs.read(app).dialog.is_none()),
        "no bookmark, no cross-reference dialog"
    );
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_bookmark(&InsertBookmark, window, cx)
    });
    answer(&mut cx, &docs, "Here");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_bookmark(&InsertBookmark, window, cx)
    });
    let (ask, _) = asked(&cx, &docs);
    assert!(
        matches!(&ask, Ask::Bookmark(taken) if taken == &["Here"]),
        "the prompt knows the taken names"
    );
    // Notified like the app's close, so no later read lapses.
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.dialog = None;
            cx.notify();
        })
    });
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_reference(&InsertReference, window, cx)
    });
    // The bookmarks are read off the main thread first.
    settle(&cx, |app| {
        matches!(docs.read(app).dialog, Some(Dialog::Reference { .. }))
    });
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.insert_reference(&crate::status::asked::front_of(docs, cx), cx)
        })
    });
    // The reference moves the caret; a link waits for it.
    settle(&cx, |app| {
        let view = docs.read(app).active_tab().expect("a tab").view.read(app);
        view.settled() && view.reported(view.sent())
    });
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_link(&InsertLink, window, cx)
    });
    // It opens once the selection is read.
    settle(&cx, |app| {
        matches!(docs.read(app).dialog, Some(Dialog::Link { .. }))
    });
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            let Some(Dialog::Link { url, .. }) = &docs.dialog else {
                panic!("the link dialog is open");
            };
            url.update(cx, |url, cx| url.set_text("https://example.org/", cx));
            docs.insert_link(cx);
        })
    });
    settled(&cx, &docs);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_footnote(&InsertFootnote, window, cx);
    });
    type_into(&mut cx, &docs, "Foot");
    cx.update(|app| {
        let view = docs.read(app).active_tab().expect("a tab").view.clone();
        view.update(app, |view, cx| view.reveal((1500, 1500, 0, 0), cx));
    });
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_contents(&InsertContents, window, cx);
        docs.on_update(&UpdateContents, window, cx);
    });
    settled(&cx, &docs);
    let path = dir.path().join("refs.odt");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    let text = text_of(&mut cx, &docs, &path);
    for mark in [
        "<text:bookmark text:name=\"Here\"",
        "<text:bookmark-ref ",
        "xlink:href=\"https://example.org/\"",
        ">https://example.org/<",
        "<text:note ",
        "Foot",
        "<text:table-of-content ",
    ] {
        assert!(text.contains(mark), "{mark} lands");
    }
}

#[test]
fn formulas_edit_in_place_and_take_captions() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Ratio");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_caption(&InsertCaption, window, cx)
    });
    assert!(
        cx.update(|app| docs.read(app).dialog.is_none()),
        "nothing to caption"
    );
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_formula(&InsertFormula, window, cx)
    });
    assert!(!boxed(&cx, &docs).0, "a new one");
    write_formula(&mut cx, &docs, false, "a over b");
    settle(&cx, |app| graphic(app, &docs));
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_formula(&InsertFormula, window, cx)
    });
    let (edits, field) = boxed(&cx, &docs);
    assert!(edits, "the formula edits");
    assert_eq!(
        cx.update(|app| field.read(app).text().to_string()),
        "a over b"
    );
    write_formula(&mut cx, &docs, false, "c over d");
    settle(&cx, |app| graphic(app, &docs));
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_caption(&InsertCaption, window, cx)
    });
    assert!(matches!(asked(&cx, &docs).0, Ask::Caption("Figure")));
    answer(&mut cx, &docs, "ratio");
    settled(&cx, &docs);
    let path = dir.path().join("formula.odt");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    let text = text_of(&mut cx, &docs, &path);
    assert_eq!(text.matches("<draw:object").count(), 1, "the edit replaces");
    for mark in ["c over d", ": ratio", "text:sequence"] {
        assert!(text.contains(mark), "{mark} lands");
    }
}

#[test]
fn a_formula_not_laid_out_takes_a_caption() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Ratio");
    with_window(&mut cx, &docs, |docs, window, cx| {
        let view = docs.active_tab().expect("a tab").view.clone();
        let batch = ely_lok::Events {
            object: true,
            formula: true,
            ..Default::default()
        };
        view.update(cx, |view, cx| view.told(batch, cx));
        assert!(view.read(cx).graphic().is_none(), "it has no place");
        docs.on_caption(&InsertCaption, window, cx)
    });
    assert!(matches!(asked(&cx, &docs).0, Ask::Caption("Figure")));
}

/// The view alone, laid out in a window.
struct Page(Entity<ely_lok::LokView>);

impl gpui::Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
        div().size_full().child(self.0.clone())
    }
}

#[test]
fn a_double_clicked_formula_opens_its_editor() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Ratio");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_formula(&InsertFormula, window, cx)
    });
    write_formula(&mut cx, &docs, false, "a over b");
    settle(&cx, |app| graphic(app, &docs));
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    let window = cx.add_window(|_, _| Page(view.clone()));
    let mut shown = gpui::VisualTestContext::from_window(window.into(), &cx);
    shown.run_until_parked();
    let at = shown.update(|_, app| {
        let view = view.read(app);
        let (x, y, w, h) = view.graphic().expect("selected");
        view.place((x + w / 2, y + h / 2)) + view.origin()
    });
    for click_count in [1, 2] {
        shown.simulate_event(gpui::MouseDownEvent {
            position: at,
            button: gpui::MouseButton::Left,
            click_count,
            ..Default::default()
        });
        shown.simulate_event(gpui::MouseUpEvent {
            position: at,
            button: gpui::MouseButton::Left,
            click_count,
            ..Default::default()
        });
        settle(&cx, |app| view.read(app).settled());
    }
    settle(&cx, |app| docs.read(app).dialog.is_some());
    let (edits, field) = boxed(&cx, &docs);
    assert!(edits, "it edits the formula");
    let text = cx.update(|app| field.read(app).text().to_string());
    assert_eq!(text, "a over b");
}

#[test]
fn prompts_refuse_empty_and_taken_answers() {
    let taken = Ask::Bookmark(vec!["Here".into()]);
    assert_eq!(refuse(&taken, "Here"), Err("doc.bookmark.taken"));
    assert_eq!(refuse(&taken, ""), Err("doc.bookmark.empty"));
    assert_eq!(refuse(&taken, "There"), Ok(()));
    assert_eq!(
        refuse(&Ask::Caption("Figure"), ""),
        Err("doc.caption.empty")
    );
    assert_eq!(refuse(&Ask::Comment, "Note"), Ok(()));
}

#[test]
fn a_long_formula_prefills_whole() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Long");
    let long = format!("{}1", "x + ".repeat(300));
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_formula(&InsertFormula, window, cx)
    });
    write_formula(&mut cx, &docs, false, &long);
    settle(&cx, |app| graphic(app, &docs));
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_formula(&InsertFormula, window, cx)
    });
    let (_, field) = boxed(&cx, &docs);
    assert_eq!(cx.update(|app| field.read(app).text().to_string()), long);
}

/// #271: LaTeX goes in, and shows again as StarMath.
#[test]
fn latex_goes_in_as_a_formula() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Ratio");
    let open = |cx: &mut TestAppContext| {
        with_window(cx, &docs, |docs, window, cx| {
            docs.on_formula(&InsertFormula, window, cx)
        });
        boxed(cx, &docs)
    };
    assert!(!open(&mut cx).0, "a new one");
    write_formula(&mut cx, &docs, true, r"\foo{a}");
    let (_, field) = boxed(&cx, &docs);
    let text = |cx: &mut TestAppContext, field: &Entity<TextInput>| {
        cx.update(|app| field.read(app).text().to_string())
    };
    assert_eq!(text(&mut cx, &field), r"\foo{a}", "a refusal keeps the box");
    write_formula(&mut cx, &docs, true, r"\frac{a}{b}");
    settle(&cx, |app| graphic(app, &docs));
    let (edits, field) = open(&mut cx);
    assert!(edits, "the formula edits");
    assert_eq!(text(&mut cx, &field), "{{a} over {b}}");
    cx.update(|app| {
        let picked = match &docs.read(app).dialog {
            Some(Dialog::Formula { latex, .. }) => *latex,
            _ => panic!("the formula box is open"),
        };
        assert!(!picked, "what it shows is StarMath");
    });
}

#[test]
fn a_formula_too_deep_to_lay_out_comes_back_in_its_box() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Deep");
    let open = |cx: &mut TestAppContext| {
        with_window(cx, &docs, |docs, window, cx| {
            docs.on_formula(&InsertFormula, window, cx)
        });
        boxed(cx, &docs)
    };
    let refused = |cx: &mut TestAppContext| {
        settle(cx, |app| docs.read(app).dialog.is_some());
        cx.update(|app| match &docs.read(app).dialog {
            Some(Dialog::Formula { refused, field, .. }) => {
                (refused.clone(), field.read(app).text().to_string())
            }
            _ => panic!("the formula box is open"),
        })
    };
    let deep = format!("{}a{}", "{".repeat(800), "}".repeat(800));
    open(&mut cx);
    write_formula(&mut cx, &docs, false, &deep);
    let (said, text) = refused(&mut cx);
    assert_eq!(said, Some((false, deep.clone())), "the box says so");
    assert_eq!(text, deep, "nothing typed is lost");
    // The same box takes one that fits.
    write_formula(&mut cx, &docs, false, "a over b");
    settle(&cx, |app| graphic(app, &docs));
    // Refused over a selected formula, that formula stays.
    assert!(open(&mut cx).0, "the formula edits");
    write_formula(&mut cx, &docs, false, &deep);
    assert_eq!(refused(&mut cx).1, deep);
    // As a closed box does; unsaid, it voids the next.
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.dialog = None;
        cx.notify();
    });
    let (edits, field) = open(&mut cx);
    assert!(edits, "still selected");
    let kept = cx.update(|app| field.read(app).text().to_string());
    assert_eq!(kept, "a over b", "and unchanged");
}

#[test]
fn a_refused_formula_opens_no_box_once_the_user_moved_on() {
    for leaves in [false, true] {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some(docs) = docs(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let root = crate::tests::words::rooted(&mut cx, &docs);
        let other = blank(&mut cx, &docs);
        let id = blank(&mut cx, &docs);
        type_into(&mut cx, &docs, "Deep");
        with_window(&mut cx, &docs, |docs, window, cx| {
            docs.on_formula(&InsertFormula, window, cx)
        });
        let (_, field) = boxed(&cx, &docs);
        // All before the kernel's answer can land.
        with_window(&mut cx, &docs, |docs, window, cx| {
            let deep = format!("{}a{}", "{".repeat(800), "}".repeat(800));
            field.update(cx, |field, cx| field.set_text(deep, cx));
            let opened = (docs.dialog.as_ref())
                .and_then(Dialog::opened)
                .expect("it is asked");
            docs.send_formula(opened, cx);
            if leaves {
                docs.core.set_active(Some(other));
                docs.core.set_active(Some(id));
            } else {
                docs.on_close_tab(&ely_ui::commands::CloseTab, window, cx);
                assert!(docs.core.dialog.is_some(), "the save prompt is up");
            }
        });
        let said = cx.update(|app| ely_ui::i18n::text(app, "doc.formula.refused", &[]).to_string());
        settle(&cx, |app| {
            (root.read(app).toasts(app).iter()).any(|(text, _)| *text == said)
        });
        cx.update(|app| {
            let docs = docs.read(app);
            assert!(docs.dialog.is_none(), "leaves {leaves}: no box");
            assert_eq!(docs.core.dialog.is_some(), !leaves, "the prompt stays");
        });
    }
}

#[test]
fn a_formula_box_says_what_it_cannot_take() {
    let key = |latex, text| formula_of(latex, text).map_err(|(key, _)| key);
    assert_eq!(key(false, " a over b "), Ok("a over b".into()));
    assert_eq!(key(false, " "), Err("doc.formula.empty"));
    assert_eq!(key(true, ""), Err("doc.formula.latex_empty"));
    assert_eq!(key(true, r"\!"), Err("doc.formula.latex_empty"));
    let told = |text| formula_of(true, text).expect_err(text);
    for (text, key, argument) in [
        (r"\foo", "doc.formula.latex_command", ("name", r"\foo")),
        (
            r"\begin{align}a\end{align}",
            "doc.formula.latex_environment",
            ("name", "align"),
        ),
        (r#"\text{"}"#, "doc.formula.latex_sign", ("sign", "\"")),
        ("a}", "doc.formula.latex_invalid", ("at", "2")),
        ("  a}", "doc.formula.latex_invalid", ("at", "4")),
    ] {
        assert_eq!(told(text), (key, Some((argument.0, argument.1.into()))));
    }
}

#[test]
fn a_late_dialog_read_never_replaces_a_newer_dialog() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    // The later ask wins: the link, not the bookmarks.
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_bookmark(&InsertBookmark, window, cx);
        docs.on_link(&InsertLink, window, cx);
    });
    settle(&cx, |app| {
        matches!(docs.read(app).dialog, Some(Dialog::Link { .. }))
    });
    cx.run_until_parked();
    assert!(
        cx.update(|app| matches!(docs.read(app).dialog, Some(Dialog::Link { .. }))),
        "the link dialog stays"
    );
    // Closed: the lapsed bookmark ask stays lapsed.
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.dialog = None;
            cx.notify();
        })
    });
    cx.run_until_parked();
    assert!(
        cx.update(|app| docs.read(app).dialog.is_none()),
        "nothing pops up later"
    );
    // A close prompt shown and cancelled meanwhile counts too.
    let id = cx.update(|app| docs.read(app).core.active().expect("a tab"));
    type_into(&mut cx, &docs, "edited");
    settled(&cx, &docs);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_bookmark(&InsertBookmark, window, cx);
        docs.request_close(id, ely_office::After::Tab, window, cx);
    });
    assert!(
        cx.update(|app| docs.read(app).core.dialog.is_some()),
        "the close asks"
    );
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.core.dialog = None;
            cx.notify();
        })
    });
    cx.run_until_parked();
    assert!(
        cx.update(|app| docs.read(app).dialog.is_none()),
        "no bookmark prompt after the cancel"
    );
}

#[test]
fn a_link_over_a_selection_keeps_its_words() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Alpha");
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    cx.update(|app| {
        view.update(app, |view, _| {
            view.run("edit.select_all", &[]).expect("select all")
        })
    });
    settle(&cx, |app| !view.read(app).selection().is_empty());
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_link(&InsertLink, window, cx)
    });
    // It opens with the selection's words.
    let shown = |app: &gpui::App| match &docs.read(app).dialog {
        Some(Dialog::Link { text, .. }) => Some(text.read(app).text().to_string()),
        _ => None,
    };
    settle(&cx, |app| shown(app).is_some());
    assert_eq!(
        cx.update(|app| shown(app)).as_deref(),
        Some("Alpha"),
        "the words fill the text"
    );
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            let Some(Dialog::Link { url, .. }) = &docs.dialog else {
                panic!("the link dialog is open");
            };
            url.update(cx, |url, cx| url.set_text("https://example.org/", cx));
            docs.insert_link(cx);
        })
    });
    settled(&cx, &docs);
    let path = dir.path().join("linked.odt");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    let text = text_of(&mut cx, &docs, &path);
    assert!(
        text.contains("xlink:href=\"https://example.org/\""),
        "the link lands"
    );
    assert!(text.contains(">Alpha<"), "over the words: {text}");
    assert!(
        !text.contains(">https://example.org/<"),
        "the address does not replace them"
    );
}

#[test]
fn a_link_is_refused_once_its_selection_or_its_tab_moves() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Alpha");
    let path = dir.path().join("saved.odt");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    let select_all = |cx: &mut TestAppContext| {
        cx.update(|app| {
            view.update(app, |view, _| {
                view.run("edit.select_all", &[]).expect("select all")
            })
        });
        settle(cx, |app| !view.read(app).selection().is_empty());
    };
    let open = |cx: &mut TestAppContext| {
        with_window(cx, &docs, |docs, window, cx| {
            docs.on_link(&InsertLink, window, cx)
        });
        settle(cx, |app| {
            matches!(docs.read(app).dialog, Some(Dialog::Link { .. }))
        });
    };
    select_all(&mut cx);
    open(&mut cx);
    // The selection moves while the dialog is open.
    cx.update(|app| view.update(app, |view, cx| view.reveal((1500, 1500, 0, 0), cx)));
    settle(&cx, |app| view.read(app).selection().is_empty());
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            let Some(Dialog::Link { url, .. }) = &docs.dialog else {
                panic!("the link dialog is open");
            };
            url.update(cx, |url, cx| url.set_text("https://example.org/", cx));
            docs.insert_link(cx);
        })
    });
    settled(&cx, &docs);
    let modified = cx.update(|app| docs.read(app).tab(id).expect("open").modified);
    assert!(!modified, "a refused link leaves the file saved");
    // Another tab in front: the dialog goes with its tab.
    select_all(&mut cx);
    open(&mut cx);
    blank(&mut cx, &docs);
    cx.update(|app| docs.update(app, |docs, cx| docs.drop_stale_dialog(cx)));
    assert!(
        cx.update(|app| docs.read(app).dialog.is_none()),
        "the link dialog left with its tab"
    );
    let text = text_of(&mut cx, &docs, &path);
    assert!(!text.contains("xlink:href"), "no link landed: {text}");
}

/// Part bold, with a trailing space.
const LOOKS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:style style:name="B" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style></office:automatic-styles>
 <office:body><office:text><text:p><text:span text:style-name="B">Al</text:span>pha </text:p></office:text></office:body>
</office:document>"#;

#[test]
fn a_link_over_its_words_keeps_their_spaces_and_looks() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let file = dir.path().join("looks.fodt");
    std::fs::write(&file, LOOKS).expect("the file writes");
    with_window(&mut cx, &docs, |docs, _, cx| docs.open_file(file, cx));
    settle(&cx, |app| docs.read(app).core.tabs.len() == 1);
    settled(&cx, &docs);
    let (id, view) = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        (tab.id, tab.view.clone())
    });
    cx.update(|app| {
        view.update(app, |view, _| {
            view.run("edit.select_all", &[]).expect("select all")
        })
    });
    settle(&cx, |app| !view.read(app).selection().is_empty());
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_link(&InsertLink, window, cx)
    });
    settle(&cx, |app| {
        matches!(docs.read(app).dialog, Some(Dialog::Link { .. }))
    });
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            let Some(Dialog::Link { url, .. }) = &docs.dialog else {
                panic!("the link dialog is open");
            };
            url.update(cx, |url, cx| url.set_text("https://example.org/", cx));
            docs.insert_link(cx);
        })
    });
    settled(&cx, &docs);
    let path = dir.path().join("looks.odt");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    let text = text_of(&mut cx, &docs, &path);
    assert!(
        text.contains("xlink:href=\"https://example.org/\""),
        "the link lands: {text}"
    );
    assert!(
        text.contains(">Al<") && text.contains("pha "),
        "the words, their bold part and space stay: {text}"
    );
    assert!(
        !text.contains(">https://example.org/<"),
        "the address does not replace them"
    );
}

#[test]
fn a_link_waits_out_queued_input_and_refuses_a_moved_cursor() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Alpha Alpha");
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    let open = |cx: &mut TestAppContext| {
        with_window(cx, &docs, |docs, window, cx| {
            docs.on_link(&InsertLink, window, cx)
        });
        settle(cx, |app| {
            matches!(docs.read(app).dialog, Some(Dialog::Link { .. }))
        });
        cx.update(|app| {
            docs.update(app, |docs, cx| {
                let Some(Dialog::Link { url, .. }) = &docs.dialog else {
                    panic!("the link dialog is open");
                };
                url.update(cx, |url, cx| url.set_text("https://example.org/", cx));
            })
        });
    };
    let refused = |cx: &mut TestAppContext| {
        settled(cx, &docs);
        let path = dir.path().join("look.odt");
        let id = cx.update(|app| docs.read(app).core.active().expect("a tab"));
        with_window(cx, &docs, |docs, window, cx| {
            docs.write_as(id, path.clone(), None, window, cx)
        });
        written(cx, &path, None);
        !text_of(cx, &docs, &path).contains("xlink:href")
    };
    // Input queued ahead of the confirm cannot be checked.
    open(&mut cx);
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.active_tab()
                .expect("a tab")
                .view
                .update(cx, |view, _| {
                    view.run("edit.select_all", &[]).expect("select all")
                });
            docs.insert_link(cx);
        })
    });
    assert!(
        refused(&mut cx),
        "a link with input still queued is refused"
    );
    // No selection: a cursor moved since opening refuses.
    cx.update(|app| view.update(app, |view, cx| view.reveal((1500, 1500, 0, 0), cx)));
    settle(&cx, |app| view.read(app).selection().is_empty());
    open(&mut cx);
    let moves = cx.update(|app| view.read(app).moves());
    cx.update(|app| view.update(app, |view, cx| view.reveal((3000, 1500, 0, 0), cx)));
    settle(&cx, |app| view.read(app).moves() > moves);
    settled(&cx, &docs);
    cx.update(|app| docs.update(app, |docs, cx| docs.insert_link(cx)));
    assert!(refused(&mut cx), "a link after the cursor moved is refused");
}
