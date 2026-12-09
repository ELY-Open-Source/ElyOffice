use gpui::TestAppContext;

use super::*;

/// The report template with an embedded Basic library.
pub(super) fn macro_fodt(cx: &mut TestAppContext) -> String {
    cx.update(|app| Template::Report.fodt(app))
        .replace(
            "office:version=",
            "xmlns:script=\"urn:oasis:names:tc:opendocument:xmlns:script:1.0\" office:version=",
        )
        .replace(
            "<office:body>",
            "<office:scripts><office:script script:language=\"ooo:Basic\"><ooo:libraries><ooo:library-embedded ooo:name=\"Standard\"><ooo:module ooo:name=\"Module1\"><ooo:source-code>Sub Main&#x0A;End Sub</ooo:source-code></ooo:module></ooo:library-embedded></ooo:libraries></office:script></office:scripts><office:body>",
        )
}

#[test]
fn zip_macro_checks_read_real_kernel_files() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let source = dir.path().join("basic.fodt");
    std::fs::write(&source, macro_fodt(&mut cx)).expect("writes");
    let worker = cx.update(|app| docs.read(app).core.worker.clone());
    let mut worker = worker.lock().expect("the worker lock");
    let doc = worker.load(&ely_lok::file_url(&source)).expect("loads");
    let (odt, docx) = (dir.path().join("basic.odt"), dir.path().join("plain.docx"));
    doc.save_as(&mut worker, &ely_lok::file_url(&odt), "odt")
        .expect("odt");
    doc.save_as(&mut worker, &ely_lok::file_url(&docx), "docx")
        .expect("docx");
    worker.close_doc(doc).expect("closes");
    assert!(
        ely_office::files::macro_risk(&Docs::KIND, &odt).expect("odt"),
        "an ODT with Basic is a risk"
    );
    assert!(
        !ely_office::files::macro_risk(&Docs::KIND, &docx).expect("docx"),
        "a DOCX drops the Basic"
    );
}

#[test]
fn a_local_template_with_macros_opens_in_risk_mode() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let template = dir.path().join("macro-template.fodt");
    std::fs::write(&template, macro_fodt(&mut cx)).expect("writes");
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.new_from_file(&template, cx)
    });
    settle(&cx, |app| docs.read(app).core.active().is_some());
    cx.update(|app| {
        assert!(
            docs.read(app).active_tab().expect("a tab").risk.is_some(),
            "the copy shows the risk"
        )
    });
}

#[test]
fn select_all_alone_leaves_the_tab_clean() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    view.update(&mut cx, |view, _| {
        view.run("edit.select_all", &[]).expect("select all queues")
    });
    settle(&cx, |app| view.read(app).settled());
    for _ in 0..40 {
        cx.executor().tick();
    }
    cx.update(|app| {
        assert!(
            !docs.read(app).active_tab().expect("a tab").dirty(app),
            "selection is no edit"
        )
    });
}

#[test]
fn keep_mine_waits_and_two_queued_saves_never_crash() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    let mine = dir.path().join("mine.docx");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, mine.clone(), None, window, cx)
    });
    written(&cx, &mine, None);
    type_into(&mut cx, &docs, "x");
    // The outside write needs a later mtime.
    std::thread::sleep(std::time::Duration::from_millis(20));
    std::fs::write(&mine, "EXTERNAL").expect("the outside write");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.save(id, None, window, cx)
    });
    commit(&mut cx, &docs, "PendingKeepMine");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.keep_mine(id, Some(After::Tab), window, cx)
    });
    settle(&cx, |app| docs.read(app).core.tabs.is_empty());
    let saved = text_of(&mut cx, &docs, &mine);
    assert!(
        saved.contains("PendingKeepMine"),
        "keep mine saved the queued text: {}",
        saved[saved.find("<office:text").unwrap_or(0)..].replace("\n", " ")
    );

    let id = blank(&mut cx, &docs);
    commit(&mut cx, &docs, "queued");
    let (one, two) = (dir.path().join("one.docx"), dir.path().join("two.docx"));
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, one.clone(), Some(After::Tab), window, cx)
    });
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, two.clone(), None, window, cx)
    });
    settle(&cx, |app| docs.read(app).core.tabs.is_empty());
    for _ in 0..40 {
        cx.executor().tick();
    }
    assert!(
        one.exists() && !two.exists(),
        "the closed tab saves no more"
    );
}

