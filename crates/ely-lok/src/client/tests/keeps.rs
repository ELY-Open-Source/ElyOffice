//! What a command must leave alone, and says it did.

use super::input::{open, paragraphs, saved};
use super::jumps::{after, is_modified, text};
use super::*;

const CASES: [&str; 5] = [
    "format.case_upper",
    "format.case_lower",
    "format.case_title",
    "format.case_sentence",
    "format.case_toggle",
];

fn types(worker: &mut Worker, doc: &Doc, words: &str) {
    for ch in words.chars() {
        worker.post_key(doc, ch as u32, 0).expect("a key posts");
    }
}

#[test]
fn text_without_case_stays_and_leaves_nothing_to_save() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(&text("<text:p>123 456</text:p>"));
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    let start = after(&mut worker, &doc, &Events::default());
    for case in CASES {
        let error = worker.run(&doc, case, &[]).expect_err(case);
        assert!(crate::is_nothing(&error), "{case}: {error}");
        let seen = after(&mut worker, &doc, &start);
        assert!(!is_modified(&seen), "{case} leaves nothing to save");
    }

    let (dir, mut worker, doc) = open(&text("<text:p>one two</text:p>"));
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    let start = after(&mut worker, &doc, &Events::default());
    worker
        .run(&doc, "format.case_upper", &[])
        .expect("letters change");
    assert!(is_modified(&after(&mut worker, &doc, &start)));
    let flat = saved(&dir, &mut worker, &doc, "upper.fodt");
    assert_eq!(paragraphs(&flat), ["ONE TWO"]);
}

#[test]
fn updating_no_fields_leaves_nothing_to_save() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(&text("<text:p>No fields</text:p>"));
    click(&mut worker, &doc, 150, 150);
    let start = after(&mut worker, &doc, &Events::default());
    let error = worker.run(&doc, "field.update_all", &[]);
    let error = error.expect_err("nothing to update");
    assert!(crate::is_nothing(&error), "{error}");
    let seen = after(&mut worker, &doc, &start);
    assert!(!is_modified(&seen), "nothing to save");
}

/// As in Writer; which ones moved is not guessed at.
#[test]
fn updating_fields_formulas_or_conditions_is_a_change() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let formula = "<table:table table:name=\"T\"><table:table-column/><table:table-row>\
                   <table:table-cell table:formula=\"ooow:1+1\" office:value-type=\"float\" \
                   office:value=\"2\"><text:p>2</text:p></table:table-cell>\
                   </table:table-row></table:table><text:p>End</text:p>";
    let section = "<text:p>Seen</text:p><text:section text:name=\"S\" \
                   text:condition=\"ooow:1 EQ 2\" text:display=\"condition\">\
                   <text:p>Hidden</text:p></text:section><text:p>End</text:p>";
    let count = "<text:p>Words: <text:word-count>2</text:word-count></text:p>";
    for body in [count, formula, section] {
        let flat = text(body).replace(
            "office:version",
            "xmlns:ooow=\"http://openoffice.org/2004/writer\" office:version",
        );
        let (_dir, mut worker, doc) = open(&flat);
        click(&mut worker, &doc, 150, 150);
        let start = after(&mut worker, &doc, &Events::default());
        assert!(!is_modified(&start), "as loaded: {body}");
        worker
            .run(&doc, "field.update_all", &[])
            .unwrap_or_else(|error| panic!("{body}: {error}"));
        let seen = after(&mut worker, &doc, &start);
        assert!(is_modified(&seen), "an update to save: {body}");
    }
}

#[test]
fn a_clock_that_moved_on_is_a_change() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let body = "<text:p>At <text:time text:fixed=\"false\" \
                style:data-style-name=\"T\">00:00:00</text:time></text:p>";
    let flat = text(body).replace(
        "<office:body>",
        "<office:automatic-styles>\
         <number:time-style style:name=\"T\"><number:hours number:style=\"long\"/>\
         <number:text>:</number:text><number:minutes number:style=\"long\"/>\
         <number:text>:</number:text><number:seconds number:style=\"long\"/>\
         </number:time-style></office:automatic-styles><office:body>",
    );
    let flat = flat.replace(
        "office:version",
        "xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" \
         xmlns:number=\"urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0\" office:version",
    );
    let (_dir, mut worker, doc) = open(&flat);
    click(&mut worker, &doc, 150, 150);
    let start = after(&mut worker, &doc, &Events::default());
    // The clock shows seconds, and more than one passed.
    let start = after(&mut worker, &doc, &start);
    worker
        .run(&doc, "field.update_all", &[])
        .expect("the time moved on");
    let seen = after(&mut worker, &doc, &start);
    assert!(is_modified(&seen), "new words to save");
}

