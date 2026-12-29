//! The table group's borders and alignment, clicked as drawn (GitHub #279).

use ely_gpui_component::data_display::PropertyGrid;
use ely_office::panel::Panel as _;
use ely_office::prelude::*;
use gpui::{Entity, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext, Window};

use super::Props;
use super::bar_tests::{click, typed};
use super::tests::{panel, run};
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

#[test]
fn a_picked_line_waits_for_a_preset_and_alignment_lights_up() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, _)) = typed(&mut cx, dir.path(), "Table") else {
        return eprintln!("SKIP: no LOK build");
    };
    let props = panel(&mut cx, &docs);
    with_window(&mut cx, &docs, |docs, _, cx| {
        let over =
            crate::status::asked::open_over(docs, cx, |over| crate::actions::Dialog::Table {
                columns: 2.0,
                rows: 2.0,
                over,
            });
        docs.insert_table(2.0, 2.0, &over, cx)
    });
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
