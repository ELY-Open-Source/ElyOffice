use super::input::{open, saved};
use super::*;
use crate::{menu, review};

const TEXT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:body><office:text><text:p>The cat saw a Cat and a dog. Teh cat ran wiht cats.</text:p></office:text></office:body>
</office:document>"#;

/// Runs a search and returns its matches.
fn search(worker: &mut Worker, doc: &Doc, seen: &mut Events, id: &str, values: &[&str]) {
    let before = seen.searched;
    worker
        .run(doc, id, values)
        .unwrap_or_else(|error| panic!("{id}: {error}"));
    *seen = poll_until(worker, doc, seen, HANG, |seen| seen.searched > before);
    assert!(seen.searched > before, "{id} reports an outcome");
}

/// Right-clicks at a point and returns the kernel's menu.
fn menu(worker: &mut Worker, doc: &Doc, seen: &mut Events, (x, y): (i32, i32)) -> Option<String> {
    click(worker, doc, x, y);
    for kind in [0, 1] {
        let event = Mouse {
            kind,
            x,
            y,
            count: 1,
            buttons: 4,
            modifiers: 0,
        };
        worker.post_mouse(doc, event).expect("the click posts");
    }
    *seen = poll_until(worker, doc, seen, HANG, |seen| seen.menu.is_some());
    seen.menu.take()
}

#[test]
fn find_counts_steps_and_replaces() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(TEXT);
    click(&mut worker, &doc, 150, 150);
    let mut seen = Events::default();
    let find = |all: &'static str, case: &'static str, word: &'static str| {
        ["cat", "false", all, case, word, "1"]
    };
    search(
        &mut worker,
        &doc,
        &mut seen,
        "find.run",
        &find("1", "256", "0"),
    );
    assert_eq!(seen.found.len(), 4, "any case, inside words too");
    search(
        &mut worker,
        &doc,
        &mut seen,
        "find.run",
        &find("1", "0", "0"),
    );
    assert_eq!(seen.found.len(), 3, "match case");
    search(
        &mut worker,
        &doc,
        &mut seen,
        "find.run",
        &find("1", "256", "16"),
    );
    assert_eq!(seen.found.len(), 3, "whole words");
    let all = seen.found.clone();
    search(
        &mut worker,
        &doc,
        &mut seen,
        "find.run",
        &find("0", "256", "16"),
    );
    assert_eq!(seen.found, all[..1], "next selects the first");
    search(
        &mut worker,
        &doc,
        &mut seen,
        "find.run",
        &["zebra", "false", "0", "256", "0", "1"],
    );
    assert!(
        seen.found.is_empty(),
        "no match is an outcome, not an error"
    );
    let replace = ["Cat", "false", "3", "0", "16", "1", "Lion"];
    worker
        .run(&doc, "find.replace", &replace)
        .expect("replace all");
    let counts = review::counts(&worker.values(&doc, ".uno:WordCount").expect("counts"))
        .expect("counts parse");
    assert_eq!((counts.words, counts.selected_words), (13, 0));
    let text = saved(&dir, &mut worker, &doc, "found.fodt");
    assert!(
        text.contains("The cat saw a Lion and a dog."),
        "only the cased whole word goes"
    );
}