#[test]
fn toggling_case_after_a_tracked_replacement_keeps_both_changes() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    // The caret ends after a mark, in no word.
    for (old, new) in [("One", "Two!"), ("One!", "One!"), ("one!", "ONE!")] {
        let (dir, mut worker, doc) = open(&text(&format!("<text:p>{old}</text:p>")));
        click(&mut worker, &doc, 150, 150);
        worker.run(&doc, "track.toggle", &[]).expect("tracks");
        worker.run(&doc, "edit.select_all", &[]).expect("selects");
        types(&mut worker, &doc, new);
        assert_eq!(changes(&dir, &mut worker, &doc), [1, 1], "{old} to {new}");
        let toggled = worker.run(&doc, "format.case_toggle", &[]);
        if let Err(error) = toggled {
            assert!(crate::is_nothing(&error), "{error}");
        }
        assert_eq!(changes(&dir, &mut worker, &doc), [1, 1], "{old} to {new}");
    }
}

/// How many deletions and insertions are tracked.
fn changes(dir: &tempfile::TempDir, worker: &mut Worker, doc: &Doc) -> [usize; 2] {
    let flat = saved(dir, worker, doc, "changes.fodt");
    ["<text:deletion>", "<text:insertion>"].map(|mark| flat.matches(mark).count())
}

#[test]
fn changing_case_over_tracked_changes_takes_none_back_and_undoes_at_once() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(&text("<text:p>abc other</text:p>"));
    click(&mut worker, &doc, 150, 150);
    worker.post_key(&doc, 0, 1028).expect("home posts");
    worker.run(&doc, "track.toggle", &[]).expect("tracks");
    // Shift with an arrow selects a letter.
    for _ in 0..3 {
        worker
            .post_key(&doc, 0, 1027 | 0x1000)
            .expect("right posts");
    }
    types(&mut worker, &doc, "ABC");
    worker.post_key(&doc, 0, 1029).expect("end posts");
    for _ in 0..5 {
        worker.post_key(&doc, 0, 1026 | 0x1000).expect("left posts");
    }
    worker.post_key(&doc, 0, 1283).expect("backspace posts");
    let before = saved(&dir, &mut worker, &doc, "before.fodt");
    assert_eq!(changes(&dir, &mut worker, &doc), [2, 1], "{before}");
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    worker
        .run(&doc, "format.case_toggle", &[])
        .expect("letters change");
    let toggled = saved(&dir, &mut worker, &doc, "toggled.fodt");
    let [gone, _] = changes(&dir, &mut worker, &doc);
    assert!(gone >= 2, "no deletion is taken back: {toggled}");
    worker.run(&doc, "edit.undo", &[]).expect("one undo");
    let undone = saved(&dir, &mut worker, &doc, "undone.fodt");
    assert_eq!(
        paragraphs(&undone),
        paragraphs(&before),
        "all of it is back"
    );
    assert_eq!(changes(&dir, &mut worker, &doc), [2, 1]);
}

#[test]
fn spacing_the_text_has_is_not_set_again() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(&text("<text:p>One</text:p><text:p>Two</text:p>"));
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    for value in ["106", "212", "212"] {
        worker
            .run(&doc, "format.spacing", &[value])
            .unwrap_or_else(|error| panic!("{value}: {error}"));
    }
    worker.run(&doc, "edit.undo", &[]).expect("undo");
    let loose = saved(&dir, &mut worker, &doc, "loose.fodt");
    assert!(loose.contains("fo:letter-spacing=\"0.0417in\""), "{loose}");
    assert!(
        !loose.contains("fo:letter-spacing=\"0.0835in\""),
        "one step"
    );

    let file = dir.path().join("loose.fodt");
    let doc = worker.load(&crate::file_url(&file)).expect("loads again");
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    let start = after(&mut worker, &doc, &Events::default());
    let error = worker.run(&doc, "format.spacing", &["106"]);
    let error = error.expect_err("it has that spacing");
    assert!(crate::is_nothing(&error), "{error}");
    let seen = after(&mut worker, &doc, &start);
    assert!(!is_modified(&seen), "nothing to save");
}

