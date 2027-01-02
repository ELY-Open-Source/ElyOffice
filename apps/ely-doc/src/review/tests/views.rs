//! #126: Markup, Original and Final change only the display.

use super::*;

/// The body's paragraph texts, deleted text left out.
fn body(cx: &mut TestAppContext, docs: &Entity<Docs>, doc: &ely_lok::Doc) -> Vec<String> {
    let worker = cx.update(|app| docs.read(app).core.worker.clone());
    let json = worker
        .lock()
        .expect("the worker lock")
        .values(doc, ely_lok::review::BODY)
        .expect("the body reads");
    ely_lok::review::body(&json)
        .expect("the body parses")
        .into_iter()
        .map(|p| p.text)
        .collect()
}

#[test]
fn the_three_views_show_the_document_and_keep_every_change() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Start");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_track(&TrackChanges, window, cx)
    });
    type_into(&mut cx, &docs, " Alpha");
    let review = panel(&mut cx, &docs);
    settle(&cx, |app| review.read(app).changes.len() == 1);
    let (view, doc) = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        (tab.view.clone(), tab.doc.clone())
    });
    let shows = |app: &gpui::App| {
        view.read(app)
            .state(".uno:ShowTrackedChanges")
            .map(str::to_owned)
    };
    let show_as = |cx: &mut TestAppContext, how: &'static str| {
        cx.update(|app| review.update(app, |review, cx| review.show_as(how, cx)));
    };
    show_as(&mut cx, "final");
    settle(&cx, |app| shows(app).as_deref() == Some("false"));
    // A link dialog goes once the original covers its page.
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_link(&crate::refs::InsertLink, window, cx)
    });
    settle(&cx, |app| {
        matches!(docs.read(app).dialog, Some(Dialog::Link { .. }))
    });
    // Original: a read-only copy with every change rejected.
    show_as(&mut cx, "original");
    settle(&cx, |app| review.read(app).original.is_some());
    cx.update(|app| docs.update(app, |docs, cx| docs.drop_stale_dialog(cx)));
    assert!(
        cx.update(|app| docs.read(app).dialog.is_none()),
        "the link dialog left with the page it was asked of"
    );
    let copy = cx.update(|app| {
        review
            .read(app)
            .original
            .as_ref()
            .expect("the copy")
            .doc
            .clone()
    });
    let pages = |cx: &mut TestAppContext| cx.update(|app| docs.read(app).menu_now(app).1);
    assert!(!pages(&mut cx), "the original greys the page items");
    assert_eq!(
        body(&mut cx, &docs, &copy),
        ["Start"],
        "the copy has no insertion"
    );
    cx.update(|app| {
        let worker = docs.read(app).core.worker.clone();
        worker
            .lock()
            .expect("the worker lock")
            .post_key(&copy, 'z' as u32, 512)
            .expect("z posts");
    });
    assert_eq!(
        body(&mut cx, &docs, &copy),
        ["Start"],
        "the copy takes no typing"
    );
    // Back to Markup: the copy goes, the tab shows changes.
    show_as(&mut cx, "markup");
    settle(&cx, |app| {
        review.read(app).original.is_none() && shows(app).as_deref() == Some("true")
    });
    assert!(
        pages(&mut cx),
        "back from the original, the page items return"
    );
    assert_eq!(
        body(&mut cx, &docs, &doc),
        ["Start Alpha"],
        "the document keeps its words"
    );
    assert_eq!(
        cx.update(|app| review.read(app).changes.len()),
        1,
        "the change stays tracked"
    );
    // A saved copy still carries the change.
    let path = dir.path().join("kept.fodt");
    cx.update(|app| {
        let worker = docs.read(app).core.worker.clone();
        doc.save_as(
            &mut worker.lock().expect("the worker lock"),
            &ely_lok::file_url(&path),
            "fodt",
        )
        .expect("saves");
    });
    let xml = std::fs::read_to_string(&path).expect("the save reads");
    assert!(
        xml.contains("<text:changed-region") && xml.contains("Alpha"),
        "the change is saved"
    );
}

