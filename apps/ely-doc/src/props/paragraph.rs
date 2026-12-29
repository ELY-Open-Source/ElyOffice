//! The paragraph group: alignment, spacing, borders, flow, tabs (DOC-03).

use ely_gpui_component::{
    buttons::{Button, ToggleButton, ToggleItem},
    data_display::PropertyGroup,
    forms::{Choice, NumberInput, Select},
    primitives::IconName,
    theme::ControlSize,
};
use ely_lok::TabAlign;
use ely_office::panel::{Panel as _, button, color_state, muted, palette, row, send, toggle};
use gpui::{AnyElement, Context, IntoElement, ParentElement as _, SharedString, Styled as _, div};

use super::{Props, pairs::mm100_of_twips};
use crate::docs::Docs;

/// The kernel's spacing state: "upper,lower" in 1/100 mm.
pub(super) const SPACING: &str = ".uno:ULSpacing";

/// The kernel's line spacing state: "mode,height".
const LINE_SPACING: &str = ".uno:LineSpacing";
/// The kernel's first-line state: "hundredths,unit".
pub(super) const FIRST_LINE: &str = ".uno:ElyFirstLineChars";
/// Direct paragraph indents: "left,right,first" in twips.
pub(super) const PARA_INDENT: &str = ".uno:ElyParaIndent";
/// Characters the field takes, as the command does.
const FIRST_LINE_RANGE: std::ops::RangeInclusive<f64> = -20.0..=20.0;

/// Twips in one centimeter.
const TWIPS_PER_CM: f64 = 567.0;
/// Standard hanging indent (0.5 in) in twips.
const HANGING_TWIPS: &str = "720";

/// Reads "left,right,first" in twips; "?" is mixed.
pub(super) fn parse_para_indent(state: &str) -> Option<[Option<i32>; 3]> {
    let mut parts = state.split(',');
    let side = |raw: &str| -> Option<Option<i32>> {
        if raw == "?" {
            Some(None)
        } else {
            Some(Some(raw.parse::<i32>().ok()?))
        }
    };
    let values = [
        side(parts.next()?)?,
        side(parts.next()?)?,
        side(parts.next()?)?,
    ];
    if parts.next().is_some() {
        return None;
    }
    Some(values)
}

/// Reads `.uno:LineSpacing` ("mode,height") into mode and value.
pub(super) fn parse_line_spacing(state: &str) -> Option<(LineMode, f64)> {
    let (mode, height) = state.split_once(',')?;
    let height: i32 = height.parse().ok()?;
    match mode {
        "0" => Some((LineMode::Multiple, f64::from(height) / 100.0)),
        "1" => Some((LineMode::AtLeast, f64::from(height) * 72.0 / 2540.0)),
        "3" => Some((LineMode::Exact, f64::from(height) * 72.0 / 2540.0)),
        _ => None,
    }
}

/// How a line spacing value counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum LineMode {
    #[default]
    Multiple,
    AtLeast,
    Exact,
}

impl LineMode {
    /// The value it starts with when picked.
    fn first_value(self) -> f64 {
        match self {
            Self::Multiple => 1.15,
            Self::AtLeast | Self::Exact => 14.0,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Multiple => "multiple",
            Self::AtLeast => "at_least",
            Self::Exact => "exact",
        }
    }

    fn from_key(key: &str) -> Self {
        match key {
            "at_least" => Self::AtLeast,
            "exact" => Self::Exact,
            _ => Self::Multiple,
        }
    }
}

/// `value` at the places its field shows.
fn rounded(value: f64, places: usize) -> f64 {
    let scale = 10_f64.powi(places as i32);
    (value * scale).round() / scale
}

/// The limits, widened to hold the document's own value.
fn holding((min, max): (f64, f64), value: f64) -> (f64, f64) {
    (min.min(value), max.max(value))
}

fn twips_of_cm(cm: f64) -> i32 {
    (cm * TWIPS_PER_CM).round() as i32
}