#[test]
fn a_kernel_write_failure_stays_visible() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "RetainedText");
    let work = cx.update(|app| docs.read(app).active_tab().expect("a tab").work.clone());
    // A folder where the kernel writes its copy.
    let block = work.join("save.docx");
    std::fs::create_dir(&block).expect("blocks the copy");
    let target = dir.path().join("failure.docx");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, target.clone(), None, window, cx)
    });
    settle(&cx, |app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        !tab.exporting && tab.session.state() == ely_files::SaveState::SaveFailed
    });
    assert!(!target.exists(), "the failure writes nothing");
    std::fs::remove_dir(&block).expect("unblocks");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, target.clone(), None, window, cx)
    });
    written(&cx, &target, None);
    assert!(target.exists(), "a retry lands");
    cx.update(|app| {
        let state = docs.read(app).active_tab().expect("a tab").session.state();
        assert_eq!(
            state,
            ely_files::SaveState::Saved,
            "the retry clears the failure"
        );
    });
}

#[test]
fn an_edit_that_just_landed_still_asks_and_selection_does_not() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    commit(&mut cx, &docs, "JustLanded");
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    settle(&cx, |app| view.read(app).settled());
    // Landed, perhaps not yet reported: the close asks.
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.request_close(id, After::Tab, window, cx)
    });
    settle(&cx, |app| {
        matches!(docs.read(app).core.dialog, Some(Dialog::Unsaved { .. }))
    });
    assert!(
        cx.update(|app| docs.read(app).tab(id).is_some()),
        "a landed edit asks before closing"
    );

    let id = blank(&mut cx, &docs);
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    view.update(&mut cx, |view, _| {
        view.run("edit.select_all", &[]).expect("select all queues")
    });
    settle(&cx, |app| view.read(app).settled());
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.request_close(id, After::Tab, window, cx)
    });
    settle(&cx, |app| docs.read(app).tab(id).is_none());
}

#[test]
fn a_quit_from_either_window_asks_first() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    commit(&mut cx, &docs, "Unsaved");
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    settle(&cx, |app| view.read(app).settled());
    cx.update(ely_ui::commands::bind_quit);
    let home = cx.add_window(|_, _| Blank);
    cx.update_window(home.into(), |_, window, app| {
        docs.update(app, |docs, cx| docs.own_window(window, cx))
    })
    .expect("the window lives");
    // The settings window has no quit of its own.
    let settings = cx.add_window(|_, _| Blank);
    for from in [home.into(), settings.into()] {
        cx.dispatch_action(from, ely_ui::commands::Quit);
        settle(&cx, |app| {
            matches!(docs.read(app).core.dialog, Some(Dialog::Unsaved { .. }))
        });
        assert!(
            cx.update(|app| docs.read(app).tab(id).is_some()),
            "the tab waits for an answer"
        );
        assert_eq!(
            cx.update(|app| app.active_window()),
            Some(home.into()),
            "the question's window comes forward"
        );
        // Cancel, as the dialog's button does.
        cx.update(|app| {
            docs.update(app, |docs, cx| {
                docs.close_cancelled(cx);
                docs.core.dialog = None;
                cx.notify();
            })
        });
    }
}

#[test]
fn closing_a_tab_takes_its_export_dialog() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    cx.update(|app| docs.update(app, |docs, cx| docs.ask_output(false, cx)));
    assert!(cx.update(|app| matches!(
        docs.read(app).dialog,
        Some(crate::actions::Dialog::Output { .. })
    )));
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.request_close(id, After::Tab, window, cx)
    });
    settle(&cx, |app| docs.read(app).tab(id).is_none());
    // Drawn now, a dialog for the gone tab would crash.
    assert!(
        cx.update(|app| docs.read(app).dialog.is_none()),
        "the dialog went with its tab"
    );
}