#[test]
fn a_document_without_changes_shows_its_original_too() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Plain");
    let review = panel(&mut cx, &docs);
    cx.update(|app| review.update(app, |review, cx| review.show_as("original", cx)));
    settle(&cx, |app| {
        review.read(app).original.is_some() || !review.read(app).preparing
    });
    let copy = cx.update(|app| {
        review
            .read(app)
            .original
            .as_ref()
            .map(|original| original.doc.clone())
    });
    let copy = copy.expect("the copy opens with no changes to reject");
    assert_eq!(body(&mut cx, &docs, &copy), ["Plain"]);
    // R27.40: zoom hits the original; Back waits.
    let (id, view) = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        (tab.id, tab.view.clone())
    });
    let original = cx.update(|app| {
        review
            .read(app)
            .original_view()
            .expect("the original shows")
    });
    let zoom = |cx: &mut TestAppContext| cx.update(|app| view.read(app).zoom());
    let (before, first) = (zoom(&mut cx), cx.update(|app| original.read(app).zoom()));
    let place: ely_lok::Rect = (0, 0, 1, 1);
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.back.push((id, crate::navigate::Place::Cursor(place)));
            docs.zoom(ely_gpui_component::shell::ZoomStep::In, cx);
            assert!(docs.zoom_control(cx).is_some(), "the original's zoom shows");
        });
    });
    assert!(
        cx.update(|app| original.read(app).zoom()) > first,
        "zoom acts on the original"
    );
    assert!(
        !cx.update(|app| docs.read(app).menu_now(app).2),
        "Tools > Back greys under the original"
    );
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_back(&crate::navigate::GoBack, window, cx)
    });
    assert_eq!(zoom(&mut cx), before, "the covered view keeps its zoom");
    assert_eq!(
        cx.update(|app| docs.read(app).back.len()),
        1,
        "Back keeps its history under the original"
    );
    // Off the original, zoom reaches the view again.
    cx.update(|app| review.update(app, |review, cx| review.show_as("markup", cx)));
    assert!(
        cx.update(|app| docs.read(app).menu_now(app).2),
        "Back returns with the tab"
    );
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.zoom(ely_gpui_component::shell::ZoomStep::In, cx)
        })
    });
    assert!(zoom(&mut cx) > before, "zoom acts on the editable view");
}

#[test]
fn changes_only_pairs_a_replacement_with_its_paragraph() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Price 5");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_track(&TrackChanges, window, cx)
    });
    settle(&cx, |app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        tab.view.read(app).state(".uno:TrackChanges") == Some("true")
    });
    let review = panel(&mut cx, &docs);
    // Backspace deletes the 5; typing inserts beside it.
    cx.update(|app| {
        let docs = docs.read(app);
        let doc = docs.active_tab().expect("a tab").doc.clone();
        docs.core
            .worker
            .lock()
            .expect("the worker lock")
            .post_key(&doc, 0, 1283)
            .expect("backspace posts");
    });
    settle(&cx, |app| review.read(app).changes.len() == 1);
    type_into(&mut cx, &docs, "10");
    settle(&cx, |app| review.read(app).changes.len() == 2);
    cx.update(|app| review.update(app, |review, cx| review.show_as("changes", cx)));
    let (rows, paragraph) = cx.update(|app| {
        let review = review.read(app);
        let rows: Vec<Option<(String, String)>> = only::rows(&review.changes)
            .iter()
            .map(|row| {
                row.replaced()
                    .map(|(old, new)| (old.to_string(), new.to_string()))
            })
            .collect();
        (rows, review.changes[0].paragraph.clone())
    });
    assert_eq!(
        rows,
        [Some(("5".to_string(), "10".to_string()))],
        "one row, old to new"
    );
    assert!(
        paragraph.is_some_and(|text| only::context(&text).starts_with("Price")),
        "the paragraph's start"
    );
    assert!(
        cx.update(|app| review.read(app).only),
        "the list shows changes only"
    );
    let shows = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        tab.view
            .read(app)
            .state(".uno:ShowTrackedChanges")
            .map(str::to_owned)
    });
    assert_eq!(shows.as_deref(), Some("true"), "the page keeps its markup");
}

