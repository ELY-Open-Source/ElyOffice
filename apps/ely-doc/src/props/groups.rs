//! The panel's text group and its kernel hookup.

use ely_gpui_component::{
    data_display::PropertyGroup,
    forms::{Choice, Select},
    primitives::IconName,
    theme::ControlSize,
};
use ely_office::panel::{
    Panel, button, color_state, font_box, palette, row, send, size_box, toggle,
};
use gpui::{
    App, Context, InteractiveElement, IntoElement, ParentElement, SharedString, Window, div,
};

use super::Props;
use crate::docs::Docs;

/// The swatch's label without a color.
const AUTOMATIC: &str = "office.props.automatic";

/// Character spacing presets in 1/100 mm.
const CHAR_SPACING: [(&str, &str); 5] = [
    ("-106", "doc.props.spacing_very_tight"),
    ("-53", "doc.props.spacing_tight"),
    ("0", "doc.props.spacing_normal"),
    ("106", "doc.props.spacing_loose"),
    ("212", "doc.props.spacing_very_loose"),
];

impl Panel for Props {
    fn state(&self, uno: &str, cx: &App) -> Option<SharedString> {
        let view = self.shown.as_ref()?.view.read(cx);
        view.state(uno)
            .map(|state| SharedString::from(state.to_string()))
    }

    fn run(&mut self, id: &str, values: &[&str], cx: &mut Context<Self>) {
        Props::run(self, id, values, cx);
    }

    fn refresh_fonts(&mut self, cx: &mut Context<Self>) {
        if let Some(doc) = self.shown.as_ref().map(|shown| shown.doc.clone()) {
            self.read_fonts(&doc, cx);
        }
    }
}

impl Props {
    pub(super) fn text_group(&self, window: &mut Window, cx: &mut Context<Self>) -> PropertyGroup {
        let why = "doc.why.selection";
        let effects = row([
            toggle(
                self,
                "format.bold",
                (Some(IconName::Bold), ""),
                ("doc.props.bold", why),
                cx,
            ),
            toggle(
                self,
                "format.italic",
                (Some(IconName::Italic), ""),
                ("doc.props.italic", why),
                cx,
            ),
            toggle(
                self,
                "format.underline",
                (Some(IconName::Underline), ""),
                ("doc.props.underline", why),
                cx,
            ),
            toggle(
                self,
                "format.strikeout",
                (Some(IconName::Strikethrough), ""),
                ("doc.props.strikeout", why),
                cx,
            ),
            toggle(
                self,
                "format.superscript",
                (None, "x²"),
                ("doc.props.superscript", why),
                cx,
            ),
            toggle(
                self,
                "format.subscript",
                (None, "x₂"),
                ("doc.props.subscript", why),
                cx,
            ),
        ]);
        let shadow_label = Docs::text(cx, "doc.props.shadow", &[]);
        let outline_label = Docs::text(cx, "doc.props.text_outline", &[]);
        let more_effects = row([
            button(
                self,
                "format.double_underline",
                "doc.props.double_underline",
                why,
                cx,
            ),
            button(self, "format.overline", "doc.props.overline", why, cx),
            toggle(
                self,
                "format.shadow",
                (None, shadow_label.as_ref()),
                ("doc.props.shadow", why),
                cx,
            ),
            toggle(
                self,
                "format.outline",
                (None, outline_label.as_ref()),
                ("doc.props.text_outline", why),
                cx,
            ),
        ]);
        let this = cx.entity();
        let spacing = {
            let this = this.clone();
            let choices = CHAR_SPACING
                .iter()
                .map(|(value, key)| Choice::new(*value, Docs::text(cx, key, &[])));
            Select::new("doc-props-char-spacing", choices)
                .label(Docs::text(cx, "doc.props.char_spacing", &[]))
                .size(ControlSize::Sm)
                .placeholder(Docs::text(cx, "doc.props.spacing_normal", &[]))
                .on_change(move |value, _, cx| send(&this, "format.spacing", &[value.as_ref()], cx))
                .into_any_element()
        };
        let color = color_state(self, ".uno:FontColor", cx);
        let highlight = color_state(self, ".uno:CharBackColor", cx);
        let name = Docs::text(cx, "doc.props.font", &[]);
        let font = font_box(self, ("doc-props-font", name), &self.fonts, window, cx);
        let size = size_box(
            self,
            ("doc-props-size", Docs::text(cx, "doc.props.size", &[])),
            window,
            cx,
        );
        let tip = |key: &str| Docs::text(cx, key, &[]);
        PropertyGroup::new(tip("doc.props.text"))
            .row(tip("doc.props.font"), font)
            .row(tip("doc.props.size"), size)
            .row(
                tip("doc.props.effects"),
                div()
                    .debug_selector(|| "doc-props-text".into())
                    .child(effects),
            )
            .row(tip("doc.props.text_effects"), more_effects)
            .row(tip("doc.props.char_spacing"), spacing)
            .row(
                tip("doc.props.color"),
                palette(&this, "format.color", (color, AUTOMATIC), None, cx),
            )
            .row(
                tip("doc.props.highlight"),
                palette(
                    &this,
                    "format.highlight",
                    (highlight, AUTOMATIC),
                    Some(("doc.props.no_highlight", "format.highlight", "-1")),
                    cx,
                ),
            )
            .row(
                tip("doc.props.format"),
                row([
                    button(self, "format.clear", "doc.props.clear", why, cx),
                    button(self, "format.grow", "doc.props.grow", why, cx),
                    button(self, "format.shrink", "doc.props.shrink", why, cx),
                    toggle(
                        self,
                        "format.paint",
                        (Some(IconName::Brush), ""),
                        ("doc.props.paint", why),
                        cx,
                    ),
                ]),
            )
            .row(
                tip("doc.props.case"),
                row([
                    button(self, "format.case_upper", "doc.props.case_upper", why, cx),
                    button(self, "format.case_lower", "doc.props.case_lower", why, cx),
                    button(self, "format.case_title", "doc.props.case_title", why, cx),
                    button(
                        self,
                        "format.case_sentence",
                        "doc.props.case_sentence",
                        why,
                        cx,
                    ),
                    button(self, "format.case_toggle", "doc.props.case_toggle", why, cx),
                ]),
            )
    }
}