#[test]
fn a_tab_on_a_vanished_folder_takes_no_other_file() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    let gone = dir.path().join("volume");
    std::fs::create_dir(&gone).expect("a folder");
    let first = gone.join("first.docx");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, first.clone(), None, window, cx)
    });
    written(&cx, &first, None);
    // Its volume goes away; another file still saves.
    std::fs::remove_dir_all(&gone).expect("the folder goes");
    let other = dir.path().join("other.docx");
    let holder = cx.update(|app| {
        docs.read(app)
            .holder(&other)
            .map_err(|error| error.to_string())
    });
    assert_eq!(holder, Ok(None));
}

#[test]
fn an_edit_after_a_save_raced_it_counts_again() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "a");
    settle(&cx, |app| {
        docs.read(app).tab(id).is_some_and(|tab| tab.modified)
    });
    // A save's ticket landed after this edit: saved, still modified.
    cx.update(|app| {
        docs.update(app, |docs, _| {
            docs.tab_mut(id).expect("a tab").session.reverted()
        })
    });
    type_into(&mut cx, &docs, "b");
    settle(&cx, |app| {
        docs.read(app)
            .tab(id)
            .is_some_and(|tab| tab.session.state() == ely_files::SaveState::Dirty)
    });
}

#[test]
fn the_side_panel_hides_and_review_brings_it_back() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    let shown = |cx: &mut TestAppContext| {
        cx.update(|app| {
            docs.update(app, |docs, cx| {
                docs.side_view(cx).is_some() && ely_ui::settings::panels::shown(false, cx)
            })
        })
    };
    let fold = |cx: &mut TestAppContext| {
        with_window(cx, &docs, |_, window, cx| {
            window.dispatch_action(Box::new(ely_ui::commands::ToggleRightPanel), cx)
        });
        cx.run_until_parked();
    };
    assert!(shown(&mut cx), "open at first");
    fold(&mut cx);
    assert!(!shown(&mut cx), "hidden");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_show_review(&crate::review::ShowReview, window, cx)
    });
    assert!(shown(&mut cx), "review opens it");
    assert_eq!(
        cx.update(|app| docs.read(app).side),
        crate::docs::Side::Review
    );
    fold(&mut cx);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_show_review(&crate::review::ShowReview, window, cx)
    });
    assert_eq!(
        cx.update(|app| docs.read(app).side),
        crate::docs::Side::Review,
        "a hidden review comes back as review"
    );
    assert!(shown(&mut cx));
}

/// A window root that shows one view.
struct Shown(gpui::AnyView);

impl gpui::Render for Shown {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement as _, Styled as _};
        gpui::div().size_full().child(self.0.clone())
    }
}

#[test]
fn the_side_tabs_lead_back_from_mail_merge() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        ely_gpui_component::theme::Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    blank(&mut cx, &docs);
    cx.update(|app| docs.update(app, |docs, cx| docs.show_side(crate::docs::Side::Merge, cx)));
    let column = cx
        .update(|app| docs.update(app, |docs, cx| docs.side_view(cx)))
        .expect("a column");
    let window = cx.add_window(|_, _| Shown(column));
    let mut shown = gpui::VisualTestContext::from_window(window.into(), &cx);
    let click = |shown: &mut gpui::VisualTestContext, tab: &'static str| {
        // Past reduced motion's 1ms indicator.
        for _ in 0..3 {
            std::thread::sleep(std::time::Duration::from_millis(2));
            shown.update(|window, _| window.refresh());
            shown.run_until_parked();
        }
        let bounds = shown.debug_bounds(tab).expect("the tab is drawn");
        shown.simulate_click(bounds.center(), gpui::Modifiers::none());
        shown.run_until_parked();
    };
    click(&mut shown, "tab-0");
    assert_eq!(
        cx.update(|app| docs.read(app).side),
        crate::docs::Side::Props,
        "Format comes back"
    );
    click(&mut shown, "tab-2");
    assert_eq!(
        cx.update(|app| docs.read(app).side),
        crate::docs::Side::Merge
    );
    assert!(
        cx.update(|app| ely_ui::settings::panels::shown(false, app)),
        "the column stays open"
    );
}

