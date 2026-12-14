//! A table cell's link answers a right press (#231).

use gpui::{MouseButton, TestAppContext, point, px};

use super::{
    Keys,
    body::{pressed_at, shown, stored},
    window,
};

#[test]
fn a_link_beside_a_two_line_cell_answers_a_right_press() {
    let dir = tempfile::tempdir().unwrap();
    let bytes = "From: Ann <ann@example.com>\r\nTo: Bo <bo@example.com>\r\nSubject: plans\r\n\
                 Date: 3 Jan 2024 10:00:00 +0000\r\nContent-Type: text/html\r\n\r\n\
                 <table><tr><td><div>A</div><div>B</div></td>\
                 <td><a href=\"https://example.com/c\">C</a></td></tr>\
                 <tr><td>d</td><td>e</td></tr></table>\r\n";
    stored(dir.path(), bytes.as_bytes());
    let mut cx = TestAppContext::single();
    let (mail, cx) = window(&mut cx, dir.path(), Keys::default());
    shown(&mail, cx);
    let cell = (cx.debug_bounds("markdown-cell-0-0-1")).expect("the head's second cell");
    // Past the cell's padding, on the link's first letter.
    pressed_at(
        cell.origin + point(px(14.0), px(10.0)),
        MouseButton::Right,
        cx,
    );
    let link = cx.update(|_, app| {
        mail.read(app)
            .body_asked
            .as_ref()
            .map(|offer| offer.what.press.link.clone())
    });
    assert_eq!(link, Some(Some("https://example.com/c".to_owned())));
}

#[test]
fn the_room_a_table_needs_counts_the_quotes_and_lists_around_it() {
    let room = |html: &str| crate::letter::room(&ely_mail_engine::page::html(html, &[]).blocks);
    let table = "<table><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>";
    assert_eq!(room("<p>no table</p>"), 0.0);
    assert_eq!(room(table), 12.25, "two columns and the border");
    let quoted = format!(
        "{}{table}{}",
        "<blockquote>".repeat(12),
        "</blockquote>".repeat(12)
    );
    assert_eq!(room(&quoted), 12.25 + 12.0 * 1.25);
    let listed = format!("<ol start='99998'><li>a</li><li>{table}</li></ol>");
    assert_eq!(
        room(&listed),
        12.25 + 7.0 * 0.7 + 0.5,
        "\"100000.\" is wider than a bullet"
    );
}