#[test]
fn a_refused_edit_says_the_file_needs_no_saving() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let body = "<text:section text:name=\"S\" text:protected=\"true\"><text:p>\
                <text:bookmark text:name=\"Kept\"/>Shut</text:p></text:section><text:p>End</text:p>";
    let flat = text(body)
        .replace(
            "office:version",
            "xmlns:ooo=\"http://openoffice.org/2004/office\" xmlns:config=\"urn:oasis:names:tc:opendocument:xmlns:config:1.0\" office:version",
        )
        .replace(
            "<office:body>",
            "<office:settings><config:config-item-set config:name=\"ooo:configuration-settings\">\
             <config:config-item config:name=\"ProtectBookmarks\" config:type=\"boolean\">true\
             </config:config-item></config:config-item-set></office:settings><office:body>",
        );
    let (dir, mut worker, doc) = open(&flat);
    click(&mut worker, &doc, 150, 150);
    after(&mut worker, &doc, &Events::default());
    for (id, values) in [("bookmark.delete", &["Kept"][..]), ("page.break", &[])] {
        let error = worker.run(&doc, id, values).expect_err(id);
        assert!(crate::is_unchanged(&error), "{id}: {error}");
        assert!(crate::is_refused(&error), "{id}: {error}");
    }
    let kept = saved(&dir, &mut worker, &doc, "kept.fodt");
    assert!(kept.contains("text:name=\"Kept\""), "the bookmark stays");

    // With something to save, a refusal says no more.
    click(&mut worker, &doc, 1500, 1850);
    worker
        .run(&doc, "page.break", &[])
        .expect("open text breaks");
    let error = worker.run(&doc, "bookmark.delete", &["Kept"]);
    let error = error.expect_err("still protected");
    assert!(!crate::is_unchanged(&error), "{error}");
}

#[test]
fn new_margins_keep_the_gutter() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let flat = text("<text:p>Bound</text:p>")
        .replace(
            "office:version",
            "xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" \
             xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" \
             xmlns:loext=\"urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0\" \
             office:version",
        )
        .replace(
            "<office:body>",
            "<office:automatic-styles><style:page-layout style:name=\"P\">\
             <style:page-layout-properties fo:page-width=\"8.5in\" fo:page-height=\"11in\" \
             fo:margin-left=\"1.5in\" fo:margin-right=\"1in\" fo:margin-top=\"1in\" \
             fo:margin-bottom=\"1in\" loext:margin-gutter=\"0.5in\"/></style:page-layout>\
             </office:automatic-styles><office:master-styles><style:master-page \
             style:name=\"Standard\" style:page-layout-name=\"P\"/></office:master-styles>\
             <office:body>",
        );
    let (dir, mut worker, doc) = open(&flat);
    click(&mut worker, &doc, 150, 150);
    let gutter = |flat: &str| flat.contains("loext:margin-gutter=\"0.5in\"");
    let before = saved(&dir, &mut worker, &doc, "before.fodt");
    assert!(gutter(&before), "the file has a gutter");
    worker
        .run(&doc, "page.margins", &["1270", "1270", "1270", "1270"])
        .expect("narrow margins");
    let set = saved(&dir, &mut worker, &doc, "set.fodt");
    // ODF writes the gutter into the left margin too.
    assert!(set.contains("fo:margin-left=\"1in\""), "narrow now");
    assert!(set.contains("fo:margin-right=\"0.5in\""), "narrow now");
    assert!(gutter(&set), "the gutter stays");
}

