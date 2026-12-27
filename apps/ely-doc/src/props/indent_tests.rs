//! The first-line field against the real control (#76).

use ely_office::panel::Panel as _;
use ely_office::prelude::*;
use gpui::{
    Entity, IntoElement, ParentElement as _, Render, TestAppContext, VisualTestContext, Window,
};

use super::Props;
use super::paragraph::FIRST_LINE;
use crate::docs::Docs;
use crate::tests::{docs, settle, settled, text_of, with_window, written};

/// A window root that shows the field alone.
struct Field(Entity<Props>);

impl Render for Field {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        self.0.update(cx, |props, cx| props.first_line_field(cx))
    }
}

/// Two paragraphs; the first takes `indent`.
fn two(indent: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
 xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:style style:name="P" style:family="paragraph">
 <style:paragraph-properties {indent}/>
 </style:style></office:automatic-styles>
 <office:body><office:text><text:p text:style-name="P">中文首行</text:p><text:p>中文排版</text:p></office:text></office:body>
</office:document>"#
    )
}

/// The panel on a document whose first paragraph has `indent`.
fn opened(
    cx: &mut TestAppContext,
    dir: &std::path::Path,
    indent: &str,
) -> Option<(Entity<Docs>, Entity<Props>)> {
    let docs = docs(cx, dir)?;
    cx.update(ely_gpui_component::init_for_tests);
    let path = dir.join("indent.fodt");
    std::fs::write(&path, two(indent)).expect("writes");
    with_window(cx, &docs, |docs, _, cx| docs.open_file(path.clone(), cx));
    settle(cx, |app| docs.read(app).core.active().is_some());
    settled(cx, &docs);
    let props = super::tests::panel(cx, &docs);
    Some((docs, props))
}

/// Focuses the field, presses `key` if any, leaves it.
fn visit(shown: &mut VisualTestContext, key: Option<&str>) {
    shown.update(|window, cx| window.focus_next(cx));
    // Typed text goes to the handler a paint registers.
    shown.update(|window, cx| window.draw(cx).clear(cx));
    if let Some(key) = key {
        shown.simulate_keystrokes(key);
    }
    shown.update(|window, cx| window.blur(cx));
    // Focus events go out with the next paint.
    shown.update(|window, cx| window.draw(cx).clear(cx));
    shown.run_until_parked();
}

