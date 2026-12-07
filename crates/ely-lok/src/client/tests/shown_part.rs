//! R27.29: numbers counted on the shown slide hold only there.

use super::*;
use crate::show;

/// Two shapes on slide one, one on slide two.
const TWO: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
 xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.presentation">
 <office:body><office:presentation>
 <draw:page draw:name="One"><draw:rect svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="4cm"/><draw:rect svg:x="10cm" svg:y="2cm" svg:width="4cm" svg:height="4cm"/></draw:page>
 <draw:page draw:name="Two"><draw:rect svg:x="2cm" svg:y="8cm" svg:width="4cm" svg:height="4cm"/></draw:page>
 </office:presentation></office:body>
</office:document>"#;

fn loaded(dir: &tempfile::TempDir) -> (Worker, Doc) {
    let mut worker = Worker::spawn(&install().expect("LOK"), &dir.path().join("p")).expect("up");
    let path = dir.path().join("two.fodp");
    std::fs::write(&path, TWO).expect("writes");
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    (worker, doc)
}

fn read(worker: &mut Worker, doc: &Doc) -> show::Objects {
    show::objects(&worker.values(doc, show::OBJECTS).expect("reads")).expect("parses")
}

#[test]
fn an_object_number_from_another_slide_is_refused() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = loaded(&dir);
    let on_one = worker.now(&doc).expect("the state");
    // Switching slides moves no revision.
    doc.show_sheet(&mut worker, 1).expect("shows slide two");
    let refused = worker
        .run(&on_one, "object.select", &["0", "false"])
        .expect_err("slide one's number");
    assert!(is_stale(&refused), "{refused}");
    assert!(
        read(&mut worker, &doc).selection.is_none(),
        "nothing on slide two is selected"
    );
    let on_two = worker.now(&doc).expect("the state");
    worker
        .run(&on_two, "object.select", &["0", "false"])
        .expect("slide two's own number");
    assert!(
        read(&mut worker, &doc).selection.is_some(),
        "its shape is selected"
    );
}

/// Guides are the view's, shared by every slide.
#[test]
fn a_guide_number_holds_across_a_switch() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = loaded(&dir);
    worker
        .run(&doc, "guide.add", &["0", "0", "4000"])
        .expect("a guide");
    let on_one = worker.now(&doc).expect("the state");
    doc.show_sheet(&mut worker, 1).expect("shows slide two");
    let before = read(&mut worker, &doc).guides;
    assert_eq!(before.len(), 1, "slide two shows the same guide");
    worker
        .run(&on_one, "guide.move", &["0", "0", "6000"])
        .expect("the guide moves");
    assert_ne!(read(&mut worker, &doc).guides[0].at, before[0].at, "moved");
}

#[test]
fn a_slide_number_holds_across_a_switch() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = loaded(&dir);
    let on_one = worker.now(&doc).expect("the state");
    doc.show_sheet(&mut worker, 1).expect("shows slide two");
    worker
        .run(&on_one, "notes.set", &["Kept", "0"])
        .expect("slide numbers count every slide");
}

/// Two sheets, A and B.
const SHEETS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet>
 <table:table table:name="A"><table:table-row><table:table-cell/></table:table-row></table:table>
 <table:table table:name="B"><table:table-row><table:table-cell/></table:table-row></table:table>
 </office:spreadsheet></office:body>
</office:document>"#;

#[test]
fn a_sheet_number_holds_across_a_switch() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install().expect("LOK"), &dir.path().join("p")).expect("up");
    let path = dir.path().join("two.fods");
    std::fs::write(&path, SHEETS).expect("writes");
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    let on_a = worker.now(&doc).expect("the state");
    doc.show_sheet(&mut worker, 1).expect("shows B");
    worker
        .run(&on_a, "sheet.rename", &["First", "1"])
        .expect("sheet numbers count every sheet");
    assert_eq!(
        doc.sheets(&mut worker).expect("the sheets").list[0].name,
        "First"
    );
}

fn effects(worker: &mut Worker, doc: &Doc) -> usize {
    show::effects(&worker.values(doc, show::ANIMATIONS).expect("reads"))
        .expect("parses")
        .len()
}

/// One effect on each slide, then slide one shown.
fn animated(worker: &mut Worker, doc: &Doc) {
    let preset = serde_json::json!({ "preset": show::EFFECTS[0] }).to_string();
    for part in [1, 0] {
        doc.show_sheet(worker, part).expect("shows the slide");
        let now = worker.now(doc).expect("the state");
        worker
            .run_all(
                &now,
                &[
                    ("object.select", &["0", "false"]),
                    ("animation.add", &[&preset]),
                ],
            )
            .expect("an effect");
    }
}

