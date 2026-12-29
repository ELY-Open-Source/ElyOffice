//! Paragraph and table borders: one line, and the edges it draws.

use ely_gpui_component::{
    buttons::{Button, ToggleButton, ToggleItem},
    forms::{Choice, ColorPalette, ColorSwatch, Select},
    overlays::Popover,
    theme::ControlSize,
};
use ely_office::panel::{Panel as _, row};
use gpui::{
    AnyElement, Context, Hsla, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, div, rgb,
};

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

/// Marks for a table's Left, Right, Top, Bottom, inner rows' and columns' edges.
const TABLE_PRESETS: [(&str, &str); 12] = [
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

/// Parses `.uno:BorderOuter` ("L;R;T;B") into active edge flags.
pub(super) fn parse_border_edges(state: &str) -> Option<[bool; 4]> {
    let mut parts = state.split(';');
    let edges = [
        parts.next()? != "none",
        parts.next()? != "none",
        parts.next()? != "none",
        parts.next()? != "none",
    ];
    if parts.next().is_some() {
        return None;
    }
    Some(edges)
}

/// Whether `marks` matches the live outer edges.
fn preset_active(marks: &str, edges: [bool; 4]) -> bool {
    match marks {
        "1111" => edges.iter().all(|&on| on),
        "xxxx" => edges.iter().all(|&on| !on),
        "1000" => edges[0],
        "0100" => edges[1],
        "0010" => edges[2],
        "0001" => edges[3],
        _ => false,
    }
}

/// The line the border buttons draw.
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
        let state = self.state(".uno:BorderOuter", cx);
        let mixed = state.as_deref() == Some(ely_lok::MIXED);
        let live = state.as_deref().and_then(parse_border_edges);
        row(PRESETS
            .iter()
            .map(|(marks, key)| self.border_edge_button(marks, key, live, mixed, cx)))
    }

    /// The table border preset buttons.
    pub(super) fn table_border_edges(&self, cx: &Context<Self>) -> AnyElement {
        row(TABLE_PRESETS.map(|(marks, key)| {
            let this = cx.entity().downgrade();
            div()
                .debug_selector(move || key.into())
                .child(
                    Button::new(key, Docs::text(cx, key, &[]))
                        .size(ControlSize::Sm)
                        .on_click(move |_, _, cx| {
                            this.update(cx, |props, cx| {
                                props.draw_border("table.borders", marks, cx)
                            })
                            .ok();
                        }),
                )
                .into_any_element()
        }))
    }

    /// The line's style, width and color, in `group`'s row.
    pub(super) fn border_line_row(&self, group: &'static str, cx: &Context<Self>) -> AnyElement {
        row([
            self.border_style(group, cx),
            self.border_width(group, cx),
            self.border_color(group, cx),
        ])
    }

    fn border_edge_button(
        &self,
        marks: &'static str,
        key: &str,
        live: Option<[bool; 4]>,
        mixed: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let this = cx.entity().downgrade();
        let label = Docs::text(cx, key, &[]);
        let id = SharedString::from(format!("doc-para-border-{marks}"));
        if live.is_some() || mixed {
            let active = live.is_some_and(|edges| preset_active(marks, edges));
            let item = ToggleItem::new(id.clone()).label(label.clone()).name(label);
            return ToggleButton::new(id, item, active)
                .mixed(mixed)
                .size(ControlSize::Sm)
                .on_toggle(move |_, _, cx| {
                    this.update(cx, |props, cx| {
                        props.draw_border("paragraph.border", marks, cx)
                    })
                    .ok();
                })
                .into_any_element();
        }
        Button::new(id, label)
            .size(ControlSize::Sm)
            .on_click(move |_, _, cx| {
                this.update(cx, |props, cx| {
                    props.draw_border("paragraph.border", marks, cx)
                })
                .ok();
            })
            .into_any_element()
    }

    fn draw_border(&mut self, command: &str, marks: &str, cx: &mut Context<Self>) {
        let values: Vec<String> = marks
            .chars()
            .map(|mark| self.border_line.edge(mark))
            .collect();
        let values: Vec<&str> = values.iter().map(String::as_str).collect();
        self.run(command, &values, cx);
    }

    fn border_style(&self, group: &str, cx: &Context<Self>) -> AnyElement {
        let choices: Vec<Choice> = STYLES
            .iter()
            .map(|(style, sample, key)| {
                let name = Docs::text(cx, key, &[]);
                Choice::new(style.to_string(), format!("{sample}  {name}"))
            })
            .collect();
        let this = cx.entity().downgrade();
        let id = SharedString::from(format!("doc-{group}-line-style"));
        let place = id.to_string();
        let select = Select::new(id, choices)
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
            });
        div()
            .debug_selector(move || place)
            .child(select)
            .into_any_element()
    }

    fn border_width(&self, group: &str, cx: &Context<Self>) -> AnyElement {
        let choices: Vec<Choice> = WIDTHS
            .iter()
            .map(|(width, key)| Choice::new(width.to_string(), Docs::text(cx, key, &[])))
            .collect();
        let this = cx.entity().downgrade();
        Select::new(
            SharedString::from(format!("doc-{group}-line-width")),
            choices,
        )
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

    fn border_color(&self, group: &'static str, cx: &Context<Self>) -> AnyElement {
        let current = self.border_line.color;
        let this = cx.entity().downgrade();
        Popover::with_opener(
            SharedString::from(format!("doc-{group}-line-popover")),
            move |toggle| {
                ColorSwatch::new(
                    SharedString::from(format!("doc-{group}-line-swatch")),
                    Hsla::from(rgb(current)),
                )
                .tooltip(format!("#{current:06X}"))
                .on_click(move |window, cx| toggle(window, cx))
            },
            move |close, _, _| {
                let swatches = LINES.map(|color| (format!("#{color:06X}"), Hsla::from(rgb(color))));
                let this = this.clone();
                ColorPalette::new(
                    SharedString::from(format!("doc-{group}-line")),
                    swatches.clone(),
                )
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
    use super::{Line, parse_border_edges, preset_active};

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

    #[test]
    fn border_outer_state_parses_live_edges() {
        let bottom = parse_border_edges("none;none;none;0:35:16711680").expect("bottom");
        assert_eq!(bottom, [false, false, false, true]);
        assert!(preset_active("0001", bottom));
        assert!(!preset_active("1111", bottom));
        assert!(!preset_active("xxxx", bottom));
        let all = parse_border_edges("0:18:0;0:18:0;0:18:0;0:18:0").expect("all");
        assert!(preset_active("1111", all));
        let none = parse_border_edges("none;none;none;none").expect("none");
        assert!(preset_active("xxxx", none));
        assert_eq!(parse_border_edges("none;none"), None);
    }
}
