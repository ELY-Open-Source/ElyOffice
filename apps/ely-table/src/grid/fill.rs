//! Header highlights, resize labels and double-click autofill.

use ely_gpui_component::theme::ActiveTheme as _;
use ely_lok::{
    LokView, Rect,
    sheet::{self, Axis, Geometry, address, range},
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
    let axis = if column { &geometry.columns } else { &geometry.rows };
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
        .child(cm_label(twips));
    let (line, badge) = match column {
        true => (
            div().absolute().debug_selector(|| "table-guide".into()).bg(theme.colors.focus).top_0().bottom_0().w(px(1.)).left(at - origin.x),
            badge.top(px(4.)).left(at - origin.x + px(6.)),
        ),
        false => (
            div().absolute().debug_selector(|| "table-guide".into()).bg(theme.colors.focus).left_0().right_0().h(px(1.)).top(at - origin.y),
            badge.left(px(4.)).top(at - origin.y + px(6.)),
        ),
    };
    div().absolute().inset_0().child(line).child(badge).into_any_element()
}

/// Whether a fill copies: as Excel, one plain number does.
pub(super) fn copies(held: bool, area: &str, formula: &str) -> bool {
    let text = formula.trim();
    let number = !text.is_empty() && text.chars().all(|c| c.is_ascii_digit() || "+-.eE".contains(c)) && text.parse::<f64>().is_ok();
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
    div()
        .absolute()
        .left(from.x)
        .top(from.y)
        .w(to.x - from.x)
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

/// The twip bounds covering `area` and target `cell`.
pub(super) fn fill_bounds(area: Rect, (column, row): (u32, u32), geometry: &Geometry) -> (i32, i32, i32, i32) {
    let x0 = area.0.min(geometry.columns.start(column));
    let y0 = area.1.min(geometry.rows.start(row));
    let x1 = (area.0 + area.2).max(geometry.columns.start(column + 1));
    let y1 = (area.1 + area.3).max(geometry.rows.start(row + 1));
    (x0, y0, x1, y1)
}

/// Twips formatted as centimeters for the live resize badge.
pub(super) fn cm_label(twips: i32) -> String {
    let cm = (f64::from(twips.max(1)) * 2.54 / 1440.0).clamp(0.01, 65.53);
    format!("{cm:.2} cm")
}

/// Zero-based `(col, row)` of the first cell in `address`.
pub(super) fn parse_origin(address: &str) -> Option<(u32, u32)> {
    let cell = address.split(':').next()?.rsplit(['!', '.']).next()?;
    let clean: String = cell.chars().filter(|&c| c != '$').collect();
    let split = clean.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = clean.split_at(split);
    if letters.is_empty() || !letters.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    let col = letters
        .bytes()
        .try_fold(0u32, |acc, b| Some(acc * 26 + u32::from(b.to_ascii_uppercase() - b'A') + 1))?
        .checked_sub(1)?;
    let row = digits.parse::<u32>().ok()?.checked_sub(1)?;
    Some((col, row))
}

/// Last contiguous non-empty row in an adjacent column.
pub(super) fn adjacent_end(
    rows: &[Vec<range::Cell>],
    (orig_col, orig_row): (u32, u32),
    (c1, _r1, c2, r2): (u32, u32, u32, u32),
) -> Option<u32> {
    let filled = |col: u32, row: u32| -> bool {
        let (Some(dc), Some(dr)) = (col.checked_sub(orig_col), row.checked_sub(orig_row)) else {
            return false;
        };
        rows.get(dr as usize)
            .and_then(|line| line.get(dc as usize))
            .is_some_and(|cell| !cell.text.is_empty() || !cell.input.is_empty())
    };
    let walk = |col: u32| -> Option<u32> {
        let mut end = r2;
        while filled(col, end + 1) {
            end += 1;
        }
        (end > r2).then_some(end)
    };
    c1.checked_sub(1).and_then(walk).or_else(|| walk(c2 + 1))
}

impl Book {
    /// Fills down to the end of the adjacent column.
    pub(super) fn auto_fill_down(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return;
        };
        self.auto_fill_in(id, cx);
    }

    fn auto_fill_in(&mut self, id: u64, cx: &mut Context<Self>) {
        if !self.settled(id, cx) {
            return self.when_settled(id, move |book, _, cx| book.auto_fill_in(id, cx));
        }
        self.ask_in(
            id,
            |worker, doc| {
                let picked = sheet::selected_range(&worker.values(doc, sheet::SELECTED)?)?;
                let Some(picked) = picked else {
                    return Ok(None);
                };
                let Some(area) = picked.area else {
                    return Ok(None);
                };
                let sheets = doc.sheets(worker)?;
                if let Some(current) = sheets.list.get(sheets.current)
                    && let Ok(json) = worker.values(doc, &range::read_query(&current.name))
                    && let Ok(Ok(used)) = range::read(&json)
                    && let Some(origin) = parse_origin(&used.address)
                {
                    return Ok(adjacent_end(&used.rows, origin, area).map(|end| (area.2, end)));
                }
                // Fall back to the contiguous data block around the selection.
                worker.run(doc, "select.data", &[])?;
                let grown = sheet::selected_range(&worker.values(doc, sheet::SELECTED)?)?;
                worker.run(doc, "cell.goto", &[&picked.range])?;
                let end = grown.and_then(|g| g.area).map(|(_, _, _, r2)| r2);
                Ok(end.filter(|&r2| r2 > area.3).map(|r2| (area.2, r2)))
            },
            move |book, read, _, cx| match read {
                Ok(Some((column, row))) => {
                    let copy = book.tab(id).is_some_and(|tab| {
                        let cell = tab.view.read(cx).cell();
                        copies(false, &cell.address, &cell.formula)
                    });
                    log::info!("table: double-click fill to {} copies {copy}", address(column, row));
                    book.run_in(Some(id), "fill.auto", &[&address(column, row), &copy.to_string()], cx);
                }
                Ok(None) => {}
                Err(error) => book.engine_failed(&error.to_string(), cx),
            },
            cx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ely_lok::sheet::range::Cell;

    fn cell(text: &str) -> Cell {
        Cell { text: text.into(), input: text.into() }
    }

    #[test]
    fn origin_and_adjacent_rows_resolve_like_excel() {
        assert_eq!(parse_origin("$Sheet1.$A$1:$C$5"), Some((0, 0)));
        assert_eq!(parse_origin("'My Sheet'!B3:D10"), Some((1, 2)));
        let rows = vec![
            vec![cell("a"), cell("1"), cell("")],
            vec![cell("b"), cell(""), cell("x")],
            vec![cell("c"), cell(""), cell("y")],
            vec![cell(""), cell(""), cell("z")],
        ];
        // Left column stops before row 3.
        assert_eq!(adjacent_end(&rows, (0, 0), (1, 0, 1, 0)), Some(2));
        // Column A has no filled neighbor below.
        assert_eq!(adjacent_end(&rows, (0, 0), (0, 0, 0, 0)), None);
        // Empty left column falls back to right.
        let right_only = vec![
            vec![cell(""), cell("1"), cell("r1")],
            vec![cell(""), cell(""), cell("r2")],
            vec![cell(""), cell(""), cell("r3")],
        ];
        assert_eq!(adjacent_end(&right_only, (0, 0), (1, 0, 1, 0)), Some(2));
    }

    #[test]
    fn fill_bounds_cover_up_and_left_drags() {
        let geometry = sheet::geometry(
            r#"{"rows":{"sizes":"300:99","hidden":"0:99"},"columns":{"sizes":"1000:99","hidden":"0:99"}}"#,
        )
        .expect("geometry");
        // Dragging B2 up-left to A1.
        let area = (1000, 300, 1000, 300);
        assert_eq!(fill_bounds(area, (0, 0), &geometry), (0, 0, 2000, 600));
        assert!(active_span(&[], Some(area), &geometry.columns, true, 1));
        assert!(!active_span(&[], Some(area), &geometry.columns, true, 0));
        assert_eq!(cm_label(1440), "2.54 cm");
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
        use crate::tests::{book, drawn, settle, update};
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = gpui::TestAppContext::single();
        let Some((_, book)) = book(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        update(&mut cx, &book, |book, cx| book.new_blank(cx));
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty())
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
        let before = cx.update(|app| book.read(app).active_tab().expect("open").view.read(app).edited());
        update(&mut cx, &book, |book, cx| book.auto_fill_down(cx));
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                let view = tab.view.read(app);
                view.edited() > before && view.settled()
            })
        });
        update(&mut cx, &book, |book, cx| book.run_active("cell.goto", &["B3"], cx));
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
        let before = cx.update(|app| book.read(app).active_tab().expect("open").view.read(app).sent());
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
            sheet::selected_range(&worker.values(&tab.doc, sheet::SELECTED).expect("selected")).expect("parsed")
        });
        assert!(selected.as_ref().is_some_and(|s| s.area == Some((0, 0, 1, 2)) && s.filled == 6), "{selected:?}");
    }
}