#[test]
fn a_style_that_updates_itself_keeps_out_of_the_same_spacing() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let body = "<text:p text:style-name=\"Loose\">One</text:p><text:p text:style-name=\"Auto\">Two</text:p>";
    let flat = text(body)
        .replace(
            "office:version",
            "xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" office:version",
        )
        .replace(
            "<office:body>",
            "<office:styles><style:style style:name=\"Auto\" style:family=\"paragraph\" style:auto-update=\"true\"/></office:styles>\
             <office:automatic-styles><style:style style:name=\"Loose\" style:family=\"paragraph\" style:parent-style-name=\"Auto\">\
             <style:text-properties fo:letter-spacing=\"3pt\"/></style:style></office:automatic-styles><office:body>",
        );
    let (dir, mut worker, doc) = open(&flat);
    click(&mut worker, &doc, 150, 150);
    worker.post_key(&doc, 0, 1028).expect("home posts");
    worker.post_key(&doc, 0, 1029 | 0x1000).expect("end posts");
    let start = after(&mut worker, &doc, &Events::default());
    let error = worker.run(&doc, "format.spacing", &["106"]);
    let error = error.expect_err("it has that spacing");
    assert!(crate::is_nothing(&error), "{error}");
    assert!(!is_modified(&after(&mut worker, &doc, &start)));
    // Another value does reach the style, as Writer means it.
    let spaced = |worker: &mut Worker, name: &str| {
        let flat = saved(&dir, worker, &doc, name);
        let style = flat.find("<style:style style:name=\"Auto\"").expect("Auto");
        let tag = style + flat[style..].find('>').expect("its tag");
        let end = if flat[..tag].ends_with('/') {
            tag - style
        } else {
            flat[style..].find("</style:style>").expect("its end")
        };
        flat[style..style + end].contains("fo:letter-spacing=")
    };
    assert!(!spaced(&mut worker, "same.fodt"), "the style is as it was");
    worker
        .run(&doc, "format.spacing", &["212"])
        .expect("another spacing");
    assert!(
        spaced(&mut worker, "other.fodt"),
        "the style updates itself"
    );
}

#[test]
fn changing_the_case_of_tracked_paragraphs_undoes_at_once() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(&text("<text:p>one</text:p><text:p>two</text:p>"));
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "track.toggle", &[]).expect("tracks");
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    worker
        .run(&doc, "format.case_upper", &[])
        .expect("letters change");
    assert_eq!(changes(&dir, &mut worker, &doc), [2, 2]);
    worker.run(&doc, "edit.undo", &[]).expect("one undo");
    assert_eq!(changes(&dir, &mut worker, &doc), [0, 0], "both are back");
    let undone = saved(&dir, &mut worker, &doc, "undone.fodt");
    assert_eq!(paragraphs(&undone), ["one", "two"]);
}

#[test]
fn spacing_reaches_a_selection_past_the_lookup_and_stays_when_the_same() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    // Writer reads no attributes over 10,000 paragraphs.
    let (dir, mut worker, doc) = open(&text(&"<text:p>One</text:p>".repeat(10_001)));
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    worker
        .run(&doc, "format.spacing", &["106"])
        .expect("the spacing is set");
    worker
        .run(&doc, "format.size", &["17"])
        .expect("the size is set");
    let loose = saved(&dir, &mut worker, &doc, "long.fodt");
    assert!(loose.contains("fo:font-size=\"17pt\""), "the size is in");
    for (id, value) in [("format.color", "16711680"), ("format.highlight", "65535")] {
        worker
            .run(&doc, id, &[value])
            .unwrap_or_else(|error| panic!("{id}: {error}"));
    }
    // View changes leave no step to look for.
    for (id, value) in [("track.shown", "false"), ("track.hide", "true")] {
        worker
            .run(&doc, id, &[value])
            .unwrap_or_else(|error| panic!("{id}: {error}"));
    }
    assert!(loose.contains("fo:letter-spacing=\"0.0417in\""), "it is in");

    let file = dir.path().join("long.fodt");
    let doc = worker.load(&crate::file_url(&file)).expect("loads again");
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    let start = after(&mut worker, &doc, &Events::default());
    let error = worker.run(&doc, "format.spacing", &["106"]);
    let error = error.expect_err("it has that spacing");
    assert!(crate::is_nothing(&error), "{error}");
    let seen = after(&mut worker, &doc, &start);
    assert!(!is_modified(&seen), "nothing to save");
}

#[test]
fn a_case_change_of_nothing_keeps_a_full_history() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(&text("<text:p>123 456</text:p>"));
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    let steps = |worker: &mut Worker| {
        let list = worker.values(&doc, ".uno:Undo").expect("the history");
        crate::history::steps(&list).expect("its steps")
    };
    // One more than the kernel keeps.
    for _ in 0..101 {
        worker.run(&doc, "format.bold", &[]).expect("bold");
    }
    let full = steps(&mut worker);
    assert_eq!(full.len(), 100, "the history is full");
    let error = worker.run(&doc, "format.case_upper", &[]);
    let error = error.expect_err("no letters");
    assert!(crate::is_unchanged(&error), "{error}");
    assert_eq!(steps(&mut worker).len(), 100, "no step went");
    // A group that holds something does make room.
    types(&mut worker, &doc, "a");
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    worker
        .run(&doc, "format.case_upper", &[])
        .expect("a letter changes");
    let last = steps(&mut worker);
    assert_eq!(last.len(), 100, "the limit stands");
    assert_ne!(last[0], full[0], "the change is a step");
}

