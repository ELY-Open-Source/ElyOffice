//! The user picks what draws a missing font (#264).

use ely_office::prelude::*;
use ely_ui::settings::fonts;
use gpui::{Entity, TestAppContext, VisualTestContext};

use crate::{
    actions::Dialog,
    docs::Docs,
    tests::{docs, settle, settled, with_window},
};

/// Lacks two fonts, so the dialog draws two rows.
const LACKED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text"><office:font-face-decls><style:font-face style:name="F" svg:font-family="&apos;Ely Nobody&apos;"/><style:font-face style:name="G" svg:font-family="&apos;Ely Somebody&apos;"/></office:font-face-decls><office:styles><style:default-style style:family="paragraph"><style:text-properties style:font-name="F"/></style:default-style></office:styles><office:automatic-styles><style:style style:name="T1" style:family="text"><style:text-properties style:font-name="G"/></style:style></office:automatic-styles><office:body><office:text><text:p>word <text:span text:style-name="T1">other</text:span></text:p></office:text></office:body></office:document>"#;

/// Draws the open dialog.
struct Shown(Entity<Docs>);

impl gpui::Render for Shown {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement as _, Styled as _};
        let dialog = self
            .0
            .update(cx, |docs, cx| docs.dialog_element(window, cx));
        gpui::div().size_full().children(dialog)
    }
}

#[test]
fn a_picked_stand_in_is_saved_and_named_until_automatic_again() {
    ely_platform::test_root();
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(|app| {
        ely_gpui_component::init_for_tests(app);
        ely_ui::install_theme(app);
    });
    let path = dir.path().join("lacked.fodt");
    std::fs::write(&path, LACKED).expect("the file writes");
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.open_file(path.clone(), cx)
    });
    settle(&cx, |app| docs.read(app).stand_ins(app).is_some());
    settled(&cx, &docs);
    let said = |cx: &TestAppContext| cx.update(|app| docs.read(app).stand_ins(app));
    let drawn = said(&cx).expect("a missing font");
    for font in ["Ely Nobody", "Ely Somebody"] {
        assert!(drawn.contains(&format!("{font} (shown in ")), "{drawn}");
    }
    cx.update(|app| docs.update(app, |docs, cx| docs.ask_fonts(cx)));
    assert!(cx.update(|app| matches!(docs.read(app).dialog, Some(Dialog::Fonts { .. }))));
    let saved = |family: Option<&'static str>, cx: &TestAppContext| {
        cx.update(|app| docs.update(app, |docs, cx| docs.font_picked("Ely Nobody", family, cx)));
        settle(cx, |app| {
            let kept = &ely_ui::settings::current(app).font_picks;
            kept.get("Ely Nobody").map(String::as_str) == family
        });
    };
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            let tab = docs.active_tab().expect("a tab");
            let (view, doc) = (tab.view.clone(), tab.doc.clone());
            docs.props
                .update(cx, |props, cx| props.show(Some((&view, &doc)), cx));
        })
    });
    // Picked in the dialog, by typing its name.
    let shown = docs.clone();
    let window = cx.add_window(|_, _| Shown(shown));
    let mut drawn = VisualTestContext::from_window(window.into(), &cx);
    drawn.run_until_parked();
    settle(&cx, |app| {
        !docs.read(app).props.read(app).fonts().is_empty()
    });
    drawn.update(|window, _| window.refresh());
    drawn.run_until_parked();
    let field = drawn
        .debug_bounds("doc-fonts-list Ely Nobody")
        .expect("the font's list is drawn");
    drawn.simulate_click(field.center(), gpui::Modifiers::none());
    drawn.simulate_keystrokes("secondary-a");
    drawn.simulate_input("Liberation Mono");
    drawn.simulate_keystrokes("enter");
    settle(&cx, |app| {
        let kept = &ely_ui::settings::current(app).font_picks;
        kept.get("Ely Nobody").map(String::as_str) == Some("Liberation Mono")
    });
    let named = said(&cx).expect("a missing font");
    let shown = "Ely Nobody (shown in Liberation Mono)";
    assert!(named.contains(shown), "{named}");
    saved(None, &cx);
    let named = said(&cx).expect("a missing font");
    assert!(
        named.contains("Ely Nobody") && !named.contains("Ely Nobody ("),
        "what draws it now is not known: {named}"
    );
    assert!(cx.update(|app| fonts::picks(app).is_empty()));
}