#[test]
fn leaving_the_field_untyped_keeps_the_indent_and_its_unit() {
    // The indent, its state, a key, the state after it.
    let cases = [
        (r#"fo:text-indent="1cm""#, "56700,twip", "3", "300,ic"),
        (
            r#"fo:text-indent="0cm" loext:text-indent="2em""#,
            "200,em",
            "3",
            "300,ic",
        ),
        (
            r#"fo:text-indent="0cm" loext:text-indent="1.25ic""#,
            "125,ic",
            "backspace",
            "120,ic",
        ),
        // Past what the field takes: shown as a hint, kept.
        (
            r#"fo:text-indent="0cm" loext:text-indent="25ic""#,
            "2500,ic",
            "3",
            "300,ic",
        ),
    ];
    for (indent, held, key, after) in cases {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some((_docs, props)) = opened(&mut cx, dir.path(), indent) else {
            return eprintln!("SKIP: no LOK build");
        };
        let state = |app: &gpui::App| props.read(app).state(FIRST_LINE, app);
        settle(&cx, |app| state(app).as_deref() == Some(held));
        let window = cx.add_window(|_, _| Field(props.clone()));
        let mut shown = VisualTestContext::from_window(window.into(), &cx);
        shown.update(|window, _| window.activate_window());
        visit(&mut shown, None);
        // The same visit with a key pressed does change it.
        visit(&mut shown, Some(key));
        settle(&cx, |app| state(app).as_deref() == Some(after));
        // One step back: the file's own indent.
        cx.update(|app| props.update(app, |props, cx| props.run("edit.undo", &[], cx)));
        settle(&cx, |app| state(app).as_deref() != Some(after));
        assert_eq!(
            cx.update(|app| state(app)).as_deref(),
            Some(held),
            "{indent}: the visit alone changed it too"
        );
    }
}

#[test]
fn a_redo_out_of_a_mixed_selection_shows_the_indent_again() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, props)) = opened(
        &mut cx,
        dir.path(),
        r#"fo:text-indent="0cm" loext:text-indent="2ic""#,
    ) else {
        return eprintln!("SKIP: no LOK build");
    };
    let run = |cx: &mut TestAppContext, id: &str, values: &[&str]| {
        cx.update(|app| props.update(app, |props, cx| props.run(id, values, cx)))
    };
    let state = |app: &gpui::App, uno: &str| props.read(app).state(uno, app);
    let indent = |app: &gpui::App| state(app, FIRST_LINE);
    settle(&cx, |app| indent(app).as_deref() == Some("200,ic"));
    run(&mut cx, "edit.select_all", &[]);
    settle(&cx, |app| indent(app).as_deref() == Some(ely_lok::MIXED));
    run(&mut cx, "paragraph.first_line", &["-150"]);
    settle(&cx, |app| indent(app).as_deref() == Some("-150,ic"));
    run(&mut cx, "edit.undo", &[]);
    settle(&cx, |app| indent(app).as_deref() == Some(ely_lok::MIXED));
    run(&mut cx, "edit.redo", &[]);
    // The value the kernel sent before the mixed state.
    settle(&cx, |app| indent(app).as_deref() == Some("-150,ic"));
    let id = cx.update(|app| docs.read(app).core.active().expect("a tab"));
    let saved = dir.path().join("redo.odt");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, saved.clone(), None, window, cx)
    });
    written(&cx, &saved, None);
    let flat = text_of(&mut cx, &docs, &saved);
    assert!(
        flat.contains(r#"loext:text-indent="-1.5ic""#)
            && !flat.contains(r#"loext:text-indent="2ic""#),
        "the redo did not reach the file"
    );
}

/// A window root that shows the line spacing row alone.
struct Spacing(Entity<Props>);

impl Render for Spacing {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        self.0.update(cx, |props, cx| props.custom_line_spacing(cx))
    }
}

/// Picking "at least" applies it; leaving the field does not.
#[test]
fn picking_a_line_spacing_way_applies_it() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, props)) = opened(&mut cx, dir.path(), r#"fo:line-height="130%""#) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let spacing = |app: &gpui::App| props.read(app).state(".uno:LineSpacing", app);
    settle(&cx, |app| spacing(app).as_deref() == Some("0,130"));
    let (_, shown) = cx.add_window_view(|_, _| Spacing(props.clone()));
    shown.update(|window, cx| window.draw(cx).clear(cx));
    shown.update(|window, cx| window.focus_next(cx));
    for key in ["enter", "down", "enter"] {
        shown.simulate_keystrokes(key);
        shown.run_until_parked();
    }
    settle(&cx, |app| spacing(app).as_deref() == Some("1,494"));
    settled(&cx, &docs);
}

/// A root that shows the left indent and spacing alone.
struct Sides(Entity<Props>);

impl Render for Sides {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        self.0.update(cx, |props, cx| {
            gpui::div()
                .child(props.direct_indent_field("left", "doc.props.indent_left", Some(11907), cx))
                .child(props.custom_line_spacing(cx))
                .child(props.spacing(false, cx))
        })
    }
}