#[test]
fn the_markup_switch_strikes_deletions_in_place_or_takes_them_out() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Start words");
    let review = panel(&mut cx, &docs);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_track(&TrackChanges, window, cx)
    });
    let (view, doc) = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        (tab.view.clone(), tab.doc.clone())
    });
    settle(&cx, |app| {
        view.read(app).state(".uno:TrackChanges") == Some("true")
    });
    cx.update(|app| {
        let worker = docs.read(app).core.worker.clone();
        let mut worker = worker.lock().expect("the worker lock");
        for _ in 0..6 {
            worker.post_key(&doc, 0, 1283).expect("backspace posts");
        }
    });
    settle(&cx, |app| review.read(app).changes.len() == 1);
    let hide = |view: &Entity<LokView>, app: &gpui::App| {
        view.read(app)
            .state(".uno:HideTrackedDeletions")
            .map(str::to_owned)
    };
    settle(&cx, |app| hide(&view, app).as_deref() == Some("true"));
    assert_eq!(
        cx.update(|app| review.read(app).showing(app)),
        "markup",
        "deletions out, still Markup"
    );
    cx.update(|app| review.update(app, |review, cx| review.strike_inline(true, cx)));
    settle(&cx, |app| hide(&view, app).as_deref() == Some("false"));
    let struck = ely_ui::settings::switches::STRUCK;
    assert!(
        cx.update(|app| ely_ui::settings::switches::on(struck, app)),
        "the choice is kept"
    );
    // A document opened later follows the choice.
    let first = cx.update(|app| docs.read(app).core.active());
    blank(&mut cx, &docs);
    let later = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    settle(&cx, |app| hide(&later, app).as_deref() == Some("false"));
    cx.update(|app| review.update(app, |review, cx| review.strike_inline(false, cx)));
    settle(&cx, |app| hide(&later, app).as_deref() == Some("true"));
    // The panel comes back to the first with its tab.
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.core.set_active(first);
            cx.notify();
        })
    });
    settle(&cx, |app| hide(&view, app).as_deref() == Some("true"));
    settle(&cx, |app| review.read(app).changes.len() == 1);
    assert_eq!(
        body(&mut cx, &docs, &doc),
        ["Start"],
        "the words are deleted, tracked"
    );
}

