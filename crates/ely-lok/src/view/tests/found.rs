//! A find step centres a match by an edge.

use super::*;

const TEXT: &str = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";
const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";

/// Where `rect` sits, as a share of the view height.
fn place(view: &LokView, rect: Rect) -> f32 {
    let (_, y, _, h) = view.tile_rect(rect);
    let tall = view.geom.twips_of(view.viewport.1);
    (y + h / 2 - view.scroll.1) as f32 / tall as f32
}

/// Puts `rect` by the bottom edge, then steps to it.
fn centred(view: &mut LokView, rect: Rect, cx: &mut gpui::Context<LokView>) {
    view.viewport = (800.0, 600.0);
    let (_, y, _, h) = view.tile_rect(rect);
    view.scroll.1 = y + h - view.geom.twips_of(600.0) + h;
    view.clamp_scroll();
    let edge = place(view, rect);
    assert!(edge > 0.8, "the match starts by the bottom edge: {edge}");
    view.show_found(rect, cx);
    let at = place(view, rect);
    assert!(
        (0.4..=0.6).contains(&at),
        "the match sits at {at} of the view"
    );
}

#[test]
fn a_step_centres_a_paragraph_by_the_edge() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let body = "<text:p>line</text:p>".repeat(400);
    let fodt = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document xmlns:office="{OFFICE}" xmlns:text="{TEXT}" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text"><office:body><office:text>{body}</office:text></office:body></office:document>"#
    );
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view_of(app, &install, "long.fodt", &fodt);
        view.update(app, |view, cx| {
            let tall = view.doc_size.1;
            assert!(tall > 20_000, "the text runs long: {tall}");
            centred(view, (1_400, tall / 2, 600, 250), cx);
        });
    });
}

#[test]
fn a_step_centres_a_cell_by_the_edge() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let rows = "<table:table-row><table:table-cell><text:p>x</text:p></table:table-cell></table:table-row>".repeat(300);
    let fods = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document xmlns:office="{OFFICE}" xmlns:text="{TEXT}" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet"><office:body><office:spreadsheet><table:table table:name="S">{rows}</table:table></office:spreadsheet></office:body></office:document>"#
    );
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view_of(app, &install, "rows.fods", &fods);
        view.update(app, |view, cx| {
            // Row 150 of column A, in print twips.
            centred(view, (0, 149 * 256, 1_279, 255), cx);
        });
    });
}
