//! The paragraph group: alignment, spacing, borders, flow, tabs (DOC-03).

use ely_gpui_component::{
    buttons::{Button, ToggleButton, ToggleItem},
    data_display::PropertyGroup,
    forms::{Choice, NumberInput, Select},
    primitives::IconName,
    theme::ControlSize,
};
use ely_lok::TabAlign;
use ely_office::panel::{
    Panel as _, button, color_state, guarded, muted, palette, row, send, toggle,
};
use gpui::{AnyElement, Context, IntoElement, ParentElement as _, SharedString, Styled as _, div};

use super::{Props, pairs::mm100_of_twips};
use crate::docs::Docs;

/// The kernel's spacing state: "upper,lower" in 1/100 mm.
pub(super) const SPACING: &str = ".uno:ULSpacing";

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

/// Custom line spacing mode for `.uno:LineSpacing`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum LineMode {
    #[default]
    Multiple,
    AtLeast,
    Exact,
}

impl LineMode {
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

/// Converts custom line spacing to kernel arguments.
pub(super) fn line_spacing_args(mode: LineMode, value: f64) -> (&'static str, String) {
    match mode {
        LineMode::Multiple => {
            let percent = (value * 100.0).round().clamp(50.0, 1000.0) as i32;
            ("0", percent.to_string())
        }
        LineMode::AtLeast => {
            let mm100 = mm100_of_twips((value * 20.0).round() as i32).clamp(1, 10_000);
            ("1", mm100.to_string())
        }
        LineMode::Exact => {
            let mm100 = mm100_of_twips((value * 20.0).round() as i32).clamp(1, 10_000);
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
        let line_115 = if self.state(".uno:SpacePara115", cx).is_some() {
            toggle(
                self,
                "paragraph.spacing_115",
                (None, "1.15"),
                ("", "doc.why.selection"),
                cx,
            )
        } else {
            let spacing_off = self.state(".uno:SpacePara1", cx).as_deref() == Some("disabled");
            let this = cx.entity();
            guarded(
                Button::new("paragraph.spacing_115", "1.15")
                    .size(ControlSize::Sm)
                    .on_click(move |_, _, cx| send(&this, "paragraph.spacing_115", &[], cx)),
                "paragraph.spacing_115",
                spacing_off.then(|| tip("doc.why.selection")),
            )
        };
        let line = row([
            toggle(
                self,
                "paragraph.spacing_1",
                (None, "1"),
                ("", "doc.why.selection"),
                cx,
            ),
            line_115,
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
            .row(tip("doc.props.border_line"), self.border_line_row(cx))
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
                    "keep-next",
                    ".uno:ParaKeepTogether",
                    "paragraph.keep_next",
                    ("true", "false"),
                    false,
                    cx,
                ),
            )
            .row(
                tip("doc.props.keep_lines"),
                self.flow_control(
                    "keep-lines",
                    ".uno:ParaSplit",
                    "paragraph.split",
                    ("false", "true"),
                    true,
                    cx,
                ),
            )
    }

    /// Custom line spacing: multiple, at least or exact.
    fn custom_line_spacing(&self, cx: &Context<Self>) -> AnyElement {
        let this = cx.entity();
        let live = self
            .state(".uno:LineSpacing", cx)
            .as_deref()
            .and_then(parse_line_spacing);
        let active_mode = live.map_or(self.line_mode, |(mode, _)| mode);
        let active_value = live.map_or(self.line_value, |(_, value)| value);
        let mode = Select::new(
            "doc-props-line-mode",
            [
                Choice::new("multiple", Docs::text(cx, "doc.props.line_multiple", &[])),
                Choice::new("at_least", Docs::text(cx, "doc.props.line_at_least", &[])),
                Choice::new("exact", Docs::text(cx, "doc.props.line_exact", &[])),
            ],
        )
        .label(Docs::text(cx, "doc.props.line_custom", &[]))
        .selected(active_mode.key())
        .size(ControlSize::Sm)
        .on_change({
            let this = this.clone();
            move |value, _, cx| {
                this.update(cx, |props, cx| {
                    let next = LineMode::from_key(value.as_ref());
                    if next != props.line_mode {
                        props.line_value = match next {
                            LineMode::Multiple => 1.15,
                            LineMode::AtLeast | LineMode::Exact => 14.0,
                        };
                        props.line_mode = next;
                        cx.notify();
                    }
                })
            }
        });
        let (min, max, step, precision) = match active_mode {
            LineMode::Multiple => (0.5, 10.0, 0.05, 2),
            LineMode::AtLeast | LineMode::Exact => (1.0, 200.0, 1.0, 1),
        };
        let value = NumberInput::new("doc-props-line-value", active_value)
            .label(Docs::text(cx, "doc.props.line_custom", &[]))
            .range(min, max)
            .step(step)
            .precision(precision)
            .size(ControlSize::Sm)
            .on_change({
                let this = this.clone();
                move |value, _, cx| this.update(cx, |props, _| props.line_value = value)
            })
            .on_commit({
                let this = this.clone();
                move |value, _, cx| {
                    let (mode, height) = line_spacing_args(active_mode, value);
                    this.update(cx, |props, cx| {
                        props.line_mode = active_mode;
                        props.line_value = value;
                        props.run("paragraph.line_spacing", &[mode, &height], cx)
                    })
                }
            });
        let apply = Button::new(
            "doc-props-line-apply",
            Docs::text(cx, "doc.number.apply", &[]),
        )
        .size(ControlSize::Sm)
        .on_click(move |_, _, cx| {
            let (mode, height) = {
                let props = this.read(cx);
                line_spacing_args(props.line_mode, props.line_value)
            };
            send(&this, "paragraph.line_spacing", &[mode, &height], cx)
        });
        row([
            mode.into_any_element(),
            div().w_full().max_w_24().child(value).into_any_element(),
            apply.into_any_element(),
        ])
    }

    /// Direct left, right or first-line indent in centimeters.
    fn direct_indent_field(
        &self,
        side: &'static str,
        label_key: &str,
        twips: Option<i32>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let cm = twips.map_or(0.0, |v| f64::from(v) / TWIPS_PER_CM);
        let this = cx.entity();
        let field = NumberInput::new(SharedString::from(format!("doc-props-indent-{side}")), cm)
            .label(Docs::text(cx, label_key, &[]))
            .range(-20.0, 20.0)
            .step(0.25)
            .precision(2)
            .size(ControlSize::Sm)
            .on_commit(move |wanted, _, cx| {
                let next = (wanted * TWIPS_PER_CM).round() as i32;
                if twips == Some(next) {
                    return;
                }
                let value = next.to_string();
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

    /// Toggles a standard hanging indent in one undo step.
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

    /// Live toggle when kernel reports state, else On/Off buttons.
    fn flow_control(
        &self,
        id: &'static str,
        uno: &'static str,
        command: &'static str,
        (on, off): (&'static str, &'static str),
        invert: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        if let Some(state) = self.state(uno, cx) {
            let mixed = state.as_ref() == ely_lok::MIXED;
            let disabled = state.as_ref() == "disabled";
            let raw_true = state.as_ref() == "true";
            let active = if invert {
                state.as_ref() == "false"
            } else {
                raw_true
            };
            let this = cx.entity();
            let label = Docs::text(
                cx,
                if active {
                    "doc.props.on"
                } else {
                    "doc.props.off"
                },
                &[],
            );
            let key = SharedString::from(format!("doc-props-{id}"));
            let item = ToggleItem::new(key.clone())
                .label(label.clone())
                .name(label);
            return ToggleButton::new(key, item, active)
                .mixed(mixed)
                .disabled(disabled)
                .size(ControlSize::Sm)
                .on_toggle(move |_, _, cx| {
                    let target = if active { off } else { on };
                    send(&this, command, &[target], cx)
                })
                .into_any_element();
        }
        let this = cx.entity();
        let make = |suffix: &'static str, key: &str, value: &'static str| {
            let this = this.clone();
            Button::new(
                SharedString::from(format!("doc-props-{id}-{suffix}")),
                Docs::text(cx, key, &[]),
            )
            .size(ControlSize::Sm)
            .on_click(move |_, _, cx| send(&this, command, &[value], cx))
            .into_any_element()
        };
        row([
            make("on", "doc.props.on", on),
            make("off", "doc.props.off", off),
        ])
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
    fn spacing(&self, below: bool, cx: &Context<Self>) -> AnyElement {
        let mixed = self.state(SPACING, cx).as_deref() == Some(ely_lok::MIXED);
        let pair = self.pair(SPACING, cx);
        if !mixed && pair.is_none() {
            return muted("—".into(), cx);
        }
        let this = cx.entity();
        let (id, points, blank) = match pair {
            Some((upper, lower)) => {
                let mine = if below { lower } else { upper };
                (
                    if below {
                        "doc-props-below"
                    } else {
                        "doc-props-above"
                    },
                    f64::from(mine) * 72.0 / 2540.0,
                    None,
                )
            }
            None => (
                if below {
                    "doc-props-below"
                } else {
                    "doc-props-above"
                },
                0.0,
                Some(Docs::text(cx, "office.props.mixed", &[])),
            ),
        };
        let field = NumberInput::new(id, points)
            .label(Docs::text(
                cx,
                if below {
                    "doc.props.below"
                } else {
                    "doc.props.above"
                },
                &[],
            ))
            .range(0.0, 283.0)
            .step(1.0)
            .precision(1)
            .size(ControlSize::Sm)
            .on_commit(move |points, _, cx| {
                let twips = (points * 20.0).round() as i32;
                this.update(cx, |props, cx| {
                    props.set_pair((SPACING, "paragraph.spacing"), below, twips, cx)
                })
            });
        let field = match blank {
            Some(hint) => field.blank(hint),
            None => field,
        };
        div().w_full().max_w_32().child(field).into_any_element()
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
                            props.run_at(&read, "paragraph.untab", &[&at, &mm100], cx)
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