#[test]
fn nothing_edits_the_document_under_its_original() {
    use crate::props::bar_tests::{frames, typed};
    use crate::{format, insert, menu, objects, refs};
    use ely_gpui_component::secondary;
    use gpui::{Action, AppContext as _};

    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "Plain words") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(format::bind_keys);
    let review = panel(&mut cx, &docs);
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.run_active("comment.insert", &["Noted"], cx);
            let source = docs.core.active();
            docs.merge.update(cx, |merge, _| {
                merge.source = source;
                merge.table = Some(crate::merge::Table {
                    name: "people.csv".into(),
                    headers: vec!["Name".into()],
                    rows: vec![vec!["Ada".into()]],
                });
            });
        })
    });
    settle(&cx, |app| review.read(app).threads.len() == 1);
    cx.update(|app| review.update(app, |review, cx| review.show_as("original", cx)));
    settle(&cx, |app| review.read(app).original.is_some());
    frames(&mut shown);
    let (view, doc) = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        (tab.view.clone(), tab.doc.clone())
    });
    let original = cx
        .update(|app| review.read(app).original_view())
        .expect("the original shows");
    settle(&cx, |app| !original.read(app).pages().is_empty());
    let (undo, pages, .., shows, tables) = cx.update(|app| docs.read(app).menu_now(app));
    assert_eq!((undo, pages, shows), ((false, false), false, true));
    assert_eq!(tables, Default::default(), "nothing to convert");
    let greyed = |app: &gpui::App, key: &str| {
        let label = Docs::text(app, key, &[]);
        let menus = crate::docs::menus(docs.read(app).menu_now(app), app);
        let items = menus.into_iter().flat_map(|menu| menu.items);
        let mut deep = items.flat_map(|item| match item {
            gpui::MenuItem::Submenu(menu) => menu.items,
            item => vec![item],
        });
        deep.any(|item| {
            matches!(item, gpui::MenuItem::Action { name, disabled: true, .. } if name == label)
        })
    };
    for key in ["doc.insert.edit_header", "doc.insert.edit_footer"] {
        assert!(cx.update(|app| greyed(app, key)), "{key} is off");
    }
    let edited = cx.update(|app| view.read(app).edited());
    shown.dispatch_action(crate::insert::EditHeader);
    shown.dispatch_action(crate::insert::SplitTable);
    settled(&cx, &docs);
    assert_eq!(cx.update(|app| view.read(app).edited()), edited);

    shown.update(|window, app| {
        let focus = original.read(app).focus_handle().clone();
        window.focus(&focus, app);
    });
    frames(&mut shown);
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("pasted".into()));
    settled(&cx, &docs);
    let before = cx.update(|app| view.read(app).edited());
    for keys in [
        secondary!("b"),
        secondary!("l"),
        secondary!("alt-1"),
        secondary!("shift-space"),
        secondary!("shift-v"),
        secondary!("enter"),
        secondary!("shift-enter"),
        "f9",
        "alt-shift-up",
        "alt-shift-down",
        secondary!("k"),
        secondary!("alt-m"),
        #[cfg(target_os = "macos")]
        "cmd-alt-e",
        #[cfg(not(target_os = "macos"))]
        "ctrl-alt-d",
        #[cfg(not(target_os = "macos"))]
        "ctrl-alt-f",
        secondary!("z"),
    ] {
        shown.simulate_keystrokes(keys);
    }
    let actions: [Box<dyn Action>; 25] = [
        Box::new(crate::navigate::jump::MoveParagraphUp),
        Box::new(crate::navigate::jump::JumpNextTable),
        Box::new(crate::review::DeleteComments),
        Box::new(crate::review::NextChange),
        Box::new(crate::review::PrevChange),
        Box::new(crate::review::NextComment),
        Box::new(crate::review::PrevComment),
        Box::new(format::FormatBold),
        Box::new(format::CaseUpper),
        Box::new(insert::StyleHeading1),
        Box::new(insert::InsertLineBreak),
        Box::new(insert::InsertDate),
        Box::new(insert::UpdateFields),
        Box::new(insert::InsertPageOfCount),
        Box::new(insert::InsertPageNumber),
        Box::new(insert::InsertTable),
        Box::new(insert::InsertSectionBreak),
        Box::new(objects::InsertEllipse),
        Box::new(refs::InsertFootnote),
        Box::new(refs::InsertBookmark),
        Box::new(refs::InsertCaption),
        Box::new(refs::InsertComment),
        Box::new(menu::EditCut),
        Box::new(menu::EditPaste),
        Box::new(ely_office::Undo),
    ];
    for action in actions {
        let name = action.name();
        shown.update(|window, app| window.dispatch_action(action, app));
        shown.run_until_parked();
        assert!(cx.update(|app| docs.read(app).dialog.is_none()), "{name}");
    }
    let props = cx.update(|app| docs.read(app).props.clone());
    cx.update(|app| {
        props.update(app, |props, cx| {
            ely_office::panel::Panel::run(props, "format.grow", &[], cx)
        })
    });
    cx.update(|app| {
        docs.update(app, |docs, cx| docs.insert_field("Name", cx));
        review.update(app, |review, cx| {
            let key = review.threads[0].key.clone();
            let sent = view.read(cx).sent();
            review.select(&key, cx);
            // A click would paint with an armed brush.
            assert_eq!(view.read(cx).sent(), sent, "a jump clicks nothing");
            review.reply("Answered", cx);
            review.edit(&key, 0, "Rewritten", cx);
            review.resolve(&key, true, cx);
            review.delete(&key, 0, cx);
        })
    });
    // Past every entry that asks first, the view drops them.
    let sent = cx.update(|app| {
        docs.update(app, |docs, cx| {
            let tab = docs.core.active();
            docs.run_in(tab, "format.bold", &[], cx);
            view.update(cx, |view, _| {
                let sent = view.sent();
                view.insert("typed");
                view.run("comment.insert", &["Late"]).expect("a command");
                view.sent() - sent
            })
        })
    });
    assert_eq!(sent, 0, "the covered view queues no edit");
    shown.simulate_keystrokes(ely_office::REPLACE_KEYS);
    frames(&mut shown);
    let opened = cx.update(|app| docs.read(app).core.finder.is_some());
    assert!(!opened, "the original takes no replace");
    // Its find box types and copies, yet replaces nothing.
    shown.dispatch_action(ely_office::FindReplace);
    frames(&mut shown);
    with_window(&mut cx, &docs, |docs, window, cx| {
        let finder = docs.core.finder.as_mut().expect("the finder opens");
        finder
            .query
            .update(cx, |query, cx| query.set_text("Plain", cx));
        let field = cx.new(|cx| ely_gpui_component::forms::TextInput::new(window, cx));
        docs.core.finder.as_mut().expect("open").replace = Some(field);
        docs.replace(true, cx);
    });
    settled(&cx, &docs);
    assert_eq!(cx.update(|app| view.read(app).edited()), before);
    assert_eq!(body(&mut cx, &docs, &doc), ["Plain words"]);

    cx.update(|app| review.update(app, |review, cx| review.show_as("markup", cx)));
    frames(&mut shown);
    cx.update(|app| docs.update(app, |docs, cx| docs.insert_field("Name", cx)));
    settle(&cx, |app| view.read(app).edited() > before);
}
