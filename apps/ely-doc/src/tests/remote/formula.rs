//! #271: another program inserts, lists and sets formulas.

use super::*;

#[test]
fn formulas_go_in_list_and_set_with_the_cursor_kept() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "first");
    let path = dir.path().join("formula.odt");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    settle(&cx, |app| docs.read(app).core.tabs[0].name == "formula.odt");
    let file = path.display().to_string();
    let list = |cx: &mut TestAppContext| ask(cx, &docs, &["formula.list", &file]);
    assert_eq!(list(&mut cx), Ok(String::new()), "none yet");
    let done = Ok(String::new());
    assert_eq!(
        ask(&mut cx, &docs, &["formula.insert", &file, "a over b", ""]),
        done
    );
    assert_eq!(
        ask(&mut cx, &docs, &["formula.insert", &file, "x^2", "irs"]),
        done
    );
    assert_eq!(list(&mut cx), Ok("1\tx^2\n2\ta over b".into()));
    assert_eq!(
        ask(&mut cx, &docs, &["formula.set", &file, "2", "c over d"]),
        done
    );
    // Typing stays in the paragraph the cursor was in.
    type_into(&mut cx, &docs, "!");
    let text = ask(&mut cx, &docs, &["get", &file]).expect("the text");
    assert_eq!(text.lines().next(), Some("first!"));
    let json = ask(&mut cx, &docs, &["formula.list", &file, "--json"]).expect("a list");
    let listed: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    let want = serde_json::json!([
        { "n": 1, "formula": "x^2" },
        { "n": 2, "formula": "c over d" }
    ]);
    assert_eq!(listed, want);
    assert_eq!(
        ask(&mut cx, &docs, &["formula.set", &file, "3", "x"]),
        Err("formula 3 does not exist (document has 2)".into())
    );
    let deep = format!("{}a{}", "{".repeat(800), "}".repeat(800));
    assert_eq!(
        ask(&mut cx, &docs, &["formula.set", &file, "2", &deep]),
        Err("formula 2: cannot set formula; nothing was changed".into())
    );
    assert_eq!(
        ask(&mut cx, &docs, &["formula.insert", &file, &deep, ""]),
        Err("cannot insert formula; nothing was inserted".into())
    );
    assert_eq!(
        ask(&mut cx, &docs, &["formula.insert", &file, "x", "zebra"]),
        Err(format!("{file}: no match for \"zebra\""))
    );
    assert_eq!(list(&mut cx), Ok("1\tx^2\n2\tc over d".into()));
}

#[test]
fn a_second_formula_leaves_the_document_unsaved() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    settled(&cx, &docs);
    for nth in ["first", "second"] {
        with_window(&mut cx, &docs, |docs, _, cx| {
            docs.run_active("formula.insert", &["a over b"], cx)
        });
        settled(&cx, &docs);
        // The kernel's report comes after the command's answer.
        let late = std::time::Instant::now() + std::time::Duration::from_secs(3);
        settle(&cx, |_| std::time::Instant::now() >= late);
        let state = cx.update(|app| docs.read(app).active_tab().expect("a tab").state_key(app));
        assert_eq!(state, "office.state.dirty", "{nth}");
    }
}