/// Converts custom line spacing to kernel arguments; the field limits.
pub(super) fn line_spacing_args(mode: LineMode, value: f64) -> (&'static str, String) {
    match mode {
        LineMode::Multiple => {
            let percent = (value * 100.0).round() as i32;
            ("0", percent.to_string())
        }
        LineMode::AtLeast => {
            let mm100 = mm100_of_twips((value * 20.0).round() as i32);
            ("1", mm100.to_string())
        }
        LineMode::Exact => {
            let mm100 = mm100_of_twips((value * 20.0).round() as i32);
            ("3", mm100.to_string())
        }
    }
}

/// A first-line indent as the kernel holds it.
#[derive(Debug, PartialEq)]
pub(super) enum FirstLine {
    /// CJK characters of the line's own font.
    Characters(f64),
    Centimeters(f64),
    Ems(f64),
}

/// Reads "200,ic", "42500,twip" or "200,em".
pub(super) fn first_line(state: &str) -> Option<FirstLine> {
    let (hundredths, unit) = state.split_once(',')?;
    let value = f64::from(hundredths.parse::<i32>().ok()?) / 100.0;
    match unit {
        "ic" => Some(FirstLine::Characters(value)),
        "twip" => Some(FirstLine::Centimeters(value / TWIPS_PER_CM)),
        "em" => Some(FirstLine::Ems(value)),
        _ => None,
    }
}

impl Props {
    pub(super) fn paragraph_group(&self, cx: &mut Context<Self>) -> PropertyGroup {
        let tip = |key: &str| Docs::text(cx, key, &[]);
        let align = row([
            toggle(
                self,
                "paragraph.left",
                (Some(IconName::AlignLeft), ""),
                ("doc.props.left", "doc.why.selection"),
                cx,
            ),
            toggle(
                self,
                "paragraph.center",
                (Some(IconName::AlignCenter), ""),
                ("doc.props.center", "doc.why.selection"),
                cx,
            ),
            toggle(
                self,
                "paragraph.right",
                (Some(IconName::AlignRight), ""),
                ("doc.props.right", "doc.why.selection"),
                cx,
            ),
            toggle(
                self,
                "paragraph.justify",
                (Some(IconName::AlignJustify), ""),
                ("doc.props.justify", "doc.why.selection"),
                cx,
            ),
        ]);
        let line = row([
            toggle(
                self,
                "paragraph.spacing_1",
                (None, "1"),
                ("", "doc.why.selection"),
                cx,
            ),
            toggle(
                self,
                "paragraph.spacing_115",
                (None, "1.15"),
                ("", "doc.why.selection"),
                cx,
            ),
            toggle(
                self,
                "paragraph.spacing_15",
                (None, "1.5"),
                ("", "doc.why.selection"),
                cx,
            ),
            toggle(
                self,
                "paragraph.spacing_2",
                (None, "2"),
                ("", "doc.why.selection"),
                cx,
            ),
        ]);
        let lists = row([
            toggle(
                self,
                "list.bullets",
                (Some(IconName::List), ""),
                ("doc.props.bullets", "doc.why.selection"),
                cx,
            ),
            toggle(
                self,
                "list.numbering",
                (Some(IconName::ListOrdered), ""),
                ("doc.props.numbering", "doc.why.selection"),
                cx,
            ),
            button(
                self,
                "list.higher",
                "doc.props.promote",
                "doc.why.selection",
                cx,
            ),
            button(
                self,
                "list.deeper",
                "doc.props.demote",
                "doc.why.selection",
                cx,
            ),
        ]);
        let mut group = PropertyGroup::new(tip("doc.props.paragraph"))
            .row(tip("doc.props.align"), align)
            .row(
                tip("doc.props.indent"),
                row([
                    button(
                        self,
                        "paragraph.outdent",
                        "doc.props.less",
                        "doc.why.selection",
                        cx,
                    ),
                    button(
                        self,
                        "paragraph.indent",
                        "doc.props.more",
                        "doc.why.selection",
                        cx,
                    ),
                ]),
            )
            .row(
                tip("doc.props.move_paragraph"),
                row([
                    button(
                        self,
                        "paragraph.move_up",
                        "doc.props.move_up",
                        "doc.why.selection",
                        cx,
                    ),
                    button(
                        self,
                        "paragraph.move_down",
                        "doc.props.move_down",
                        "doc.why.selection",
                        cx,
                    ),
                ]),
            );
        if let Some(indents) = self
            .state(PARA_INDENT, cx)
            .as_deref()
            .and_then(parse_para_indent)
        {
            group = group
                .row(
                    tip("doc.props.indent_left"),
                    self.direct_indent_field("left", "doc.props.indent_left", indents[0], cx),
                )
                .row(
                    tip("doc.props.indent_right"),
                    self.direct_indent_field("right", "doc.props.indent_right", indents[1], cx),
                )
                .row(
                    tip("doc.props.indent_first"),
                    row([
                        self.direct_indent_field("first", "doc.props.indent_first", indents[2], cx),
                        self.hanging_button(indents[2], cx),
                    ]),
                );
        }
        group
            .row(tip("doc.props.first_line"), self.first_line_field(cx))
            .row(tip("doc.props.line"), line)
            .row(tip("doc.props.line_custom"), self.custom_line_spacing(cx))
            .row(tip("doc.props.above"), self.spacing(false, cx))
            .row(tip("doc.props.below"), self.spacing(true, cx))
            .row(tip("doc.props.lists"), lists)
            .row(tip("doc.props.list_levels"), self.levels_menu(cx))
            .row(tip("doc.props.tabs"), self.tabs(cx))
            .row(tip("doc.props.borders"), self.border_edges(cx))
            .row(
                tip("doc.props.border_line"),
                self.border_line_row("para", cx),
            )
            .row(
                tip("doc.props.shading"),
                palette(
                    &cx.entity(),
                    "paragraph.shading",
                    (
                        color_state(self, ".uno:BackgroundColor", cx),
                        "office.props.automatic",
                    ),
                    Some(("doc.props.no_highlight", "paragraph.shading", "-1")),
                    cx,
                ),
            )
            .row(
                tip("doc.props.keep_next"),
                self.flow_control(
                    "doc-props-keep-next",
                    ".uno:ParaKeepTogether",
                    "paragraph.keep_next",
                    ("true", "false"),
                    cx,
                ),
            )
            .row(
                tip("doc.props.keep_lines"),
                self.flow_control(
                    "doc-props-keep-lines",
                    ".uno:ParaSplit",
                    "paragraph.split",
                    ("false", "true"),
                    cx,
                ),
            )
    }

