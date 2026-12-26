//! Table cell borders: edges, line style, width and color.

use ely_gpui_component::{
    buttons::Button,
    forms::{Choice, Select},
    theme::ControlSize,
};
use ely_office::panel::{color_state, palette, row};
use gpui::{AnyElement, Context, IntoElement as _, SharedString};

use super::Props;
use crate::docs::Docs;

/// Line styles: kernel number, sample, label key.
const STYLES: [(i64, &str, &str); 7] = [
    (0, "────", "table.format.line_solid"),
    (1, "┈┈┈┈", "table.format.line_dotted"),
    (2, "─ ─ ─", "table.format.line_dashed"),
    (14, "╌╌╌╌", "table.format.line_fine"),
    (16, "─ · ─", "table.format.line_dash_dot"),
    (17, "─ ·· ─", "table.format.line_dash_dot_dot"),
    (3, "════", "table.format.line_double"),
];

/// Line widths in twips and label keys.
const WIDTHS: [(i64, &str); 5] = [
    (5, "table.format.width_hair"),
    (10, "table.format.width_thin"),
    (20, "table.format.width_medium"),
    (30, "table.format.width_thick"),
    (50, "table.format.width_heavy"),
];

/// Marks for L, R, T, B, H, V edges.
const PRESETS: [(&str, &str); 12] = [
    ("111111", "table.format.borders_all"),
    ("111100", "table.format.borders_outer"),
    ("000011", "table.format.borders_inner"),
    ("000010", "table.format.borders_inner_h"),
    ("000001", "table.format.borders_inner_v"),
    ("001000", "table.format.borders_top"),
    ("000100", "table.format.borders_bottom"),
    ("100000", "table.format.borders_left"),
    ("010000", "table.format.borders_right"),
    ("001100", "table.format.borders_rows"),
    ("110000", "table.format.borders_columns"),
    ("xxxxxx", "table.format.borders_none"),
];

/// Selected border style and width in twips.
#[derive(Clone, Copy)]
pub(super) struct Line {
    style: i64,
    width: i64,
}

impl Default for Line {
    fn default() -> Self {
        Line {
            style: 0,
            width: 10,
        }
    }
}

impl Line {
    /// Edge argument for one preset mark.
    pub(super) fn edge(mark: char) -> &'static str {
        match mark {
            '1' => "0:18:0",
            'x' => "none",
            _ => "keep",
        }
    }

    /// Style, inner width and outer width for `.uno:LineStyle`.
    pub(super) fn style_args(self) -> [String; 3] {
        let (inner, outer) = if self.style == 3 {
            let stroke = (self.width / 2).max(10);
            (stroke, stroke)
        } else {
            (0, self.width)
        };
        [self.style.to_string(), inner.to_string(), outer.to_string()]
    }
}

impl Props {
    /// Edge preset buttons for the active table selection.
    pub(super) fn table_border_edges(&self, cx: &Context<Self>) -> AnyElement {
        row(PRESETS
            .iter()
            .map(|(marks, key)| self.table_edge_button(marks, key, cx)))
    }

    /// Line style, width and live border color controls.
    pub(super) fn table_border_line(&self, cx: &Context<Self>) -> AnyElement {
        let color = palette(
            &cx.entity(),
            "table.line_color",
            (
                color_state(self, ".uno:FrameLineColor", cx),
                "office.props.automatic",
            ),
            None,
            cx,
        );
        row([self.table_line_style(cx), self.table_line_width(cx), color])
    }

    fn table_edge_button(&self, marks: &'static str, key: &str, cx: &Context<Self>) -> AnyElement {
        let this = cx.entity().downgrade();
        Button::new(
            SharedString::from(format!("doc-table-border-{marks}")),
            Docs::text(cx, key, &[]),
        )
        .size(ControlSize::Sm)
        .on_click(move |_, _, cx| {
            this.update(cx, |props, cx| props.draw_table_border(marks, cx))
                .ok();
        })
        .into_any_element()
    }

    fn draw_table_border(&mut self, marks: &str, cx: &mut Context<Self>) {
        let values: Vec<&str> = marks.chars().map(Line::edge).collect();
        self.run("table.borders", &values, cx);
    }

    fn apply_table_line(&mut self, cx: &mut Context<Self>) {
        let args = self.table_line.style_args();
        let values: Vec<&str> = args.iter().map(String::as_str).collect();
        self.run("table.line_style", &values, cx);
    }

    fn table_line_style(&self, cx: &Context<Self>) -> AnyElement {
        let choices: Vec<Choice> = STYLES
            .iter()
            .map(|(style, sample, key)| {
                let name = Docs::text(cx, key, &[]);
                Choice::new(style.to_string(), format!("{sample}  {name}"))
            })
            .collect();
        let this = cx.entity().downgrade();
        Select::new("doc-table-line-style", choices)
            .label(Docs::text(cx, "table.format.line_style", &[]))
            .selected(self.table_line.style.to_string())
            .size(ControlSize::Sm)
            .on_change(move |value, _, cx| {
                if let Ok(style) = value.parse() {
                    this.update(cx, |props, cx| {
                        props.table_line.style = style;
                        props.apply_table_line(cx);
                        cx.notify();
                    })
                    .ok();
                }
            })
            .into_any_element()
    }

    fn table_line_width(&self, cx: &Context<Self>) -> AnyElement {
        let choices: Vec<Choice> = WIDTHS
            .iter()
            .map(|(width, key)| Choice::new(width.to_string(), Docs::text(cx, key, &[])))
            .collect();
        let this = cx.entity().downgrade();
        Select::new("doc-table-line-width", choices)
            .label(Docs::text(cx, "table.format.line_width", &[]))
            .selected(self.table_line.width.to_string())
            .size(ControlSize::Sm)
            .on_change(move |value, _, cx| {
                if let Ok(width) = value.parse() {
                    this.update(cx, |props, cx| {
                        props.table_line.width = width;
                        props.apply_table_line(cx);
                        cx.notify();
                    })
                    .ok();
                }
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::Line;

    #[test]
    fn table_border_marks_and_line_args_map_cleanly() {
        assert_eq!(Line::edge('1'), "0:18:0");
        assert_eq!(Line::edge('x'), "none");
        assert_eq!(Line::edge('0'), "keep");
        let dashed = Line {
            style: 2,
            width: 30,
        };
        assert_eq!(dashed.style_args(), ["2", "0", "30"]);
        let double = Line { style: 3, width: 5 };
        assert_eq!(double.style_args(), ["3", "10", "10"]);
    }
}
