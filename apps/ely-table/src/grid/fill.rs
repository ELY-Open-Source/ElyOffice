//! Header highlights, resize labels and double-click autofill.

use ely_gpui_component::theme::ActiveTheme as _;
use ely_lok::{
    LokView, Rect,
    sheet::{Axis, Geometry},
};
use ely_office::prelude::*;
use gpui::{
    AnyElement, Context, Entity, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Pixels, Point, Styled as _, div, px,
};

use crate::book::Book;

/// The resize guide line and its live centimeter badge.
pub(super) fn guide(
    view: &Entity<LokView>,
    geometry: &Geometry,
    column: bool,
    index: u32,
    at: Pixels,
    cx: &Context<Book>,
) -> AnyElement {
    let read = view.read(cx);
    let origin = read.origin();
    let axis = if column {
        &geometry.columns
    } else {
        &geometry.rows
    };
    let local = match column {
        true => Point::new(at - origin.x, px(0.)),
        false => Point::new(px(0.), at - origin.y),
    };
    let (x, y) = read.twips_at(local);
    let twips = (if column { x } else { y }) - axis.start(index);
    let theme = cx.theme();
    let badge = div()
        .absolute()
        .px_1p5()
        .py_0p5()
        .rounded_sm()
        .text_xs()
        .bg(theme.colors.surface)
        .text_color(theme.colors.fg)
        .border_1()
        .border_color(theme.colors.border)
        .child(Book::text(
            cx,
            "table.size.live",
            &[("value", &centimeters(twips))],
        ));
    let (line, badge) = match column {
        true => (
            div()
                .absolute()
                .debug_selector(|| "table-guide".into())
                .bg(theme.colors.focus)
                .top_0()
                .bottom_0()
                .w(px(1.))
                .left(at - origin.x),
            badge.top(px(4.)).left(at - origin.x + px(6.)),
        ),
        false => (
            div()
                .absolute()
                .debug_selector(|| "table-guide".into())
                .bg(theme.colors.focus)
                .left_0()
                .right_0()
                .h(px(1.))
                .top(at - origin.y),
            badge.left(px(4.)).top(at - origin.y + px(6.)),
        ),
    };
    div()
        .absolute()
        .inset_0()
        .child(line)
        .child(badge)
        .into_any_element()
}

/// Whether a fill copies: as Excel, one plain number does.
pub(super) fn copies(held: bool, area: &str, formula: &str) -> bool {
    let text = formula.trim();
    let number = !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || "+-.eE".contains(c))
        && text.parse::<f64>().is_ok();
    held != (number && !area.contains(':'))
}

/// The rectangle that holds all of `rects`.
pub(super) fn span(rects: &[Rect]) -> Option<Rect> {
    let first = *rects.first()?;
    let (mut x0, mut y0, mut x1, mut y1) = (first.0, first.1, first.0 + first.2, first.1 + first.3);
    for &(x, y, w, h) in &rects[1..] {
        (x0, y0) = (x0.min(x), y0.min(y));
        (x1, y1) = (x1.max(x + w), y1.max(y + h));
    }
    Some((x0, y0, x1 - x0, y1 - y0))
}

/// A frame from `from` to `to`, view-local.
pub(super) fn outline(from: Point<Pixels>, to: Point<Pixels>, color: gpui::Hsla) -> AnyElement {
    // A mirrored sheet's corners come right to left.
    let (left, right) = (from.x.min(to.x), from.x.max(to.x));
    div()
        .absolute()
        .left(left)
        .top(from.y)
        .w(right - left)
        .h(to.y - from.y)
        .border_2()
        .border_color(color)
        .into_any_element()
}

/// Whether row or column `index` meets the cursor or selection.
pub(super) fn active_span(
    selection: &[Rect],
    cursor: Option<Rect>,
    axis: &Axis,
    column: bool,
    index: u32,
) -> bool {
    let (from, to) = (axis.start(index), axis.start(index + 1));
    if to <= from {
        return false;
    }
    let hits = |&(x, y, w, h): &Rect| {
        let (start, size) = if column { (x, w) } else { (y, h) };
        let end = start + size.max(1);
        start < to && end > from
    };
    if !selection.is_empty() {
        return selection.iter().any(hits);
    }
    cursor.as_ref().is_some_and(hits)
}