    /// Custom line spacing; picking a way applies it.
    pub(super) fn custom_line_spacing(&self, cx: &Context<Self>) -> AnyElement {
        let this = cx.entity();
        let state = self.state(LINE_SPACING, cx);
        let live = state.as_deref().and_then(parse_line_spacing);
        let hint = match state.as_deref() {
            Some(ely_lok::MIXED) => Docs::text(cx, "office.props.mixed", &[]),
            _ => "—".into(),
        };
        let mut ways = Select::new(
            "doc-props-line-mode",
            [
                Choice::new("multiple", Docs::text(cx, "doc.props.line_multiple", &[])),
                Choice::new("at_least", Docs::text(cx, "doc.props.line_at_least", &[])),
                Choice::new("exact", Docs::text(cx, "doc.props.line_exact", &[])),
            ],
        )
        .label(Docs::text(cx, "doc.props.line_custom", &[]))
        .placeholder(hint.clone())
        .size(ControlSize::Sm)
        .on_change({
            let this = this.clone();
            move |way, _, cx| {
                let next = LineMode::from_key(way.as_ref());
                if live.is_none_or(|(now, _)| now != next) {
                    this.update(cx, |props, cx| {
                        props.set_line_spacing(next, next.first_value(), cx)
                    })
                }
            }
        });
        if let Some((mode, _)) = live {
            ways = ways.selected(mode.key());
        }
        let (mode, value) = live.unwrap_or_default();
        let (min, max, step, precision) = match mode {
            LineMode::Multiple => (0.5, 10.0, 0.05, 2),
            LineMode::AtLeast | LineMode::Exact => (1.0, 200.0, 1.0, 1),
        };
        let shown = live.map(|(mode, value)| line_spacing_args(mode, rounded(value, precision)));
        let (min, max) = holding((min, max), rounded(value, precision));
        let field = NumberInput::new("doc-props-line-value", value)
            .label(Docs::text(cx, "doc.props.line_custom", &[]))
            .range(min, max)
            .step(step)
            .precision(precision)
            .size(ControlSize::Sm)
            .on_commit(move |value, _, cx| {
                // Leaving the field untyped commits what it shows.
                if shown.as_ref() != Some(&line_spacing_args(mode, value)) {
                    this.update(cx, |props, cx| props.set_line_spacing(mode, value, cx))
                }
            });
        let field = match live {
            Some(_) => field,
            None => field.blank(hint),
        };
        row([
            ways.into_any_element(),
            div().w_full().max_w_24().child(field).into_any_element(),
        ])
    }