/// Values past what the fields offer: leaving one keeps them.
#[test]
fn leaving_a_field_keeps_a_value_past_its_limits() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let wide = r#"fo:margin-left="21cm" fo:line-height="1200%" fo:margin-top="12cm""#;
    let Some((docs, props)) = opened(&mut cx, dir.path(), wide) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let state = |app: &gpui::App, uno: &str| props.read(app).state(uno, app);
    settle(&cx, |app| {
        state(app, super::paragraph::PARA_INDENT).is_some_and(|s| s.starts_with("119"))
            && state(app, ".uno:LineSpacing").as_deref() == Some("0,1200")
            && state(app, super::paragraph::SPACING).is_some_and(|s| s.starts_with("12000"))
    });
    let refused = refusals(&mut cx, &props);
    let (_, shown) = cx.add_window_view(|_, _| Sides(props.clone()));
    shown.update(|window, _| window.activate_window());
    shown.update(|window, cx| window.draw(cx).clear(cx));
    // Through every stop and round again.
    for _ in 0..12 {
        visit_next(shown);
    }
    settled(&cx, &docs);
    let clean = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("the tab");
        tab.view.read(app).edited()
    });
    assert_eq!(clean, 0, "no field wrote anything");
    assert_eq!(refused.get(), 0, "no field tried to");
    assert!(cx.update(|app| props.read(app).pending.is_empty()));
}

/// Counts the errors the panel reports.
fn refusals(cx: &mut TestAppContext, props: &Entity<Props>) -> std::rc::Rc<std::cell::Cell<u32>> {
    let count = std::rc::Rc::new(std::cell::Cell::new(0));
    let seen = count.clone();
    cx.update(|app| {
        app.subscribe(props, move |_, _: &ely_lok::LokError, _| {
            seen.set(seen.get() + 1)
        })
    })
    .detach();
    count
}

/// A pair the command refuses leaves no value behind.
#[test]
fn a_refused_spacing_is_not_shown_as_set() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_docs, props)) = opened(&mut cx, dir.path(), r#"fo:margin-top="1cm""#) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let spacing = |app: &gpui::App| props.read(app).pair(super::paragraph::SPACING, app);
    settle(&cx, |app| spacing(app).is_some_and(|pair| pair.0 == 1000));
    let refused = refusals(&mut cx, &props);
    let set = |cx: &mut TestAppContext, twips: i32| {
        cx.update(|app| props.update(app, |props, cx| props.set_spacing(false, twips, cx)))
    };
    set(&mut cx, 70_000);
    assert_eq!(refused.get(), 1);
    assert_eq!(cx.update(|app| spacing(app)).map(|pair| pair.0), Some(1000));
    // More than the field offers, within what the kernel holds.
    set(&mut cx, 6_804);
    settle(&cx, |app| {
        props.read(app).pending.is_empty() && spacing(app).is_some_and(|pair| pair.0 > 11_990)
    });
    assert_eq!(refused.get(), 1);
}

/// A new value past the usual limits is taken too.
#[test]
fn a_line_spacing_past_the_limits_takes_a_new_value() {
    for (held, state, keys, after) in [
        (r#"fo:line-height="1200%""#, "0,1200", "1 0", "0,1000"),
        (
            r#"style:line-height-at-least="400pt""#,
            "1,1411",
            "3 0 0",
            "1,1058",
        ),
        (r#"fo:line-height="400pt""#, "3,1411", "3 0 0", "3,1058"),
    ] {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some((_docs, props)) = opened(&mut cx, dir.path(), held) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let spacing = |app: &gpui::App| props.read(app).state(".uno:LineSpacing", app);
        settle(&cx, |app| {
            spacing(app).is_some_and(|now| now.starts_with(state))
        });
        let (_, shown) = cx.add_window_view(|_, _| Spacing(props.clone()));
        shown.update(|window, _| window.activate_window());
        shown.update(|window, cx| window.draw(cx).clear(cx));
        visit_next(shown);
        visit_next(shown);
        shown.simulate_keystrokes(ely_gpui_component::secondary!("a"));
        shown.simulate_keystrokes(keys);
        shown.update(|window, cx| window.blur(cx));
        shown.update(|window, cx| window.draw(cx).clear(cx));
        shown.run_until_parked();
        settle(&cx, |app| {
            spacing(app).is_some_and(|now| now.starts_with(after))
        });
    }
}

/// Moves on to the next stop and paints it.
fn visit_next(shown: &mut VisualTestContext) {
    shown.update(|window, cx| window.focus_next(cx));
    shown.update(|window, cx| window.draw(cx).clear(cx));
    shown.run_until_parked();
}
