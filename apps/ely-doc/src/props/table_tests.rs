//! The table group's borders and alignment, clicked (GitHub #279).

use ely_gpui_component::{data_display::PropertyGrid, theme::Theme};
use ely_office::panel::Panel as _;
use ely_office::prelude::*;
use gpui::{
    Entity, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext,
    VisualTestContext, Window,
};

use super::Props;
use super::bar_tests::{click, typed};
use super::tests::{panel, run};
use crate::docs::Docs;
use crate::menu::tests::{Host, caret, right_click};
use crate::tests::{settle, settled, text_of, with_window, written};

/// A window root that shows the table group alone.
struct Shown(Entity<Props>);

impl Render for Shown {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let group = self.0.update(cx, |props, cx| props.table_group(cx));
        gpui::div()
            .size_full()
            .child(PropertyGrid::new("table-group").group(group))
    }
}

/// A table of two by two, the caret in it.
fn insert(cx: &mut TestAppContext, docs: &Entity<Docs>) {
    with_window(cx, docs, |docs, _, cx| {
        let over =
            crate::status::asked::open_over(docs, cx, |over| crate::actions::Dialog::Table {
                columns: 2.0,
                rows: 2.0,
                over,
            });
        docs.insert_table(2.0, 2.0, &over, cx)
    });
}

#[test]
fn a_picked_line_waits_for_a_preset_and_alignment_lights_up() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, _)) = typed(&mut cx, dir.path(), "Table") else {
        return eprintln!("SKIP: no LOK build");
    };
    let props = panel(&mut cx, &docs);
    insert(&mut cx, &docs);
    let is_on =
        |app: &gpui::App, uno: &str| props.read(app).state(uno, app).as_deref() == Some("true");
    settle(&cx, |app| is_on(app, ".uno:CellVertTop"));
    settled(&cx, &docs);
    let (id, view) = cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        (tab.id, tab.view.clone())
    });
    let (_, shown) = cx.add_window_view(|_, _| Shown(props.clone()));
    shown.update(|window, _| window.activate_window());

    click(shown, "table.format.borders_outer");
    settled(shown, &docs);
    let before = shown.update(|_, app| view.read(app).edited());
    run(shown, &props, "table.select", &[]);
    click(shown, "doc-table-line-style");
    shown.simulate_keystrokes("down down enter");
    settled(shown, &docs);
    let after = shown.update(|_, app| view.read(app).edited());
    assert_eq!(after, before, "picking cells and a line draws nothing yet");
    for button in ["table.format.borders_inner_v", "table.vert_center"] {
        click(shown, button);
        settled(shown, &docs);
    }
    settle(shown, |app| is_on(app, ".uno:CellVertCenter"));

    let path = dir.path().join("table.docx");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    let text = text_of(&mut cx, &docs, &path);
    assert!(
        text.contains("solid #000000"),
        "the outer edges keep theirs"
    );
    assert!(
        text.contains("dashed #000000"),
        "the inner edge takes the picked line"
    );
    assert!(
        text.contains("style:vertical-align=\"middle\""),
        "the cell is centered"
    );
}

/// GitHub #291: picked from the context menu, then the panel.
#[test]
fn a_table_style_is_picked_shown_and_kept_in_a_docx() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = crate::tests::docs(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let id = crate::tests::blank(&mut cx, &docs);
    let props = panel(&mut cx, &docs);
    insert(&mut cx, &docs);
    settled(&cx, &docs);
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    let is = |app: &gpui::App, name: &str| {
        props.read(app).state(".uno:TableStyle", app).as_deref() == Some(name)
    };

    let window = cx.add_window(|_, _| Host(docs.clone(), view.clone()));
    let mut page = VisualTestContext::from_window(window.into(), &cx);
    let (_, shown) = cx.add_window_view(|_, _| Shown(props.clone()));
    for (row, picked, next) in [
        (
            "menu-row-Default Table Style",
            "Default Table Style",
            "Academic",
        ),
        ("menu-row-Box List Blue", "Box List Blue", "Box List Green"),
    ] {
        let cell = caret(&mut page, &view);
        right_click(&mut page, &docs, cell, ely_lok::menu::Target::Table);
        click(&mut page, "menu-row-Table Style");
        click(&mut page, row);
        settle(&page, |app| is(app, picked));
        settled(&page, &docs);

        shown.update(|window, _| window.activate_window());
        click(shown, "doc-props-table-style");
        // Opens on the current style; down is the next.
        shown.simulate_keystrokes("down enter");
        settle(shown, |app| is(app, next));
        settled(shown, &docs);
    }

    let path = dir.path().join("styled.docx");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    let text = text_of(&mut cx, &docs, &path);
    assert!(
        text.contains("fo:background-color=\"#009353\""),
        "it is green"
    );
}
