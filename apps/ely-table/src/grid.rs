//! Headers, sizing drags and the fill handle (TABLE-02).

use ely_gpui_component::{primitives::FocusRing as _, theme::ActiveTheme as _};
use ely_lok::{
    LokView,
    sheet::{Axis, address, column_name},
};
use ely_office::prelude::*;
use gpui::{
    AnyElement, App, ClickEvent, Context, CursorStyle, Entity, FontWeight, InteractiveElement as _,
    IntoElement, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement as _, Pixels, Role, StatefulInteractiveElement as _, Styled as _, Window, div,
    point, prelude::FluentBuilder as _, px, transparent_black,
};

mod fill;

use crate::book::Book;

/// A drag over the grid.
pub enum Drag {
    /// A column or row edge; `at` the pointer along it.
    Size {
        column: bool,
        index: u32,
        at: Option<Pixels>,
    },
    /// The fill handle, to the cell under the pointer.
    Fill { to: Option<(u32, u32)> },
    /// Across headers, selecting; `add` keeps earlier picks.
    Headers { column: bool, last: u32, add: bool },
}

/// The width that grabs a header edge.
const EDGE: f32 = 4.0;
const HANDLE: f32 = 7.0;

/// The vcl modifier bits a header click takes.
fn modifier(modifiers: &Modifiers, cx: &App) -> String {
    bits(modifiers.shift, modifiers.secondary(cx))
}

fn bits(shift: bool, add: bool) -> String {
    (if shift { 0x1000 } else { 0 } | if add { 0x2000 } else { 0 }).to_string()
}

/// Twips as 1/100 mm, as the size commands take them.
fn mm100(twips: i32) -> i32 {
    (twips * 2540 + 720) / 1440
}