    /// Sets the selection's line spacing one way.
    pub(super) fn set_line_spacing(&mut self, mode: LineMode, value: f64, cx: &mut Context<Self>) {
        let (mode, height) = line_spacing_args(mode, value);
        self.run("paragraph.line_spacing", &[mode, &height], cx);
    }

    /// Direct left, right or first-line indent in centimeters.
    pub(super) fn direct_indent_field(
        &self,
        side: &'static str,
        label_key: &str,
        twips: Option<i32>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let cm = twips.map_or(0.0, |v| f64::from(v) / TWIPS_PER_CM);
        let (min, max) = holding((-20.0, 20.0), rounded(cm, 2));
        let this = cx.entity();
        let field = NumberInput::new(SharedString::from(format!("doc-props-indent-{side}")), cm)
            .label(Docs::text(cx, label_key, &[]))
            .range(min, max)
            .step(0.25)
            .precision(2)
            .size(ControlSize::Sm)
            .on_commit(move |wanted, _, cx| {
                // Leaving the field untyped commits what it shows.
                if twips.is_some() && rounded(wanted, 2) == rounded(cm, 2) {
                    return;
                }
                let value = twips_of_cm(wanted).to_string();
                this.update(cx, |props, cx| {
                    props.run("paragraph.indent_set", &[side, &value], cx)
                })
            });
        let field = match twips {
            Some(_) => field,
            None => field.blank(Docs::text(cx, "office.props.mixed", &[])),
        };
        div().w_full().max_w_32().child(field).into_any_element()
    }

    /// Hangs each paragraph from its own left indent, or stops.
    fn hanging_button(&self, first_twips: Option<i32>, cx: &Context<Self>) -> AnyElement {
        let active = first_twips.is_some_and(|v| v < 0);
        let this = cx.entity();
        let label = Docs::text(cx, "doc.props.indent_hanging", &[]);
        let item = ToggleItem::new("doc-props-indent-hanging")
            .label(label.clone())
            .name(label);
        ToggleButton::new("doc-props-indent-hanging", item, active)
            .mixed(first_twips.is_none())
            .size(ControlSize::Sm)
            .on_toggle(move |_, _, cx| {
                let target = if active { "0" } else { HANGING_TWIPS };
                send(&this, "paragraph.indent_set", &["hanging", target], cx)
            })
            .into_any_element()
    }

    /// An On/Off toggle; `on` is the state that shows on.
    fn flow_control(
        &self,
        id: &'static str,
        uno: &'static str,
        command: &'static str,
        (on, off): (&'static str, &'static str),
        cx: &Context<Self>,
    ) -> AnyElement {
        let Some(state) = self.state(uno, cx) else {
            return muted("—".into(), cx);
        };
        let active = state.as_ref() == on;
        let this = cx.entity();
        let key = if active {
            "doc.props.on"
        } else {
            "doc.props.off"
        };
        let label = Docs::text(cx, key, &[]);
        let item = ToggleItem::new(id).label(label.clone()).name(label);
        ToggleButton::new(id, item, active)
            .mixed(state.as_ref() == ely_lok::MIXED)
            .disabled(state.as_ref() == "disabled")
            .size(ControlSize::Sm)
            .on_toggle(move |_, _, cx| send(&this, command, &[if active { off } else { on }], cx))
            .into_any_element()
    }