#[test]
fn a_default_zoom_opens_each_document_at_it() {
    use ely_platform::settings::DocZoom;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let zoom = |cx: &mut TestAppContext| {
        cx.update(|app| {
            docs.read(app)
                .active_tab()
                .expect("a tab")
                .view
                .read(app)
                .zoom()
        })
    };
    blank(&mut cx, &docs);
    assert_eq!(zoom(&mut cx), 1.0, "automatic is actual size");
    cx.update(|app| {
        app.global_mut::<ely_ui::settings::Current>()
            .shared
            .doc_zoom = DocZoom::Percent(150)
    });
    blank(&mut cx, &docs);
    assert_eq!(zoom(&mut cx), 1.5);
}

#[test]
fn a_file_moved_away_asks_where_its_save_goes() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    let first = dir.path().join("未命名 1.docx");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, first.clone(), None, window, cx)
    });
    written(&cx, &first, None);
    // Moved to the Desktop outside Ely.
    std::fs::rename(&first, dir.path().join("moved.docx")).expect("moved outside");
    type_into(&mut cx, &docs, "AfterTheMove");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.save(id, None, window, cx)
    });
    settle(&cx, |_| cx.did_prompt_for_new_path());
    let chosen = dir.path().join("chosen.docx");
    let pick = chosen.clone();
    cx.simulate_new_path_selection(move |_| Some(pick));
    written(&cx, &chosen, None);
    assert!(!first.exists(), "nothing comes back where the file was");
    let name = cx.update(|app| docs.read(app).active_tab().expect("a tab").name.clone());
    assert_eq!(name.as_ref(), "chosen.docx");
}

/// Saves, deletes the file outside, then cancels Save As.
fn cancel_after_the_file_goes(edit: bool) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "KeptInMemory");
    let first = dir.path().join("first.docx");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, first.clone(), None, window, cx)
    });
    written(&cx, &first, None);
    std::fs::remove_file(&first).expect("deleted outside");
    if edit {
        type_into(&mut cx, &docs, "AfterTheDelete");
    }
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.save(id, None, window, cx)
    });
    settle(&cx, |_| cx.did_prompt_for_new_path());
    cx.simulate_new_path_selection(|_| None);
    cx.run_until_parked();
    let (state, dirty) = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        (tab.session.state(), tab.dirty(app))
    });
    // Autosave skips it; closing still asks.
    assert_eq!(state, ely_files::SaveState::SaveFailed);
    assert!(dirty, "the only copy is in memory");
}

#[test]
fn a_cancelled_save_of_a_deleted_file_still_asks_on_close() {
    cancel_after_the_file_goes(false);
}

#[test]
fn a_cancelled_save_after_edits_stops_autosave_asking() {
    cancel_after_the_file_goes(true);
}

#[test]
fn a_program_saving_a_file_deleted_meanwhile_gets_an_error() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "KeepThis");
    let path = dir.path().join("remote.docx");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    let asked = serde_json::json!(["save", path.display().to_string()]).to_string();
    let (ask, answered) = ely_ui::Ask::for_tests(&asked);
    // Accepted while there; gone before it runs.
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.answer_request(ask, cx);
        std::fs::remove_file(&path).expect("deleted outside");
    });
    let answer = std::cell::RefCell::new(None);
    settle(&cx, |_| {
        *answer.borrow_mut() = answered.try_recv().ok();
        answer.borrow().is_some() || cx.did_prompt_for_new_path()
    });
    assert!(!cx.did_prompt_for_new_path(), "a program gets no dialog");
    let answer = answer.into_inner().expect("an answer");
    assert!(
        answer
            .as_ref()
            .is_err_and(|why| why.contains("moved or deleted")),
        "{answer:?}"
    );
    cx.update(|app| {
        let docs = docs.read(app);
        assert!(docs.core.saving.is_empty(), "no request left waiting");
        assert_eq!(
            docs.tab(id).expect("open").session.state(),
            ely_files::SaveState::SaveFailed
        );
    });
}