impl Book {
    pub fn grid(&mut self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let tab = self.active_tab().expect("the grid needs a tab");
        let view = tab.view.clone();
        let (rows, columns) = (
            tab.extra.geometry.rows.clone(),
            tab.extra.geometry.columns.clone(),
        );
        let theme = cx.theme();
        let (border, sunken, hover) =
            (theme.colors.border, theme.colors.sunken, theme.colors.hover);
        let headers = !self.active_tab().is_some_and(|tab| tab.extra.bare);
        // A right-to-left sheet keeps its headers on the right.
        let mirrored = view.read(cx).mirrored();
        let column_strip = headers.then(|| self.strip(&view, &columns, true, cx));
        let row_strip = headers.then(|| self.strip(&view, &rows, false, cx));
        let top = column_strip.map(|strip| {
            let corner = div()
                .id("table-select-all")
                .debug_selector(|| "table-select-all".into())
                .role(Role::Button)
                .aria_label(Book::text(cx, "table.grid.select_all", &[]))
                .w_12()
                .h_6()
                .when(mirrored, |corner| corner.border_l_1())
                .when(!mirrored, |corner| corner.border_r_1())
                .border_b_1()
                .border_color(border)
                .focus_ring(cx)
                .tab_index(0)
                .cursor(CursorStyle::PointingHand)
                .hover(move |style| style.bg(hover))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|book, _, _, cx| book.select_sheet(cx)),
                )
                .on_click(cx.listener(|book, event: &ClickEvent, _, cx| {
                    if event.is_keyboard() {
                        book.select_sheet(cx);
                    }
                }));
            div()
                .debug_selector(|| "table-headers".into())
                .flex()
                .when(mirrored, |row| row.flex_row_reverse())
                .child(corner)
                .child(strip)
        });
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(sunken)
            // The draft ends before the press reaches the kernel.
            .capture_any_mouse_down(cx.listener(|book, _, _, cx| book.end_draft(cx)))
            .on_mouse_move(cx.listener(Self::on_drag_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_drag_end))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|book, _, _, cx| {
                    if book.drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .children(top)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .when(mirrored, |row| row.flex_row_reverse())
                    .children(row_strip)
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .child(view.clone())
                            .children(crate::view::split_bars(&view, cx))
                            .children(self.guide(&view, cx))
                            // The click that ends a scroll meets no handle.
                            .when(!view.read(cx).autoscrolling(), |cells| {
                                cells
                                    .children(self.fill_handle(&view, cx))
                                    .children(self.cell_aids(&view, cx))
                            })
                            .children(self.find_box(cx)),
                    ),
            )
            .into_any_element()
    }

    /// One header strip; `column` picks the axis.
    fn strip(
        &self,
        view: &Entity<LokView>,
        axis: &Axis,
        column: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme();
        let border = theme.colors.border;
        let read = view.read(cx);
        let (width, height) = read.viewport();
        let length = if column { width } else { height };
        let panes = read.panes_along(column);
        let mut spans = Vec::new();
        // Each pane's indexes, frozen or split first, clipped to it.
        for (pane, (start, end)) in panes.iter().copied().enumerate() {
            let place = |twips: i32| read.place_in(column, pane, twips);
            let (begin, limit) = (
                place(start),
                if pane + 1 == panes.len() {
                    length
                } else {
                    place(end)
                },
            );
            let mut index = axis.at(start);
            while index < axis.count() && place(axis.start(index)) < limit {
                let (from, to) = (
                    place(axis.start(index)).max(begin),
                    place(axis.start(index + 1)).min(limit),
                );
                if to > from {
                    spans.push((index, from, to - from));
                }
                index += 1;
            }
        }
        let (selection, cursor) = (read.selection(), read.cell().cursor);
        let mirrored = read.mirrored();
        let spans: Vec<(u32, f32, f32, bool)> = spans
            .into_iter()
            .map(|(index, start, size)| {
                // Columns run from the right on a mirrored sheet.
                let start = if column && mirrored {
                    length - start - size
                } else {
                    start
                };
                let active = fill::active_span(selection, cursor, axis, column, index);
                (index, start, size, active)
            })
            .collect();
        let cells: Vec<AnyElement> = spans
            .into_iter()
            .map(|(index, start, size, active)| self.header(index, start, size, column, active, cx))
            .collect();
        let strip = div()
            .id(if column {
                "table-columns"
            } else {
                "table-rows"
            })
            .relative()
            .overflow_hidden()
            .border_color(border)
            .children(cells);
        if column {
            strip.flex_1().h_6().border_b_1().into_any_element()
        } else {
            strip
                .w_12()
                .h_full()
                .when(mirrored, |strip| strip.border_l_1())
                .when(!mirrored, |strip| strip.border_r_1())
                .into_any_element()
        }
    }

    /// Selects a header's row or column.
    pub(crate) fn select_header(
        &mut self,
        column: bool,
        index: u32,
        modifier: &str,
        cx: &mut Context<Self>,
    ) {
        let id = if column {
            "select.column"
        } else {
            "select.row"
        };
        self.run_active(id, &[&index.to_string(), modifier], cx);
    }

    /// Sizes a column or row to its content.
    fn fit(&mut self, column: bool, index: u32, cx: &mut Context<Self>) {
        let id = if column { "columns.fit" } else { "rows.fit" };
        log::info!("table: {id} {}", index + 1);
        self.run_active(id, &["0", &(index + 1).to_string()], cx);
    }

    /// Where a dragged edge will land, with its live size.
    fn guide(&self, view: &Entity<LokView>, cx: &Context<Self>) -> Option<AnyElement> {
        let Some(Drag::Size {
            column,
            index,
            at: Some(at),
        }) = self.drag
        else {
            return None;
        };
        let geometry = &self.active_tab()?.extra.geometry;
        Some(fill::guide(view, geometry, column, index, at, cx))
    }

    /// One row or column header with its sizing edge.
    fn header(
        &self,
        index: u32,
        start: f32,
        size: f32,
        column: bool,
        active: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme();
        let (border, text) = if active {
            (theme.colors.border, theme.colors.fg)
        } else {
            (theme.colors.border, theme.colors.fg_muted)
        };
        let mirrored = self
            .active_tab()
            .is_some_and(|tab| tab.view.read(cx).mirrored());
        let label = if column {
            column_name(index)
        } else {
            (index + 1).to_string()
        };
        let edge = div()
            .id(("table-edge", index as usize))
            .absolute()
            .cursor(if column {
                CursorStyle::ResizeLeftRight
            } else {
                CursorStyle::ResizeUpDown
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |book, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    // A double click fits the content (#15).
                    if event.click_count == 2 {
                        book.drag = None;
                        return book.fit(column, index, cx);
                    }
                    book.drag = Some(Drag::Size {
                        column,
                        index,
                        at: None,
                    });
                }),
            );
        let edge = if column && mirrored {
            edge.top_0().left_0().h_full().w(px(EDGE))
        } else if column {
            edge.top_0().right_0().h_full().w(px(EDGE))
        } else {
            edge.left_0().bottom_0().w_full().h(px(EDGE))
        };
        let id = (
            if column { "table-column" } else { "table-row" },
            index as usize,
        );
        let name = if column {
            Book::text(cx, "table.header.column", &[("name", &label)])
        } else {
            Book::text(cx, "table.header.row", &[("name", &label)])
        };
        let button = div()
            .id(id)
            .role(if column {
                Role::ColumnHeader
            } else {
                Role::RowHeader
            })
            .aria_label(name)
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(transparent_black())
            .focus_ring(cx)
            .tab_index(0)
            .cursor(CursorStyle::PointingHand)
            // Pressed, it selects; dragged on, it extends.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |book, event: &MouseDownEvent, _, cx| {
                    book.select_header(column, index, &modifier(&event.modifiers, cx), cx);
                    let add = event.modifiers.secondary(cx);
                    book.drag = Some(Drag::Headers {
                        column,
                        last: index,
                        add,
                    });
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |book, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    book.header_menu(column, index, event.position, cx);
                }),
            )
            // The mouse selected on its press.
            .on_click(cx.listener(move |book, event: &ClickEvent, _, cx| {
                if event.is_keyboard() {
                    book.select_header(column, index, &modifier(&event.modifiers(), cx), cx);
                }
            }))
            .child(label);
        let selector = format!("{}-{index}", id.0);
        let mut cell = div()
            .debug_selector(move || selector)
            .absolute()
            .overflow_hidden()
            .text_xs()
            .text_color(text)
            .border_color(border)
            .child(button)
            .child(edge);
        if active {
            cell = cell
                .bg(theme
                    .colors
                    .selection
                    .alpha(theme.colors.selection.a.min(0.22)))
                .font_weight(FontWeight::SEMIBOLD);
        }
        let cell = if column {
            cell.top_0()
                .left(px(start))
                .w(px(size))
                .h_full()
                .when(mirrored, |cell| cell.border_l_1())
                .when(!mirrored, |cell| cell.border_r_1())
        } else {
            cell.left_0()
                .top(px(start))
                .h(px(size))
                .w_full()
                .border_b_1()
        };
        cell.into_any_element()
    }

    /// The square at the selection's corner; dragging it fills.
    fn fill_handle(&self, view: &Entity<LokView>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let read = view.read(cx);
        // As Calc, several blocks have no fill handle.
        if read.cell_text_selected() || read.selection().len() > 1 {
            return None;
        }
        let area = fill::span(read.selection()).or(read.cell().cursor)?;
        if !read.is_visible(area) {
            return None;
        }
        // The area projects whole into one pane.
        let bounds = read.screen_rect(area);
        let (start, corner) = (
            bounds.origin - read.origin(),
            bounds.bottom_right() - read.origin(),
        );
        // Scrolled under the frozen part, the area shows nothing.
        if corner.x <= start.x || corner.y <= start.y {
            return None;
        }
        // A mirrored sheet fills from the bottom left.
        let corner = match read.mirrored() {
            true => point(start.x, corner.y),
            false => corner,
        };
        let theme = cx.theme();
        let (fill, edge) = (theme.colors.focus, theme.colors.bg);
        let preview = match &self.drag {
            Some(Drag::Fill {
                to: Some((column, row)),
            }) => {
                let geometry = &self.active_tab()?.extra.geometry;
                let (x0, y0, x1, y1) = fill::fill_bounds(area, (*column, *row), geometry);
                Some(fill::outline(
                    read.place((x0, y0)),
                    read.place((x1, y1)),
                    fill,
                ))
            }
            _ => None,
        };
        let handle = div()
            .id("table-fill")
            .debug_selector(|| "table-fill".into())
            .absolute()
            .left(corner.x - px(HANDLE / 2.0))
            .top(corner.y - px(HANDLE / 2.0))
            .size(px(HANDLE))
            .bg(fill)
            .border_1()
            .border_color(edge)
            .cursor(CursorStyle::Crosshair)
            .block_mouse_except_scroll()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|book, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if event.click_count == 2 {
                        book.drag = None;
                        return book.auto_fill_down(cx);
                    }
                    book.drag = Some(Drag::Fill { to: None });
                    cx.notify();
                }),
            );
        let layer = div().absolute().top_0().left_0().size_full();
        Some(layer.children(preview).child(handle).into_any_element())
    }

    fn on_drag_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(Drag::Size { column, at, .. }) = &mut self.drag {
            *at = Some(if *column {
                event.position.x
            } else {
                event.position.y
            });
            return cx.notify();
        }
        if let Some(Drag::Headers { column, last, add }) = self.drag {
            return self.drag_headers(column, last, add, event, cx);
        }
        if !matches!(self.drag, Some(Drag::Fill { .. })) {
            return;
        }
        let Some(tab) = self.active_tab() else {
            return;
        };
        let read = tab.view.read(cx);
        let Some(area) = fill::span(read.selection()).or(read.cell().cursor) else {
            return;
        };
        let (x, y) = read.twips_at(event.position - read.origin());
        let geometry = &tab.extra.geometry;
        let seen = fill::block(&read.cell().address, area, geometry);
        let cell = fill::along(seen, (geometry.columns.at(x), geometry.rows.at(y)));
        self.drag = Some(Drag::Fill { to: Some(cell) });
        cx.notify();
    }

    fn on_drag_end(&mut self, event: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        cx.notify();
        match drag {
            // A press without a move sizes nothing.
            Drag::Size { at: None, .. } => {}
            Drag::Size { column, index, .. } => {
                let Some(tab) = self.active_tab() else {
                    return;
                };
                let read = tab.view.read(cx);
                let geometry = &tab.extra.geometry;
                let axis = if column {
                    &geometry.columns
                } else {
                    &geometry.rows
                };
                let local = event.position - read.origin();
                let (x, y) = read.twips_at(local);
                let twips = (if column { x } else { y }) - axis.start(index);
                let size = mm100(twips).clamp(1, 65535).to_string();
                // The kernel sizes the selection when it holds this.
                let id = if column {
                    "columns.width"
                } else {
                    "rows.height"
                };
                log::info!("table: {id} {} to {size}", index + 1);
                self.run_active(id, &[&size, &(index + 1).to_string()], cx);
            }
            Drag::Fill {
                to: Some((column, row)),
            } => {
                // Excel's toggle: Ctrl, or Option on macOS.
                let held = if cfg!(target_os = "macos") {
                    event.modifiers.alt
                } else {
                    event.modifiers.control
                };
                let copy = self.active_tab().is_some_and(|tab| {
                    let cell = tab.view.read(cx).cell();
                    fill::copies(held, &cell.address, &cell.formula)
                });
                log::info!("table: fill to {} copies {copy}", address(column, row));
                self.run_active("fill.auto", &[&address(column, row), &copy.to_string()], cx);
            }
            Drag::Fill { to: None } | Drag::Headers { .. } => {}
        }
    }

    /// Extends a header drag to the one under the pointer.
    fn drag_headers(
        &mut self,
        column: bool,
        last: u32,
        add: bool,
        event: &MouseMoveEvent,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let read = tab.view.read(cx);
        let (x, y) = read.twips_at(event.position - read.origin());
        let geometry = &tab.extra.geometry;
        let index = if column {
            geometry.columns.at(x)
        } else {
            geometry.rows.at(y)
        };
        if index == last {
            return;
        }
        self.drag = Some(Drag::Headers {
            column,
            last: index,
            add,
        });
        // As Shift+click: from the anchor to here.
        self.select_header(column, index, &bits(true, add), cx);
    }
}
