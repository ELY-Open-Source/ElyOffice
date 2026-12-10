//! The numbers as typed decide Preview and Generate (GitHub #217).

use ely_gpui_component::theme::Theme;
use ely_office::prelude::*;
use gpui::{
    Entity, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext,
    VisualTestContext, Window,
};

use super::super::{Merge, Scope};
use crate::docs::Docs;
use crate::tests::{blank, docs, settle, text_of, type_into};

/// A window root that shows the merge panel alone.
struct Panel(Entity<Merge>);

impl Render for Panel {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        gpui::div().size_full().child(self.0.clone())
    }
}

fn frames(shown: &mut VisualTestContext) {
    // Frames past reduced motion's 1 ms folds.
    for _ in 0..3 {
        std::thread::sleep(std::time::Duration::from_millis(2));
        shown.update(|window, _| window.refresh());
        shown.run_until_parked();
    }
}

#[track_caller]
fn click(shown: &mut VisualTestContext, selector: &'static str) {
    frames(shown);
    let bounds = shown
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("no {selector}"));
    shown.simulate_click(bounds.center(), gpui::Modifiers::none());
    shown.run_until_parked();
}

/// Types `keys` at the end of the box `selector`.
fn type_in(shown: &mut VisualTestContext, selector: &'static str, keys: &str) {
    click(shown, selector);
    shown.simulate_keystrokes(&format!("end {keys}"));
    frames(shown);
}

/// A template with a Name field and three records.
struct Ready {
    cx: TestAppContext,
    docs: Entity<Docs>,
    merge: Entity<Merge>,
    shown: VisualTestContext,
    source: u64,
    _dir: tempfile::TempDir,
    out: std::path::PathBuf,
}

fn ready(scope: Scope) -> Option<Ready> {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let docs = docs(&mut cx, dir.path())?;
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let source = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "Dear ");
    cx.update(|app| docs.update(app, |docs, cx| docs.field_here("Name", cx)));
    let csv = dir.path().join("three.csv");
    std::fs::write(&csv, "Name\nAda\nGrace\nLin\n").expect("the csv writes");
    cx.update(|app| docs.update(app, |docs, cx| docs.take_csv(source, &csv, cx)));
    settle(&cx, |app| docs.read(app).merge.read(app).table.is_some());
    let merge = cx.update(|app| docs.read(app).merge.clone());
    cx.update(|app| merge.update(app, |merge, _| merge.scope = scope));
    let window = cx.add_window(|_, _| Panel(merge.clone()));
    let mut shown = VisualTestContext::from_window(window.into(), &cx);
    shown.update(|window, _| window.activate_window());
    frames(&mut shown);
    let out = dir.path().join("out");
    std::fs::create_dir(&out).expect("the folder");
    Some(Ready {
        cx,
        docs,
        merge,
        shown,
        source,
        _dir: dir,
        out,
    })
}

impl Ready {
    fn chosen(&mut self) -> Result<std::ops::RangeInclusive<usize>, &'static str> {
        let merge = self.merge.clone();
        self.cx.update(|app| merge.read(app).records(3, app))
    }

    /// True when the panel draws `selector`.
    fn shows(&mut self, selector: &'static str) -> bool {
        frames(&mut self.shown);
        self.shown.debug_bounds(selector).is_some()
    }

    /// Clicks Generate; true when it asked for a folder.
    fn generate(&mut self) -> bool {
        click(&mut self.shown, "doc-merge-generate");
        self.cx.did_prompt_for_paths()
    }

    fn target(&mut self, n: usize) -> std::path::PathBuf {
        let (docs, source) = (self.docs.clone(), self.source);
        let stem = self
            .cx
            .update(|app| docs.read(app).tab(source).expect("a tab").name.to_string());
        self.out.join(format!("{stem} {n}.docx"))
    }
}

#[test]
fn a_typed_range_reaches_generate_without_enter() {
    let Some(mut it) = ready(Scope::Range) else {
        return eprintln!("SKIP: no LOK build");
    };
    // At sidebar width each label stays by its box.
    it.shown
        .simulate_resize(gpui::size(gpui::px(320.), gpui::px(800.)));
    for (name, field) in [
        ("doc-merge-from-name", "doc-merge-from"),
        ("doc-merge-to-name", "doc-merge-to"),
    ] {
        assert!(it.shows(name), "{name} is drawn");
        let label = it.shown.debug_bounds(name).expect("a label");
        let input = it.shown.debug_bounds(field).expect("a box");
        assert!(
            input.size.width > gpui::px(40.),
            "{field} {input:?} is wide"
        );
        let middle = label.center().y;
        assert!(
            input.top() <= middle && middle <= input.bottom(),
            "{name} {label:?} sits by {field} {input:?}"
        );
    }
    type_in(&mut it.shown, "doc-merge-from", "backspace 2");
    assert_eq!(it.chosen(), Ok(2..=3));
    assert!(!it.shows("doc-merge-records-why"), "no reason shows");
    assert!(it.generate(), "Generate asks for a folder");
    let folder = it.out.clone();
    it.cx
        .simulate_path_prompt_response(move |_| Some(vec![folder]));
    let (first, last) = (it.target(1), it.target(3));
    let worker = it.cx.update(|app| it.docs.read(app).core.worker.clone());
    settle(&it.cx, |_| last.exists() && worker.try_lock().is_ok());
    assert!(!first.exists(), "the typed start, 2, holds");
    let second = it.target(2);
    assert!(text_of(&mut it.cx, &it.docs, &second).contains("Dear Grace"));
}