#[test]
fn an_effect_number_from_another_slide_is_refused() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = loaded(&dir);
    animated(&mut worker, &doc);
    let on_one = worker.now(&doc).expect("the state");
    doc.show_sheet(&mut worker, 1).expect("shows slide two");
    let remove = serde_json::json!({ "index": 0, "remove": true }).to_string();
    let refused = worker
        .run(&on_one, "animation.change", &[&remove])
        .expect_err("slide one's effect");
    assert!(is_stale(&refused), "{refused}");
    assert_eq!(effects(&mut worker, &doc), 1, "slide two keeps its effect");
}

#[test]
fn a_batch_that_turns_the_slide_numbers_nothing_after() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = loaded(&dir);
    let on_one = worker.now(&doc).expect("the state");
    let refused = worker
        .run_all(
            &on_one,
            &[("slide.duplicate", &[]), ("object.select", &["0", "false"])],
        )
        .expect_err("the duplicate shows");
    assert!(
        !is_stale(&refused),
        "a batch's own turn is a fault: {refused}"
    );
    assert!(
        read(&mut worker, &doc).selection.is_none(),
        "nothing on the copy is selected"
    );
}

/// R27.29 round 2: a deleted slide's place holds another slide.
#[test]
fn a_batch_that_deletes_the_slide_numbers_nothing_after() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = loaded(&dir);
    let on_one = worker.now(&doc).expect("the state");
    let refused = worker
        .run_all(
            &on_one,
            &[("slide.delete", &[]), ("object.select", &["0", "false"])],
        )
        .expect_err("slide two takes slide one's place");
    assert!(
        !is_stale(&refused),
        "a batch's own turn is a fault: {refused}"
    );
    assert!(
        read(&mut worker, &doc).selection.is_none(),
        "slide two's shape is not selected"
    );
}

/// R28.6: a read before the queued switch.
#[test]
fn objects_read_right_after_deleting_the_shown_slide() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = loaded(&dir);
    for round in 0..20 {
        doc.show_sheet(&mut worker, 0).expect("shows slide one");
        worker
            .run(&doc, "slide.delete", &[])
            .expect("deletes slide one");
        let shown = read(&mut worker, &doc);
        assert_eq!(
            shown.objects.len(),
            1,
            "round {round}: slide two's one shape"
        );
        worker
            .run(&doc, "edit.undo", &[])
            .expect("slide one is back");
    }
}

/// R28.6 round 2: a deck read leaves the switch queued.
#[test]
fn a_deck_read_right_after_deleting_the_shown_slide() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = loaded(&dir);
    // Rounds read with no page shown, and still none after.
    let (mut pageless, mut kept) = (0, 0);
    for round in 0..20 {
        doc.show_sheet(&mut worker, 0).expect("shows slide one");
        worker
            .run(&doc, "slide.delete", &[])
            .expect("deletes slide one");
        // No page shown reads as size zero.
        let before = doc.size(&mut worker).expect("the size");
        let deck =
            show::slides(&worker.values(&doc, show::SLIDES).expect("reads")).expect("parses");
        let names: Vec<&str> = deck.iter().map(|slide| slide.name.as_str()).collect();
        assert_eq!(names, ["Two"], "round {round}");
        if before == (0, 0) {
            pageless += 1;
            kept += usize::from(doc.size(&mut worker).expect("the size") == (0, 0));
        }
        assert_eq!(
            read(&mut worker, &doc).objects.len(),
            1,
            "round {round}: slide two shows"
        );
        worker
            .run(&doc, "edit.undo", &[])
            .expect("slide one is back");
    }
    // The queued switch may land between reads; never every time.
    assert!(
        pageless == 0 || kept > 0,
        "deck reads switched all {pageless} pageless rounds"
    );
}

/// R27.29 round 2: an early switch stops the batch.
#[test]
fn a_batch_read_on_another_slide_runs_nothing() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = loaded(&dir);
    let on_one = worker.now(&doc).expect("the state");
    doc.show_sheet(&mut worker, 1).expect("shows slide two");
    let refused = worker
        .run_all(
            &on_one,
            &[("slide.duplicate", &[]), ("object.select", &["0", "false"])],
        )
        .expect_err("slide one's numbers");
    assert!(is_stale(&refused), "{refused}");
    assert_eq!(
        doc.sheets(&mut worker).expect("the slides").list.len(),
        2,
        "nothing was duplicated"
    );
}

