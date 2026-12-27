//! Insert text box and basic shapes (DOC-08).

use gpui::{Context, Div, InteractiveElement as _, Menu, MenuItem, Window, actions};

use crate::docs::Docs;

actions!(
    doc,
    [
        InsertTextBox,
        InsertRectangle,
        InsertRoundedRectangle,
        InsertEllipse,
        InsertTriangle,
        InsertRightTriangle,
        InsertDiamond,
        InsertParallelogram,
        InsertHexagon,
        InsertCross,
        InsertLine,
        InsertArrow
    ]
);

/// The Insert menu's drawing rows.
pub fn items(cx: &gpui::App) -> Vec<MenuItem> {
    let label = |key: &str| Docs::text(cx, key, &[]);
    vec![
        MenuItem::action(label("doc.insert.text_box"), InsertTextBox),
        MenuItem::submenu(Menu::new(label("doc.insert.shape")).items([
            MenuItem::action(label("doc.insert.rectangle"), InsertRectangle),
            MenuItem::action(label("doc.insert.round_rectangle"), InsertRoundedRectangle),
            MenuItem::action(label("doc.insert.ellipse"), InsertEllipse),
            MenuItem::action(label("doc.insert.triangle"), InsertTriangle),
            MenuItem::action(label("doc.insert.right_triangle"), InsertRightTriangle),
            MenuItem::action(label("doc.insert.diamond"), InsertDiamond),
            MenuItem::action(label("doc.insert.parallelogram"), InsertParallelogram),
            MenuItem::action(label("doc.insert.hexagon"), InsertHexagon),
            MenuItem::action(label("doc.insert.cross"), InsertCross),
            MenuItem::separator(),
            MenuItem::action(label("doc.insert.line"), InsertLine),
            MenuItem::action(label("doc.insert.arrow"), InsertArrow),
        ])),
    ]
}

/// Binds each row on the window root.
pub fn bind(root: Div, cx: &mut Context<Docs>) -> Div {
    root.on_action(cx.listener(Docs::on_text_box))
        .on_action(cx.listener(Docs::on_rectangle))
        .on_action(cx.listener(Docs::on_rounded_rectangle))
        .on_action(cx.listener(Docs::on_ellipse))
        .on_action(cx.listener(Docs::on_triangle))
        .on_action(cx.listener(Docs::on_right_triangle))
        .on_action(cx.listener(Docs::on_diamond))
        .on_action(cx.listener(Docs::on_parallelogram))
        .on_action(cx.listener(Docs::on_hexagon))
        .on_action(cx.listener(Docs::on_cross))
        .on_action(cx.listener(Docs::on_line))
        .on_action(cx.listener(Docs::on_arrow))
}

impl Docs {
    pub(crate) fn on_text_box(
        &mut self,
        _: &InsertTextBox,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_active("draw.text_box", &["true"], cx);
    }

    pub(crate) fn on_rectangle(
        &mut self,
        _: &InsertRectangle,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_active("draw.shape", &["rectangle", "true"], cx);
    }

    pub(crate) fn on_rounded_rectangle(
        &mut self,
        _: &InsertRoundedRectangle,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_active("draw.shape", &["round-rectangle", "true"], cx);
    }

    pub(crate) fn on_ellipse(&mut self, _: &InsertEllipse, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("draw.shape", &["ellipse", "true"], cx);
    }

    pub(crate) fn on_triangle(
        &mut self,
        _: &InsertTriangle,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_active("draw.shape", &["isosceles-triangle", "true"], cx);
    }

    pub(crate) fn on_right_triangle(
        &mut self,
        _: &InsertRightTriangle,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_active("draw.shape", &["right-triangle", "true"], cx);
    }

    pub(crate) fn on_diamond(&mut self, _: &InsertDiamond, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("draw.shape", &["diamond", "true"], cx);
    }

    pub(crate) fn on_parallelogram(
        &mut self,
        _: &InsertParallelogram,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_active("draw.shape", &["parallelogram", "true"], cx);
    }

    pub(crate) fn on_hexagon(&mut self, _: &InsertHexagon, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("draw.shape", &["hexagon", "true"], cx);
    }

    pub(crate) fn on_cross(&mut self, _: &InsertCross, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("draw.shape", &["cross", "true"], cx);
    }

    pub(crate) fn on_line(&mut self, _: &InsertLine, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("draw.line", &[], cx);
    }