/// The block's first and last column and row.
pub(super) fn block(address: &str, area: Rect, geometry: &Geometry) -> (u32, u32, u32, u32) {
    // A name has no cells; the drawn area stands in.
    cells(address).unwrap_or_else(|| {
        let (c1, c2) = (
            geometry.columns.at(area.0),
            geometry.columns.at(area.0 + area.2.max(1) - 1),
        );
        let (r1, r2) = (
            geometry.rows.at(area.1),
            geometry.rows.at(area.1 + area.3.max(1) - 1),
        );
        (c1, r1, c2, r2)
    })
}

/// An A1 address or range as columns and rows.
fn cells(address: &str) -> Option<(u32, u32, u32, u32)> {
    let cell = |text: &str| {
        let text = text.replace('$', "");
        let split = text.find(|c: char| c.is_ascii_digit())?;
        let (letters, digits) = text.split_at(split);
        if letters.is_empty() || !letters.chars().all(|c| c.is_ascii_uppercase()) {
            return None;
        }
        let column = letters.chars().try_fold(0u32, |n, c| {
            n.checked_mul(26)?
                .checked_add(u32::from(c as u8 - b'A') + 1)
        })?;
        Some((column - 1, digits.parse::<u32>().ok()?.checked_sub(1)?))
    };
    let (from, to) = address.split_once(':').unwrap_or((address, address));
    let ((c1, r1), (c2, r2)) = (cell(from)?, cell(to)?);
    Some((c1, r1, c2, r2))
}

/// `cell` kept to the axis the kernel fills along.
pub(super) fn along(
    (c1, r1, c2, r2): (u32, u32, u32, u32),
    (column, row): (u32, u32),
) -> (u32, u32) {
    let out = |at: u32, from: u32, to: u32| {
        if at > to {
            at - to
        } else {
            from.saturating_sub(at)
        }
    };
    if out(row, r1, r2) >= out(column, c1, c2) {
        (c2, row)
    } else {
        (column, r2)
    }
}

/// The twip bounds covering `area` and target `cell`.
pub(super) fn fill_bounds(
    area: Rect,
    (column, row): (u32, u32),
    geometry: &Geometry,
) -> (i32, i32, i32, i32) {
    let x0 = area.0.min(geometry.columns.start(column));
    let y0 = area.1.min(geometry.rows.start(row));
    let x1 = (area.0 + area.2).max(geometry.columns.start(column + 1));
    let y1 = (area.1 + area.3).max(geometry.rows.start(row + 1));
    (x0, y0, x1, y1)
}

/// Twips as centimeters, two places, within what the kernel takes.
pub(super) fn centimeters(twips: i32) -> String {
    let cm = (f64::from(twips.max(1)) * 2.54 / 1440.0).clamp(0.01, 65.53);
    format!("{cm:.2}")
}

impl Book {
    /// The corner button; the kernel ends cell input first.
    pub(super) fn select_sheet(&mut self, cx: &mut Context<Self>) {
        self.run_active("sheet.select_all", &[], cx);
    }

    /// The fill handle's double-click on the block shown.
    pub(super) fn auto_fill_down(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let read = tab.view.read(cx);
        // Queued input, a sheet switch too, may move the block.
        if !read.settled() {
            return log::info!("table: double-click fill waits for queued input");
        }
        let Some(seen) = seen_block(read.selection(), &read.cell().address) else {
            return log::info!("table: double-click fill needs one block");
        };
        let Some(sheet) = tab.extra.sheets.list.get(tab.extra.sheets.current) else {
            return log::warn!("table: double-click fill without a current sheet");
        };
        let at = format!("~'{}'!{seen}", sheet.name.replace('\'', "''"));
        log::info!("table: double-click fill from {at}");
        self.run_active("fill.cross", &[&at], cx);
    }
}