/// R27.29 round 2: effect edits from one read all land.
#[test]
fn two_effect_edits_from_one_read_both_land() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = loaded(&dir);
    let preset = serde_json::json!({ "preset": show::EFFECTS[0] }).to_string();
    let now = worker.now(&doc).expect("the state");
    worker
        .run_all(
            &now,
            &[
                ("object.select", &["0", "false"]),
                ("animation.add", &[&preset]),
            ],
        )
        .expect("an effect");
    let now = worker.now(&doc).expect("the state");
    worker
        .run_all(
            &now,
            &[
                ("object.select", &["1", "false"]),
                ("animation.add", &[&preset]),
            ],
        )
        .expect("an effect");
    let read = worker.now(&doc).expect("the state");
    for index in 0..2 {
        let longer = serde_json::json!({ "index": index, "duration": 2.0 }).to_string();
        worker
            .run(&read, "animation.change", &[&longer])
            .expect("lands");
    }
    let listed =
        show::effects(&worker.values(&doc, show::ANIMATIONS).expect("reads")).expect("parses");
    assert!(
        listed.iter().all(|effect| effect.duration == 2.0),
        "{listed:?}"
    );
}

/// R27.29 round 3: numbers read before a removal are refused.
#[test]
fn an_effect_number_read_before_a_removal_is_refused() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = loaded(&dir);
    let preset = serde_json::json!({ "preset": show::EFFECTS[0] }).to_string();
    for shape in ["0", "1"] {
        let now = worker.now(&doc).expect("the state");
        worker
            .run_all(
                &now,
                &[
                    ("object.select", &[shape, "false"]),
                    ("animation.add", &[&preset]),
                ],
            )
            .expect("an effect");
    }
    let read = worker.now(&doc).expect("the state");
    let remove = serde_json::json!({ "index": 0, "remove": true }).to_string();
    worker
        .run(&read, "animation.change", &[&remove])
        .expect("the first goes");
    let longer = serde_json::json!({ "index": 0, "duration": 9.0 }).to_string();
    let refused = worker
        .run(&read, "animation.change", &[&longer])
        .expect_err("index 0 was the removed one");
    assert!(is_stale(&refused), "{refused}");
    let listed =
        show::effects(&worker.values(&doc, show::ANIMATIONS).expect("reads")).expect("parses");
    assert!(
        listed.iter().all(|effect| effect.duration != 9.0),
        "{listed:?}"
    );
}

fn durations(worker: &mut Worker, doc: &Doc) -> Vec<f64> {
    show::effects(&worker.values(doc, show::ANIMATIONS).expect("reads"))
        .expect("parses")
        .iter()
        .map(|e| e.duration)
        .collect()
}

/// R27.29 round 4: swapped alike effects refuse old numbers.
#[test]
fn alike_effects_swapped_refuse_the_older_number() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = loaded(&dir);
    let preset = serde_json::json!({ "preset": show::EFFECTS[1] }).to_string();
    for _ in 0..2 {
        let now = worker.now(&doc).expect("the state");
        worker
            .run_all(
                &now,
                &[
                    ("object.select", &["0", "false"]),
                    ("animation.add", &[&preset]),
                ],
            )
            .expect("an effect");
    }
    let now = worker.now(&doc).expect("the state");
    worker
        .run(
            &now,
            "animation.change",
            &[&serde_json::json!({ "index": 1, "duration": 5.0 }).to_string()],
        )
        .expect("times");
    let timed = durations(&mut worker, &doc);
    assert!(timed.len() == 2 && timed[0] != timed[1], "{timed:?}");
    let read = worker.now(&doc).expect("the state");
    worker
        .run(
            &read,
            "animation.change",
            &[&serde_json::json!({ "index": 0, "move": 1 }).to_string()],
        )
        .expect("moves");
    assert_eq!(
        durations(&mut worker, &doc),
        [timed[1], timed[0]],
        "the two swapped"
    );
    let longer = serde_json::json!({ "index": 0, "duration": 9.0 }).to_string();
    let refused = worker
        .run(&read, "animation.change", &[&longer])
        .expect_err("index 0 holds the other effect");
    assert!(is_stale(&refused), "{refused}");
    let listed =
        show::effects(&worker.values(&doc, show::ANIMATIONS).expect("reads")).expect("parses");
    assert!(
        listed.iter().all(|effect| effect.duration != 9.0),
        "{listed:?}"
    );
}

/// R27.29 round 4: a master view, without effects, reads.
#[test]
fn a_master_view_reads() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let (mut worker, doc) = loaded(&dir);
    worker
        .run(&doc, "master.edit", &[])
        .expect("the master view");
    let read = worker.now(&doc).expect("a read on the master");
    worker
        .run(&read, "object.deselect", &["false"])
        .expect("runs");
}