    pub(crate) fn on_arrow(&mut self, _: &InsertArrow, _: &mut Window, cx: &mut Context<Self>) {
        self.run_active("draw.arrow", &[], cx);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn shapes_sit_in_their_own_submenu() {
        let cx = gpui::TestAppContext::single();
        cx.update(ely_gpui_component::init_for_tests);
        cx.update(|cx| {
            ely_ui::settings::install_defaults(cx);
            ely_ui::i18n::install_as("en-US", cx);
            let shape = crate::docs::Docs::text(cx, "doc.insert.shape", &[]);
            let items = super::items(cx);
            assert!(
                matches!(&items[0], gpui::MenuItem::Action { .. }),
                "text box first"
            );
            let shapes = items.iter().find_map(|item| match item {
                gpui::MenuItem::Submenu(menu) if menu.name == shape => Some(
                    menu.items
                        .iter()
                        .filter(|entry| matches!(entry, gpui::MenuItem::Action { .. }))
                        .count(),
                ),
                _ => None,
            });
            assert_eq!(shapes, Some(11), "nine basic shapes plus line and arrow");
        });
    }

    #[test]
    fn shapes_and_special_characters_round_trip_through_docx() {
        use crate::insert::{InsertLineBreak, InsertNonBreakingHyphen, InsertSoftHyphen};
        use ely_gpui_component::secondary;
        use ely_office::prelude::*;
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = gpui::TestAppContext::single();
        let Some((docs, mut shown)) = crate::props::bar_tests::typed(&mut cx, dir.path(), "One")
        else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let id = cx.update(|app| docs.read(app).active_tab().expect("open").id);
        shown.simulate_keystrokes(secondary!("shift-space"));
        crate::tests::type_into(&mut cx, &docs, "two");
        shown.dispatch_action(InsertNonBreakingHyphen);
        crate::tests::type_into(&mut cx, &docs, "three");
        shown.dispatch_action(InsertSoftHyphen);
        crate::tests::type_into(&mut cx, &docs, "four");
        shown.dispatch_action(InsertLineBreak);
        crate::tests::type_into(&mut cx, &docs, "Line2");
        // In the find box the chord is the box's.
        shown.simulate_keystrokes(secondary!("f"));
        crate::props::bar_tests::frames(&mut shown);
        shown.simulate_keystrokes(secondary!("shift-space"));
        shown.simulate_keystrokes("escape");
        crate::props::bar_tests::frames(&mut shown);
        shown.dispatch_action(super::InsertRoundedRectangle);
        shown.dispatch_action(super::InsertDiamond);
        shown.dispatch_action(super::InsertArrow);
        crate::tests::settled(&cx, &docs);
        let path = dir.path().join("shapes_marks.docx");
        crate::tests::with_window(&mut cx, &docs, |docs, window, cx| {
            docs.write_as(id, path.clone(), None, window, cx);
        });
        crate::tests::written(&cx, &path, None);
        let flat = crate::tests::text_of(&mut cx, &docs, &path);
        assert!(flat.contains("<text:line-break/>"), "line break survives");
        assert_eq!(flat.matches('\u{00a0}').count(), 1, "one nbsp survives");
        assert!(flat.contains('\u{2011}'), "non-breaking hyphen survives");
        assert!(flat.contains('\u{00ad}'), "optional hyphen survives");
        assert!(
            flat.contains("ooxml-roundRect") || flat.contains("round-rectangle"),
            "rounded rectangle survives: {flat}"
        );
        assert!(
            flat.contains("ooxml-diamond") || flat.contains("diamond"),
            "diamond survives: {flat}"
        );
        assert!(flat.contains("<draw:line "), "arrow survives");
    }

    #[test]
    fn chords_break_the_page_and_ask_for_a_link() {
        use ely_gpui_component::secondary;
        use ely_office::prelude::*;
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = gpui::TestAppContext::single();
        let Some((docs, mut shown)) = crate::props::bar_tests::typed(&mut cx, dir.path(), "One")
        else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let pages = |app: &gpui::App| {
            let view = &docs.read(app).active_tab().expect("open").view;
            view.read(app).pages().len()
        };
        assert_eq!(cx.update(|app| pages(app)), 1);
        shown.simulate_keystrokes(secondary!("enter"));
        crate::tests::settle(&cx, |app| pages(app) == 2);
        crate::tests::settled(&cx, &docs);
        shown.simulate_keystrokes(secondary!("k"));
        crate::tests::settle(&cx, |app| {
            matches!(
                docs.read(app).dialog,
                Some(crate::actions::Dialog::Link { .. })
            )
        });
    }
}