/// The kernel's block, range or name; None for several.
pub(super) fn seen_block(selection: &[Rect], address: &str) -> Option<String> {
    (selection.len() <= 1 && !address.is_empty()).then(|| address.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ely_lok::sheet;
    #[test]
    fn fill_bounds_cover_up_and_left_drags() {
        let geometry = sheet::geometry(
            r#"{"rows":{"sizes":"300:99","hidden":"0:99"},"columns":{"sizes":"1000:99","hidden":"0:99"}}"#,
        )
        .expect("geometry");
        // B2 dragged up-left to A1 fills up.
        let area = (1000, 300, 1000, 300);
        let seen = block("B2", area, &geometry);
        assert_eq!(along(seen, (0, 0)), (1, 0));
        assert_eq!(
            fill_bounds(area, along(seen, (0, 0)), &geometry),
            (1000, 0, 2000, 600)
        );
        assert_eq!(
            along(seen, (5, 2)),
            (5, 1),
            "farther right than down fills right"
        );
        assert_eq!(along(seen, (2, 5)), (1, 5), "farther down fills down");
        // A hidden edge column: the kernel's C1 is the corner.
        assert_eq!(
            along(block("B1:C1", (1000, 0, 1000, 300), &geometry), (1, 2)),
            (2, 2)
        );
        assert_eq!(block("$AA$10", area, &geometry), (26, 9, 26, 9));
        assert_eq!(
            block("Rate", area, &geometry),
            (1, 1, 1, 1),
            "a name keeps the drawn area"
        );
        assert_eq!(fill_bounds(area, (0, 1), &geometry), (0, 300, 2000, 600));
        assert!(active_span(&[], Some(area), &geometry.columns, true, 1));
        assert!(!active_span(&[], Some(area), &geometry.columns, true, 0));
        assert_eq!(centimeters(1440), "2.54");
    }

    #[test]
    fn the_seen_block_is_one_range_or_none() {
        // A hidden edge column stays in the kernel's address.
        assert_eq!(
            seen_block(&[(1000, 0, 1000, 600)], "B1:C2").as_deref(),
            Some("B1:C2")
        );
        assert_eq!(seen_block(&[], "A2").as_deref(), Some("A2"));
        assert_eq!(seen_block(&[], "Rate").as_deref(), Some("Rate"));
        assert_eq!(
            seen_block(&[(0, 0, 1000, 300), (2000, 0, 1000, 300)], "A1:C1"),
            None,
            "two blocks"
        );
        assert_eq!(seen_block(&[], ""), None);
    }

    #[test]
    fn one_plain_number_copies_and_the_toggle_swaps() {
        for number in ["5", "-3.5", "1e3", "+2"] {
            assert!(copies(false, "A1", number), "{number}");
            assert!(!copies(true, "A1", number), "{number} held");
        }
        for other in ["=A1", "11/27/2026", "Item1", "", "inf", "50%"] {
            assert!(!copies(false, "A1", other), "{other}");
            assert!(copies(true, "A1", other), "{other} held");
        }
        assert!(!copies(false, "A1:A2", "1"), "a series fills on");
        assert!(copies(true, "A1:A2", "1"), "held, a series copies");
    }

    #[test]
    fn select_all_corner_and_double_click_autofill_work_in_calc() {
        use crate::tests::{book, drawn, fresh, settle, update};
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = gpui::TestAppContext::single();
        let Some((_, book)) = book(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        update(&mut cx, &book, |book, cx| book.new_blank(cx));
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty()
            })
        });
        update(&mut cx, &book, |book, cx| {
            for (cell, value) in [("A1", "10"), ("A2", "20"), ("A3", "30"), ("B1", "=A1*2")] {
                book.run_active("cell.goto", &[cell], cx);
                book.run_active("cell.enter", &[value], cx);
            }
            book.run_active("cell.goto", &["B1"], cx);
        });
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                let view = tab.view.read(app);
                view.settled() && view.cell().address == "B1"
            })
        });
        fresh(&cx, &book);
        let before = cx.update(|app| {
            book.read(app)
                .active_tab()
                .expect("open")
                .view
                .read(app)
                .edited()
        });
        update(&mut cx, &book, |book, cx| book.auto_fill_down(cx));
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                let view = tab.view.read(app);
                view.edited() > before && view.settled()
            })
        });
        update(&mut cx, &book, |book, cx| {
            book.run_active("cell.goto", &["B3"], cx)
        });
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                let view = tab.view.read(app);
                view.settled() && view.cell().address == "B3" && view.cell().formula == "=A3*2"
            })
        });
        let mut shown = drawn(&mut cx, &book);
        shown.update(|_, app| {
            ely_gpui_component::theme::Theme::update(app, |theme| theme.reduced_motion = true);
        });
        for _ in 0..3 {
            shown.update(|window, _| window.refresh());
            shown.run_until_parked();
        }
        let corner = shown.debug_bounds("table-select-all").expect("corner");
        let before = cx.update(|app| {
            book.read(app)
                .active_tab()
                .expect("open")
                .view
                .read(app)
                .sent()
        });
        shown.simulate_click(corner.center(), gpui::Modifiers::none());
        shown.run_until_parked();
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                let view = tab.view.read(app);
                view.sent() > before && view.settled()
            })
        });
        let selected = cx.update(|app| {
            let tab = book.read(app).active_tab().expect("open");
            let mut worker = book.read(app).core.worker.lock().expect("lock");
            sheet::selected_range(&worker.values(&tab.doc, sheet::SELECTED).expect("selected"))
                .expect("parsed")
        });
        assert!(
            selected
                .as_ref()
                .is_some_and(|s| s.range.ends_with("!$1:$1048576") && s.filled == 6),
            "{selected:?}"
        );
    }

    #[test]
    fn double_click_fill_refuses_a_stale_block_and_never_overwrites() {
        use crate::tests::{book, settle, update};
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = gpui::TestAppContext::single();
        let Some((_, book)) = book(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        update(&mut cx, &book, |book, cx| book.new_blank(cx));
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty()
            })
        });
        update(&mut cx, &book, |book, cx| {
            for (cell, value) in [
                ("A1", "1"),
                ("A2", "2"),
                ("A3", "3"),
                ("B1", "=A1*2"),
                ("B2", "kept"),
                ("B5", "kept"),
            ] {
                book.run_active("cell.goto", &[cell], cx);
                book.run_active("cell.enter", &[value], cx);
            }
            book.run_active("cell.goto", &["B1"], cx);
        });
        settle(&cx, |app| {
            book.read(app)
                .active_tab()
                .is_some_and(|tab| tab.view.read(app).settled())
        });
        let (doc, name) = cx.update(|app| {
            let tab = book.read(app).active_tab().expect("open");
            (
                tab.doc.clone(),
                tab.extra.sheets.list[tab.extra.sheets.current].name.clone(),
            )
        });
        let worker = cx.update(|app| book.read(app).core.worker.clone());
        let mut worker = worker.lock().expect("lock");
        let doc = worker.now(&doc).expect("a read");
        let seen = |range: &str| format!("~'{name}'!{range}");
        // Data under B1: Excel's rule fills nothing.
        let below = worker.run(&doc, "fill.cross", &[&seen("B1:B1")]);
        assert!(below.as_ref().is_err_and(ely_lok::is_nothing), "{below:?}");
        // The selection moved before the request ran.
        worker.run(&doc, "cell.goto", &["B3"]).expect("moved");
        let doc = worker.now(&doc).expect("a read");
        let stale = worker.run(&doc, "fill.cross", &[&seen("B1:B1")]);
        assert!(
            stale
                .as_ref()
                .is_err_and(|error| !ely_lok::is_nothing(error)),
            "{stale:?}"
        );
        let cells = |worker: &mut ely_lok::Worker, range: &str| {
            let at = format!("'{name}'!{range}");
            ely_lok::sheet::range::read(
                &worker
                    .values(&doc, &ely_lok::sheet::range::read_query(&at))
                    .expect("read"),
            )
            .expect("parsed")
            .expect("not refused")
            .rows
            .iter()
            .map(|row| row[0].input.clone())
            .collect::<Vec<_>>()
        };
        assert_eq!(
            cells(&mut worker, "B1:B5"),
            ["=A1*2", "kept", "", "", "kept"],
            "nothing was filled or overwritten"
        );
        // Read as the fill runs: one number copies.
        for step in [
            ("cell.goto", "C1"),
            ("cell.enter", "5"),
            ("cell.goto", "C1"),
        ] {
            worker.run(&doc, step.0, &[step.1]).expect(step.0);
        }
        let doc = worker.now(&doc).expect("a read");
        worker
            .run(&doc, "fill.cross", &[&seen("C1:C1")])
            .expect("filled");
        assert_eq!(
            cells(&mut worker, "C1:C3"),
            ["5", "5", ""],
            "a number copies to the end of B"
        );
        // A name selected by its name fills too.
        worker
            .run(
                &doc,
                "names.define",
                &["Start", &format!("'{name}'!$D$1"), ""],
            )
            .expect("a name");
        for step in [
            ("cell.goto", "D1"),
            ("cell.enter", "=A1+1"),
            ("cell.goto", "Start"),
        ] {
            worker.run(&doc, step.0, &[step.1]).expect(step.0);
        }
        let doc = worker.now(&doc).expect("a read");
        worker
            .run(&doc, "fill.cross", &[&seen("Start")])
            .expect("filled by name");
        assert_eq!(
            cells(&mut worker, "D1:D3"),
            ["=A1+1", "=A2+1", ""],
            "the name's cell filled to the end of C"
        );
    }
}
