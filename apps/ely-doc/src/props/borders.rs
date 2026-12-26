//! Paragraph borders: line style, width, color and edges.

use ely_gpui_component::{
    buttons::Button,
    forms::{Choice, ColorPalette, ColorSwatch, Select},
    overlays::Popover,
    theme::ControlSize,
};
use ely_office::panel::row;
use gpui::{AnyElement, Context, Hsla, IntoElement as _, SharedString, rgb};

use super::Props;
use crate::docs::Docs;

/// Border line colors, 0xRRGGBB.
const LINES: [u32; 10] = [
    0x000000, 0x595959, 0x7F7F7F, 0xBFBFBF, 0xC00000, 0xED7D31, 0xFFC000, 0x70AD47, 0x4472C4,
    0x7030A0,
];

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

/// Border line widths in 1/100 mm and label keys.
const WIDTHS: [(i64, &str); 5] = [
    (9, "table.format.width_hair"),
    (18, "table.format.width_thin"),
    (35, "table.format.width_medium"),
    (53, "table.format.width_thick"),
    (88, "table.format.width_heavy"),
];

/// A double line shows nothing narrower.
const DOUBLE_MIN: i64 = 35;

/// Marks for Left, Right, Top, Bottom edges.
const PRESETS: [(&str, &str); 6] = [
    ("1111", "doc.props.borders_all"),
    ("0010", "doc.props.borders_top"),
    ("0001", "doc.props.borders_bottom"),
    ("1000", "doc.props.borders_left"),
    ("0100", "doc.props.borders_right"),
    ("xxxx", "doc.props.borders_none"),
];

/// The line the paragraph border buttons draw.
#[derive(Clone, Copy)]
pub(super) struct Line {
    style: i64,
    width: i64,
    color: u32,
}

impl Default for Line {
    fn default() -> Self {
        Line {
            style: 0,
            width: 18,
            color: 0,
        }
    }
}

impl Line {
    /// The edge value for one preset mark.
    pub(super) fn edge(self, mark: char) -> String {
        match mark {
            '1' => {
                let width = if self.style == 3 {
                    self.width.max(DOUBLE_MIN)
                } else {
                    self.width
                };
                format!("{}:{}:{}", self.style, width, self.color)
            }
            'x' => "none".into(),
            _ => "keep".into(),
        }
    }
}

impl Props {
    /// The paragraph border preset buttons.
    pub(super) fn border_edges(&self, cx: &Context<Self>) -> AnyElement {
        row(PRESETS
            .iter()
            .map(|(marks, key)| self.border_edge_button(marks, key, cx)))
    }

    /// Style, width and color controls for paragraph borders.
    pub(super) fn border_line_row(&self, cx: &Context<Self>) -> AnyElement {
        row([
            self.border_style(cx),
            self.border_width(cx),
            self.border_color(cx),
        ])
    }

    fn border_edge_button(&self, marks: &'static str, key: &str, cx: &Context<Self>) -> AnyElement {
        let this = cx.entity().downgrade();
        Button::new(
            SharedString::from(format!("doc-para-border-{marks}")),
            Docs::text(cx, key, &[]),
        )
        .size(ControlSize::Sm)
        .on_click(move |_, _, cx| {
            this.update(cx, |props, cx| props.draw_border(marks, cx))
                .ok();
        })
        .into_any_element()
    }

    fn draw_border(&mut self, marks: &str, cx: &mut Context<Self>) {
        let values: Vec<String> = marks
            .chars()
            .map(|mark| self.border_line.edge(mark))
            .collect();
        let values: Vec<&str> = values.iter().map(String::as_str).collect();
        self.run("paragraph.border", &values, cx);
    }

    fn border_style(&self, cx: &Context<Self>) -> AnyElement {
        let choices: Vec<Choice> = STYLES
            .iter()
            .map(|(style, sample, key)| {
                let name = Docs::text(cx, key, &[]);
                Choice::new(style.to_string(), format!("{sample}  {name}"))
            })
            .collect();
        let this = cx.entity().downgrade();
        Select::new("doc-para-line-style", choices)
            .label(Docs::text(cx, "table.format.line_style", &[]))
            .selected(self.border_line.style.to_string())
            .size(ControlSize::Sm)
            .on_change(move |value, _, cx| {
                if let Ok(style) = value.parse() {
                    this.update(cx, |props, cx| {
                        props.border_line.style = style;
                        cx.notify();
                    })
                    .ok();
                }
            })
            .into_any_element()
    }

    fn border_width(&self, cx: &Context<Self>) -> AnyElement {
        let choices: Vec<Choice> = WIDTHS
            .iter()
            .map(|(width, key)| Choice::new(width.to_string(), Docs::text(cx, key, &[])))
            .collect();
        let this = cx.entity().downgrade();
        Select::new("doc-para-line-width", choices)
            .label(Docs::text(cx, "table.format.line_width", &[]))
            .selected(self.border_line.width.to_string())
            .size(ControlSize::Sm)
            .on_change(move |value, _, cx| {
                if let Ok(width) = value.parse() {
                    this.update(cx, |props, cx| {
                        props.border_line.width = width;
                        cx.notify();
                    })
                    .ok();
                }
            })
            .into_any_element()
    }

    fn border_color(&self, cx: &Context<Self>) -> AnyElement {
        let current = self.border_line.color;
        let this = cx.entity().downgrade();
        Popover::with_opener(
            "doc-para-line-popover",
            move |toggle| {
                ColorSwatch::new("doc-para-line-swatch", Hsla::from(rgb(current)))
                    .tooltip(format!("#{current:06X}"))
                    .on_click(move |window, cx| toggle(window, cx))
            },
            move |close, _, _| {
                let swatches = LINES.map(|color| (format!("#{color:06X}"), Hsla::from(rgb(color))));
                let this = this.clone();
                ColorPalette::new("doc-para-line", swatches.clone())
                    .columns(5)
                    .selected(rgb(current))
                    .on_change(move |color, window, cx| {
                        if let Some(at) = swatches.iter().position(|(_, swatch)| *swatch == color) {
                            close(window, cx);
                            this.update(cx, |props, cx| {
                                props.border_line.color = LINES[at];
                                cx.notify();
                            })
                            .ok();
                        }
                    })
            },
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::Line;

    #[test]
    fn paragraph_border_edges_follow_the_marks() {
        let line = Line {
            style: 0,
            width: 35,
            color: 0xFF0000,
        };
        assert_eq!(line.edge('1'), "0:35:16711680");
        assert_eq!(line.edge('x'), "none");
        assert_eq!(line.edge('0'), "keep");
        let double = Line {
            style: 3,
            width: 9,
            color: 0,
        };
        assert_eq!(double.edge('1'), "3:35:0");
    }
}
