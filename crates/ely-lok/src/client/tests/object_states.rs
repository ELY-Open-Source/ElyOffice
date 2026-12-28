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

/// Waits until every state in `want` is as given.
fn reports(worker: &mut Worker, doc: &Doc, from: &Events, want: &[(&str, &str)]) -> Events {
    let seen = poll_until(worker, doc, from, HANG, |seen| {
        want.iter()
            .all(|(uno, value)| state(seen, uno) == Some(*value))
    });
    for (uno, value) in want {
        assert_eq!(state(&seen, uno), Some(*value), "{uno}");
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
fn a_picture_reports_its_turns_and_wrap() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    let blue = super::layout::png(dir.path(), "blue.png", [0, 0, 255, 255]);
    click(&mut worker, &doc, 150, 150);
    run(&mut worker, &doc, "image.insert", &[&blue]);
    reports(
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
        &Events::default(),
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