#[test]
fn spelling_suggests_and_ignores() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(TEXT);
    click(&mut worker, &doc, 150, 150);
    let mut seen = Events::default();
    search(
        &mut worker,
        &doc,
        &mut seen,
        "find.run",
        &["Teh", "false", "0", "0", "0", "1"],
    );
    let (x, y, _, h) = seen.found[0];
    // Writer's idle spell check marks the word later.
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let spelling = loop {
        let json = menu(&mut worker, &doc, &mut seen, (x + 60, y + h / 2)).expect("a menu");
        let spelling = menu::read(&json).expect("the menu parses").spelling;
        if spelling.is_some() || std::time::Instant::now() > until {
            break spelling.expect("a spelling menu");
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    };
    let (_, rule) = spelling
        .suggestions
        .iter()
        .find(|(label, _)| label == "The")
        .expect("The is offered");
    worker
        .run(&doc, "spell.apply", &[rule])
        .expect("the suggestion applies");
    search(
        &mut worker,
        &doc,
        &mut seen,
        "find.run",
        &["wiht", "false", "0", "0", "0", "1"],
    );
    let (x, y, _, h) = seen.found[0];
    let json = menu(&mut worker, &doc, &mut seen, (x + 60, y + h / 2)).expect("a menu");
    assert!(menu::read(&json).expect("parses").spelling.is_some());
    worker
        .run(&doc, "spell.ignore_all", &["Spelling"])
        .expect("ignore all");
    let json = menu(&mut worker, &doc, &mut seen, (x + 60, y + h / 2)).expect("a menu");
    assert_eq!(
        menu::read(&json).expect("parses").spelling,
        None,
        "an ignored word is no longer wrong"
    );
    let text = saved(&dir, &mut worker, &doc, "spelled.fodt");
    assert!(text.contains("The cat ran wiht"), "the suggestion lands");
}

#[test]
fn compare_marks_changes_against_an_older_file() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(TEXT);
    let older = dir.path().join("older.fodt");
    let before = TEXT.replace("a dog", "a bird");
    std::fs::write(&older, &before).expect("the older file writes");
    worker
        .run(&doc, "doc.compare", &[&crate::file_url(&older), "true"])
        .expect("the compare runs");
    let changes = review::changes(
        &worker
            .values(&doc, ".uno:AcceptTrackedChanges")
            .expect("changes"),
    )
    .expect("changes parse");
    assert!(
        changes
            .iter()
            .any(|change| change.description.contains("dog")),
        "the newer words show as changes: {changes:?}"
    );
    assert_eq!(
        std::fs::read_to_string(&older).expect("reads"),
        before,
        "the older file stays"
    );
}

#[test]
fn compare_leaves_out_changes_both_files_hold() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(TEXT);
    let tracked = |worker: &mut Worker, doc: &Doc| {
        review::changes(
            &worker
                .values(doc, ".uno:AcceptTrackedChanges")
                .expect("changes"),
        )
        .expect("changes parse")
    };
    worker.run(&doc, "track.toggle", &[]).expect("tracks");
    worker.post_text(&doc, false, "Shared ").expect("types");
    worker.post_text(&doc, true, "").expect("commits");
    assert!(
        !tracked(&mut worker, &doc).is_empty(),
        "the typing is a tracked change"
    );
    let before = saved(&dir, &mut worker, &doc, "older.fodt");
    let older = dir.path().join("older.fodt");
    worker
        .run(&doc, "doc.compare", &[&crate::file_url(&older), "true"])
        .expect("the compare runs");
    let left = tracked(&mut worker, &doc);
    assert!(
        left.is_empty(),
        "the same text and change differ nowhere: {left:?}"
    );
    assert_eq!(
        std::fs::read_to_string(&older).expect("reads"),
        before,
        "the older file keeps its change"
    );
}

