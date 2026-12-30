use super::input::open;
use super::*;

/// The latest value of `uno` seen so far.
fn state<'a>(seen: &'a Events, uno: &str) -> Option<&'a str> {
    seen.states
        .iter()
        .rev()
        .find(|(name, _)| name == uno)
        .map(|(_, value)| value.as_str())
}

fn run(worker: &mut Worker, doc: &Doc, id: &str, values: &[&str]) {
    worker
        .run(doc, id, values)
        .unwrap_or_else(|error| panic!("{id}: {error}"));
}

/// Waits for `want`; a state is sent once per change.
fn reports(worker: &mut Worker, doc: &Doc, from: &Events, want: &[(&str, &str)]) -> Events {
    let last = |seen: &Events, uno: &str| {
        state(seen, uno)
            .or_else(|| state(from, uno))
            .map(str::to_owned)
    };
    let seen = poll_until(worker, doc, from, HANG, |seen| {
        want.iter()
            .all(|(uno, value)| last(seen, uno).as_deref() == Some(*value))
    });
    for (uno, value) in want {
        assert_eq!(last(&seen, uno).as_deref(), Some(*value), "{uno}");
    }
    seen
}

#[test]
fn a_shape_reports_its_line_and_transparency() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    run(&mut worker, &doc, "draw.shape", &["rectangle", "true"]);
    let drawn = reports(
        &mut worker,
        &doc,
        &Events::default(),
        &[
            (".uno:FillTransparence", "0"),
            (".uno:FlipHorizontal", "false"),
            (".uno:FlipVertical", "false"),
        ],
    );
    assert_ne!(state(&drawn, ".uno:RotateLeft"), Some("enabled"));
    run(&mut worker, &doc, "object.line_width", &["176"]);
    run(&mut worker, &doc, "object.transparency", &["40"]);
    reports(
        &mut worker,
        &doc,
        &drawn,
        &[(".uno:LineWidth", "176"), (".uno:FillTransparence", "40")],
    );
}

#[test]
fn a_line_is_as_wide_as_asked() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    run(&mut worker, &doc, "draw.shape", &["rectangle", "true"]);
    run(&mut worker, &doc, "object.line_width", &["1000"]);
    let flat = super::input::saved(&dir, &mut worker, &doc, "wide.fodt");
    let inches = flat
        .split("svg:stroke-width=\"")
        .nth(1)
        .and_then(|rest| rest.split("in\"").next())
        .and_then(|width| width.parse::<f64>().ok())
        .expect("a width in inches");
    assert!((inches * 2540.0 - 1000.0).abs() < 2.0, "{inches} in");
}

#[test]
fn a_picture_reports_its_turns_and_wrap() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    let blue = super::layout::png(dir.path(), "blue.png", [0, 0, 255, 255]);
    click(&mut worker, &doc, 150, 150);
    run(&mut worker, &doc, "image.insert", &[&blue]);
    let placed = reports(
        &mut worker,
        &doc,
        &Events::default(),
        &[
            (".uno:RotateLeft", "enabled"),
            (".uno:RotateRight", "enabled"),
            (".uno:RotateReset", "disabled"),
            (".uno:FlipHorizontal", "false"),
            (".uno:FlipVertical", "false"),
        ],
    );
    run(&mut worker, &doc, "image.anchor_paragraph", &[]);
    run(&mut worker, &doc, "image.wrap_through", &[]);
    reports(
        &mut worker,
        &doc,
        &placed,
        &[
            (".uno:WrapThrough", "true"),
            (".uno:WrapThroughTransparent", "false"),
        ],
    );
}

#[test]
fn a_table_reports_its_style_alignment_and_conversions() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    let outside = reports(
        &mut worker,
        &doc,
        &Events::default(),
        &[
            (".uno:TableStyle", ""),
            (".uno:ConvertTableToText", "disabled"),
            (".uno:ConvertTextToTable", "disabled"),
        ],
    );
    run(&mut worker, &doc, "table.insert", &["2", "2"]);
    let inside = reports(
        &mut worker,
        &doc,
        &outside,
        &[
            (".uno:CellVertTop", "true"),
            (".uno:CellVertCenter", "false"),
            (".uno:CellVertBottom", "false"),
            (".uno:ConvertTableToText", "enabled"),
        ],
    );
    run(
        &mut worker,
        &doc,
        "format.style",
        &["Box List Blue", "TableStyles"],
    );
    reports(
        &mut worker,
        &doc,
        &inside,
        &[(".uno:TableStyle", "Box List Blue")],
    );
}

/// GitHub #282: each is one undo step, in the file.
#[test]
fn a_picture_turns_and_flips_in_one_step_each() {
    use super::analysis::steps;
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    let blue = super::layout::png(dir.path(), "blue.png", [0, 0, 255, 255]);
    click(&mut worker, &doc, 150, 150);
    run(&mut worker, &doc, "image.insert", &[&blue]);
    run(&mut worker, &doc, "image.anchor_paragraph", &[]);
    let mut before = steps(&mut worker, &doc);
    for (id, mark, lands) in [
        ("image.wrap_behind", "run-through=\"background\"", true),
        ("image.flip_h", "mirror=\"horizontal\"", true),
        ("image.flip_v", "mirror=\"horizontal vertical\"", true),
        ("image.rotate_right", "rotate (", true),
        ("image.rotate_reset", "rotate (", false),
        ("image.rotate_left", "rotate (", true),
    ] {
        super::jumps::after(&mut worker, &doc, &Events::default());
        run(&mut worker, &doc, id, &[]);
        let after = steps(&mut worker, &doc);
        assert_eq!(after, before + 1, "{id} is one step");
        before = after;
        let flat = super::input::saved(&dir, &mut worker, &doc, "turned.fodt");
        assert_eq!(flat.contains(mark), lands, "{id}: {mark}");
    }
}