#[test]
fn spacing_a_number_has_is_not_set_again_before_it() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let body = "<text:list text:style-name=\"L\"><text:list-item><text:p>One</text:p></text:list-item></text:list>";
    let flat = text(body)
        .replace(
            "office:version",
            "xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" office:version",
        )
        .replace(
            "<office:body>",
            "<office:styles><style:style style:name=\"Wide\" style:family=\"text\"><style:text-properties fo:letter-spacing=\"3pt\"/></style:style>\
             <text:list-style style:name=\"L\"><text:list-level-style-number text:level=\"1\" text:style-name=\"Wide\" style:num-format=\"1\" style:num-suffix=\".\"/></text:list-style></office:styles><office:body>",
        );
    let (dir, mut worker, doc) = open(&flat);
    click(&mut worker, &doc, 150, 150);
    worker.post_key(&doc, 0, 1028).expect("home posts");
    worker.post_key(&doc, 0, 1026).expect("left posts");
    let start = after(&mut worker, &doc, &Events::default());
    let error = worker.run(&doc, "format.spacing", &["106"]);
    let error = error.expect_err("the number has that spacing");
    assert!(crate::is_nothing(&error), "{error}");
    let seen = after(&mut worker, &doc, &start);
    assert!(!is_modified(&seen), "nothing to save");
    // The cursor does stand before the number.
    worker
        .run(&doc, "format.spacing", &["212"])
        .expect("another spacing");
    let wide = saved(&dir, &mut worker, &doc, "number.fodt");
    let style = &wide[wide.find("style:name=\"Wide\"").expect("the style")..];
    let style = &style[..style.find("</style:style>").expect("its end")];
    assert!(style.contains("fo:letter-spacing=\"0.0835in\""), "{style}");
}

#[test]
fn a_profile_cannot_turn_undo_off() {
    let Some(install) = install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let profile = dir.path().join("profile");
    std::fs::create_dir_all(profile.join("user")).expect("the profile");
    std::fs::write(
        profile.join("user/registrymodifications.xcu"),
        super::r_macros::UNDO_OFF,
    )
    .expect("undo off");
    let mut worker = Worker::spawn(&install, &profile).expect("the worker");
    let source = dir.path().join("bold.fodt");
    let bold = text("<text:p><text:span text:style-name=\"B\">Bold</text:span></text:p>")
        .replace(
            "office:version",
            "xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" office:version",
        )
        .replace(
            "<office:body>",
            "<office:automatic-styles><style:style style:name=\"B\" style:family=\"text\"><style:text-properties fo:font-weight=\"bold\"/></style:style></office:automatic-styles><office:body>",
        );
    write(&source, &bold);
    let doc = worker.load(&crate::file_url(&source)).expect("loads");
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    worker
        .run(&doc, "format.clear", &[])
        .expect("the bold goes");
    let clear = saved(&dir, &mut worker, &doc, "clear.fodt");
    assert!(!clear.contains("fo:font-weight=\"bold\""), "it went");
    worker.run(&doc, "edit.undo", &[]).expect("a step to undo");
    let back = saved(&dir, &mut worker, &doc, "back.fodt");
    assert!(back.contains("fo:font-weight=\"bold\""), "it is back");
}

#[test]
fn a_refused_formula_in_a_changed_document_is_no_edit() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(&text(
        "<text:p><text:word-count>9</text:word-count></text:p>",
    ));
    click(&mut worker, &doc, 150, 150);
    let start = after(&mut worker, &doc, &Events::default());
    worker
        .run(&doc, "field.update_all", &[])
        .expect("the count updates");
    assert!(is_modified(&after(&mut worker, &doc, &start)));
    let list = worker.values(&doc, ".uno:Undo").expect("the history");
    let steps = crate::history::steps(&list).expect("its steps");
    assert!(steps.is_empty(), "updating fields is no step");
    let deep = format!("{}a{}", "{".repeat(800), "}".repeat(800));
    let error = worker.run(&doc, "text.formula", &[&deep, "", ""]);
    let error = error.expect_err("the kernel refuses it");
    assert!(crate::is_refused(&error), "{error}");
}