#[test]
fn a_change_across_a_table_has_its_place() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    // A changed cell marks the whole table (#185).
    let cell = |text: &str| format!("<table:table-cell>{text}</table:table-cell>");
    let p = |text: &str| format!("<text:p>{text}</text:p>");
    // The second starts its first cell with a hidden section.
    let hidden = format!(
        "<text:section text:name=\"H\" text:display=\"none\">{}</text:section>{}",
        p("hidden"),
        p("a")
    );
    let mut cells: Vec<i32> = Vec::new();
    for first in [p("a"), hidden] {
        let table = |b: &str| {
            format!(
                "<table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" table:name=\"T\"><table:table-column table:number-columns-repeated=\"3\"/><table:table-row>{}{}{}</table:table-row></table:table>",
                cell(&first),
                cell(&p(b)),
                cell(&p("c"))
            )
        };
        let base = "<text:p>The cat saw a Cat and a dog. Teh cat ran wiht cats.</text:p>";
        let (dir, mut worker, doc) = open(&TEXT.replace(base, &format!("{base}{}", table("c"))));
        let older = dir.path().join("older.fodt");
        std::fs::write(&older, TEXT.replace(base, &format!("{base}{}", table("b"))))
            .expect("writes");
        worker
            .run(&doc, "doc.compare", &[&crate::file_url(&older), "true"])
            .expect("the compare runs");
        let changes = review::changes(
            &worker
                .values(&doc, ".uno:AcceptTrackedChanges")
                .expect("changes"),
        )
        .expect("every change parses");
        let table = changes
            .iter()
            .find(|change| change.to == -1)
            .expect("a change spans the table");
        assert!(table.anchor.is_some(), "it has a place: {table:?}");
        if cells.is_empty() {
            cells = table.ranges.iter().map(|range| range.0).collect();
            cells.sort_unstable();
            cells.dedup();
            assert!(
                cells.len() >= 3,
                "every cell, the middle too: {:?}",
                table.ranges
            );
        }
        let held = |x: i32| {
            table
                .ranges
                .iter()
                .any(|range| x >= range.0 && x <= range.0 + range.2)
        };
        assert!(
            cells.iter().all(|x| held(*x)),
            "every cell is covered: {:?}",
            table.ranges
        );
    }
}

#[test]
fn a_tracked_paragraph_break_keeps_its_place() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(TEXT);
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "track.toggle", &[]).expect("tracking on");
    for key in [1028, 1027, 1027, 1027, 1027] {
        worker.post_key(&doc, 0, key).expect("a key");
    }
    worker.post_key(&doc, 13, 1280).expect("enter");
    poll_until(
        &mut worker,
        &doc,
        &Events::default(),
        std::time::Duration::from_millis(800),
        |_| false,
    );
    let changes = review::changes(
        &worker
            .values(&doc, ".uno:AcceptTrackedChanges")
            .expect("changes"),
    )
    .expect("changes parse");
    let split = changes
        .iter()
        .find(|change| change.kind == "Insert")
        .expect("the break is a change");
    // A per-paragraph range collapses to nothing clickable.
    assert!(
        split.ranges.iter().any(|range| range.2 > 1),
        "the break can be clicked: {split:?}"
    );
}

/// The latest value of `uno` in a batch.
fn state<'a>(seen: &'a Events, uno: &str) -> Option<&'a str> {
    seen.states
        .iter()
        .rev()
        .find(|(name, _)| name == uno)
        .map(|(_, value)| value.as_str())
}

#[test]
fn marks_spell_online_and_field_update_work() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(TEXT);
    click(&mut worker, &doc, 150, 150);
    let initial = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        state(seen, ".uno:ControlCodes").is_some() && state(seen, ".uno:SpellOnline").is_some()
    });
    let marks_was = state(&initial, ".uno:ControlCodes") == Some("true");
    let spell_was = state(&initial, ".uno:SpellOnline") == Some("true");
    worker
        .run(&doc, "view.marks", &[])
        .expect("toggle formatting marks");
    worker
        .run(&doc, "spell.online", &[])
        .expect("toggle auto spellcheck");
    worker
        .run(&doc, "field.update", &[])
        .expect("update all fields");
    let after = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        state(seen, ".uno:ControlCodes") == Some(if marks_was { "false" } else { "true" })
            && state(seen, ".uno:SpellOnline") == Some(if spell_was { "false" } else { "true" })
    });
    assert_eq!(
        state(&after, ".uno:ControlCodes"),
        Some(if marks_was { "false" } else { "true" }),
        "ControlCodes flips"
    );
    assert_eq!(
        state(&after, ".uno:SpellOnline"),
        Some(if spell_was { "false" } else { "true" }),
        "SpellOnline flips"
    );
}