#[test]
fn numbers_outside_the_records_or_reversed_stop_generate() {
    let Some(mut it) = ready(Scope::Range) else {
        return eprintln!("SKIP: no LOK build");
    };
    // Each: a box, keys typed, why Generate stops.
    for (field, keys, why) in [
        ("doc-merge-to", "backspace 0", "doc.merge.bad_number"),
        ("doc-merge-to", "backspace", "doc.merge.bad_number"),
        ("doc-merge-to", "4", "doc.merge.bad_number"),
        ("doc-merge-from", "backspace 3", "doc.merge.reversed"),
    ] {
        type_in(&mut it.shown, field, keys);
        if field == "doc-merge-from" {
            type_in(&mut it.shown, "doc-merge-to", "backspace backspace 2");
        }
        assert_eq!(it.chosen(), Err(why), "{field} {keys}");
        assert!(it.shows("doc-merge-records-why"), "{field} {keys}: why");
        assert!(!it.generate(), "{field} {keys}: Generate stays off");
        if field == "doc-merge-to" {
            type_in(&mut it.shown, "doc-merge-to", "backspace backspace 3");
        }
    }
    assert_eq!(
        std::fs::read_dir(&it.out).expect("reads").count(),
        0,
        "nothing is written"
    );
}

#[test]
fn a_record_outside_the_data_stops_the_current_record() {
    let Some(mut it) = ready(Scope::Current) else {
        return eprintln!("SKIP: no LOK build");
    };
    type_in(&mut it.shown, "doc-merge-record", "backspace 7");
    assert_eq!(it.chosen(), Err("doc.merge.bad_number"));
    assert!(it.shows("doc-merge-record-why"), "the record says why");
    assert!(!it.shows("doc-merge-records-why"), "said once");
    assert!(!it.generate(), "Generate stays off");
    click(&mut it.shown, "doc-merge-preview");
    let tabs = it.cx.update(|app| super::tabs(app, &it.docs));
    assert_eq!(tabs, 1, "Preview stays off");
    type_in(&mut it.shown, "doc-merge-record", "backspace 2");
    assert_eq!(it.chosen(), Ok(2..=2));
    assert!(!it.shows("doc-merge-record-why"), "the reason goes");
}

#[test]
fn preview_reads_the_record_at_the_click() {
    let Some(mut it) = ready(Scope::Current) else {
        return eprintln!("SKIP: no LOK build");
    };
    frames(&mut it.shown);
    let preview = it
        .shown
        .debug_bounds("doc-merge-preview")
        .expect("a preview button");
    click(&mut it.shown, "doc-merge-record");
    let (position, modifiers) = (preview.center(), gpui::Modifiers::none());
    it.shown.simulate_event(gpui::MouseDownEvent {
        position,
        modifiers,
        button: gpui::MouseButton::Left,
        click_count: 1,
        first_mouse: false,
    });
    let merge = it.merge.clone();
    // A new number and the release with no frame between.
    it.shown.update(|window, cx| {
        let numbers = merge.read(cx).numbers.as_ref().expect("drawn");
        let record = numbers.record.clone();
        record.update(cx, |input, cx| input.set_text("7", cx));
        let up = gpui::MouseUpEvent {
            position,
            modifiers,
            button: gpui::MouseButton::Left,
            click_count: 1,
        };
        window.dispatch_event(gpui::PlatformInput::MouseUp(up), cx);
    });
    it.shown.run_until_parked();
    assert_eq!(it.chosen(), Err("doc.merge.bad_number"), "7 is in the box");
    // Then a good preview; a stale one opens first.
    type_in(&mut it.shown, "doc-merge-record", "backspace 2");
    click(&mut it.shown, "doc-merge-preview");
    let (docs, source) = (it.docs.clone(), it.source);
    let name = it.cx.update(|app| {
        let template = docs.read(app).tab(source).expect("a tab").name.to_string();
        Docs::text(
            app,
            "doc.merge.preview_name",
            &[("name", &template), ("n", "2")],
        )
    });
    settle(&it.cx, |app| {
        docs.read(app).core.tabs.iter().any(|tab| tab.name == name)
    });
    let tabs = it.cx.update(|app| super::tabs(app, &docs));
    assert_eq!(tabs, 2, "only record 2 is previewed");
}