    /// The first-line indent in characters; other units hint.
    pub(super) fn first_line_field(&self, cx: &Context<Self>) -> AnyElement {
        let state = self.state(FIRST_LINE, cx);
        let mixed = state.as_deref() == Some(ely_lok::MIXED);
        let held = state.as_deref().and_then(first_line);
        if !mixed && held.is_none() {
            return muted("—".into(), cx);
        }
        // No count the field can show: it stays empty.
        let (characters, hint) = match held {
            Some(FirstLine::Characters(characters)) if FIRST_LINE_RANGE.contains(&characters) => {
                (characters, None)
            }
            Some(FirstLine::Characters(characters)) => (0.0, Some(format!("{characters}").into())),
            Some(FirstLine::Centimeters(cm)) if cm != 0.0 => (
                0.0,
                Some(Docs::text(
                    cx,
                    "doc.props.cm",
                    &[("n", &format!("{cm:.2}"))],
                )),
            ),
            Some(FirstLine::Ems(ems)) => (0.0, Some(format!("{ems} em").into())),
            Some(FirstLine::Centimeters(_)) => (0.0, None),
            None => (0.0, Some(Docs::text(cx, "office.props.mixed", &[]))),
        };
        let hundredths = |characters: f64| (characters * 100.0).round() as i32;
        let shown = hint.is_none().then(|| hundredths(characters));
        let this = cx.entity();
        let field = NumberInput::new("doc-props-first-line", characters)
            .label(Docs::text(cx, "doc.props.first_line", &[]))
            .range(*FIRST_LINE_RANGE.start(), *FIRST_LINE_RANGE.end())
            .step(1.0)
            .precision(2)
            .size(ControlSize::Sm)
            .on_commit(move |wanted, _, cx| {
                // Leaving the field untyped commits what it shows.
                if shown == Some(hundredths(wanted)) {
                    return;
                }
                let wanted = hundredths(wanted).to_string();
                this.update(cx, |props, cx| {
                    props.run("paragraph.first_line", &[&wanted], cx)
                })
            });
        let field = match hint {
            Some(hint) => field.blank(hint),
            None => field,
        };
        div().w_full().max_w_32().child(field).into_any_element()
    }

    /// Space above or below, in points; editable when mixed.
    pub(super) fn spacing(&self, below: bool, cx: &Context<Self>) -> AnyElement {
        let mixed = self.state(SPACING, cx).as_deref() == Some(ely_lok::MIXED);
        let (upper, lower) = match self.pair(SPACING, cx) {
            Some(pair) => pair,
            None if mixed => (0, 0),
            None => return muted("—".into(), cx),
        };
        let this = cx.entity();
        let (id, label, mine) = match below {
            true => ("doc-props-below", "doc.props.below", lower),
            false => ("doc-props-above", "doc.props.above", upper),
        };
        let points = f64::from(mine) * 72.0 / 2540.0;
        let shown = (!mixed).then(|| rounded(points, 1));
        let (min, max) = holding((0.0, 283.0), rounded(points, 1));
        let field = NumberInput::new(id, points)
            .label(Docs::text(cx, label, &[]))
            .range(min, max)
            .step(1.0)
            .precision(1)
            .size(ControlSize::Sm)
            .on_commit(move |points, _, cx| {
                // Leaving the field untyped commits what it shows.
                if shown == Some(rounded(points, 1)) {
                    return;
                }
                let twips = (points * 20.0).round() as i32;
                this.update(cx, |props, cx| props.set_spacing(below, twips, cx))
            });
        let field = match mixed {
            true => field.blank(Docs::text(cx, "office.props.mixed", &[])),
            false => field,
        };
        div().w_full().max_w_32().child(field).into_any_element()
    }

    /// Sets one side; mixed paragraphs each keep the other.
    pub(super) fn set_spacing(&mut self, below: bool, twips: i32, cx: &mut Context<Self>) {
        if self.state(SPACING, cx).as_deref() != Some(ely_lok::MIXED) {
            return self.set_pair((SPACING, "paragraph.spacing"), below, twips, cx);
        }
        let side = if below { "below" } else { "above" };
        self.run("paragraph.indent_set", &[side, &twips.to_string()], cx);
    }

    /// The paragraph's stops, each removable, and an adder in cm.
    fn tabs(&self, cx: &Context<Self>) -> AnyElement {
        let this = cx.entity();
        let shown = self.shown.as_ref().map(|shown| {
            let (stops, read) = shown.view.read(cx).tabs();
            (stops.to_vec(), read)
        });
        let chips: Vec<AnyElement> = shown
            .into_iter()
            .flat_map(|(stops, read)| {
                stops
                    .into_iter()
                    .enumerate()
                    .map(move |(at, stop)| (at, stop, read.clone()))
            })
            .map(|(at, stop, read)| {
                let this = this.clone();
                let cm = format!("{:.2}", f64::from(stop.position) / 1000.0);
                let base = Docs::text(cx, "doc.props.cm", &[("n", &cm)]);
                let label = match stop.align {
                    TabAlign::Left => base,
                    TabAlign::Right => SharedString::from(format!(
                        "{base} · {}",
                        Docs::text(cx, "doc.props.tab_right", &[])
                    )),
                    TabAlign::Center => SharedString::from(format!(
                        "{base} · {}",
                        Docs::text(cx, "doc.props.tab_center", &[])
                    )),
                    TabAlign::Decimal => SharedString::from(format!(
                        "{base} · {}",
                        Docs::text(cx, "doc.props.tab_decimal", &[])
                    )),
                };
                Button::new(("doc-props-tab", at), label)
                    .size(ControlSize::Sm)
                    .trailing_icon(IconName::X)
                    .on_click(move |_, _, cx| {
                        // The kernel removes it only if still there.
                        let (at, mm100) = (at.to_string(), stop.position.to_string());
                        this.update(cx, |props, cx| {
                            props.run_at(&read, "paragraph.untab", &[&at, &mm100], cx);
                        })
                    })
                    .into_any_element()
            })
            .collect();
        let at = NumberInput::new("doc-props-tab-at", self.tab_at)
            .label(Docs::text(cx, "doc.props.tabs", &[]))
            .range(0.0, 55.0)
            .step(0.25)
            .precision(2)
            .size(ControlSize::Sm)
            .on_change({
                let this = this.clone();
                move |value, _, cx| this.update(cx, |props, _| props.tab_at = value)
            });
        let add = Button::new(
            "doc-props-tab-add",
            Docs::text(cx, "doc.props.add_tab", &[]),
        )
        .size(ControlSize::Sm)
        .on_click(move |_, _, cx| {
            let twips = this.read(cx).tab_at * TWIPS_PER_CM;
            let twips = (twips.round() as i64).to_string();
            send(&this, "paragraph.tab", &[&twips], cx)
        });
        let at = div().w_full().max_w_32().child(at).into_any_element();
        row(chips.into_iter().chain([at, add.into_any_element()]))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        HANGING_TWIPS, LineMode, line_spacing_args, parse_line_spacing, parse_para_indent,
    };

    #[test]
    fn custom_line_spacing_maps_units_to_kernel_args() {
        assert_eq!(
            line_spacing_args(LineMode::Multiple, 1.15),
            ("0", "115".into())
        );
        assert_eq!(
            line_spacing_args(LineMode::AtLeast, 14.0),
            ("1", "494".into())
        );
        assert_eq!(
            line_spacing_args(LineMode::Exact, 14.0),
            ("3", "494".into())
        );
    }

    #[test]
    fn live_indent_and_line_spacing_states_parse() {
        assert_eq!(
            parse_para_indent("567,0,-567"),
            Some([Some(567), Some(0), Some(-567)])
        );
        assert_eq!(
            parse_para_indent("567,?,0"),
            Some([Some(567), None, Some(0)])
        );
        assert_eq!(parse_para_indent("567,0"), None);
        assert_eq!(HANGING_TWIPS, "720");
        assert_eq!(parse_line_spacing("0,130"), Some((LineMode::Multiple, 1.3)));
        let (mode, pt) = parse_line_spacing("3,494").expect("exact");
        assert_eq!(mode, LineMode::Exact);
        assert!((pt - 14.0).abs() < 0.05);
    }
}
