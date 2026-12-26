//! The object group: size, crop, replace, anchor, wrap, order (DOC-08).

use ely_gpui_component::{
    buttons::{Button, IconButton},
    data_display::PropertyGroup,
    forms::{NumberInput, Switch},
    primitives::IconName,
    theme::ControlSize,
};
use ely_lok::show::Paint;
use ely_office::panel::{Panel as _, button, color_state, muted, palette, row, send, toggle};
use gpui::{AnyElement, Context, IntoElement, ParentElement as _, SharedString, Styled as _, div};

use super::Props;
use super::sheet::size_of;
use crate::docs::Docs;

/// One typographic point in 1/100 mm.
const POINT: f64 = 2540.0 / 72.0;

/// 1/100 mm in whole twips, rounded as the kernel rounds.
fn twips_of(mm100: f64) -> i64 {
    ((mm100 * 72.0 + 63.0) / 127.0).floor() as i64
}

impl Props {
    pub(super) fn object_group(&self, cx: &mut Context<Self>) -> PropertyGroup {
        let tip = |key: &str| Docs::text(cx, key, &[]);
        let why = "doc.why.selection";
        let anchors = row([
            toggle(
                self,
                "image.anchor_page",
                (None, &tip("doc.props.to_page")),
                ("", "doc.why.anchor"),
                cx,
            ),
            toggle(
                self,
                "image.anchor_paragraph",
                (None, &tip("doc.props.to_paragraph")),
                ("", "doc.why.anchor"),
                cx,
            ),
            toggle(
                self,
                "image.anchor_char",
                (None, &tip("doc.props.to_char")),
                ("", "doc.why.anchor"),
                cx,
            ),
            toggle(
                self,
                "image.anchor_as_char",
                (None, &tip("doc.props.as_char")),
                ("", "doc.why.anchor"),
                cx,
            ),
        ]);
        let wraps = row([
            toggle(
                self,
                "image.wrap_off",
                (None, &tip("doc.props.wrap_none")),
                ("", why),
                cx,
            ),
            toggle(
                self,
                "image.wrap_on",
                (None, &tip("doc.props.wrap_both")),
                ("", why),
                cx,
            ),
            toggle(
                self,
                "image.wrap_ideal",
                (None, &tip("doc.props.wrap_ideal")),
                ("", why),
                cx,
            ),
            toggle(
                self,
                "image.wrap_left",
                (None, &tip("doc.props.wrap_left")),
                ("", why),
                cx,
            ),
            toggle(
                self,
                "image.wrap_right",
                (None, &tip("doc.props.wrap_right")),
                ("", why),
                cx,
            ),
            toggle(
                self,
                "image.wrap_through",
                (None, &tip("doc.props.wrap_through")),
                ("", why),
                cx,
            ),
            toggle(
                self,
                "image.wrap_behind",
                (None, &tip("doc.props.wrap_behind")),
                ("", why),
                cx,
            ),
        ]);
        let align = row([
            self.icon_action(
                "object.align_left",
                IconName::AlignStartVertical,
                "doc.props.left",
                why,
                cx,
            ),
            self.icon_action(
                "object.align_center",
                IconName::AlignCenterVertical,
                "doc.props.center",
                why,
                cx,
            ),
            self.icon_action(
                "object.align_right",
                IconName::AlignEndVertical,
                "doc.props.right",
                why,
                cx,
            ),
        ]);
        let transform = row([
            self.icon_action(
                "image.rotate_left",
                IconName::RotateCcw,
                "doc.props.rotate_left",
                why,
                cx,
            ),
            self.icon_action(
                "image.rotate_right",
                IconName::RotateCw,
                "doc.props.rotate_right",
                why,
                cx,
            ),
            self.icon_action(
                "image.rotate_reset",
                IconName::RefreshCw,
                "doc.props.rotate_reset",
                why,
                cx,
            ),
            button(self, "image.flip_h", "doc.props.flip_h", why, cx),
            button(self, "image.flip_v", "doc.props.flip_v", why, cx),
        ]);
        let order = row([
            button(self, "image.front", "doc.props.front", why, cx),
            button(self, "image.forward", "doc.props.forward", why, cx),
            button(self, "image.backward", "doc.props.backward", why, cx),
            button(self, "image.back", "doc.props.back", why, cx),
        ]);
        let replace = Button::new("doc-props-replace", tip("doc.props.replace"))
            .size(ControlSize::Sm)
            .on_click(|_, window, cx| {
                window.dispatch_action(Box::new(crate::insert::InsertImage), cx)
            });
        let this = cx.entity();
        let lock = Switch::new("doc-props-lock-ratio", self.lock_ratio)
            .name(tip("doc.props.lock_ratio"))
            .on_change(move |on, _, cx| {
                this.update(cx, |props, cx| {
                    props.lock_ratio = on;
                    cx.notify();
                })
            });
        let group = PropertyGroup::new(tip("doc.props.object"))
            .row(tip("doc.props.width"), self.extent(false, cx))
            .row(tip("doc.props.height"), self.extent(true, cx))
            .row(tip("doc.props.lock_ratio"), lock);
        // Only a drawing shape reports a line color (0248).
        let line = color_state(self, ".uno:XLineColor", cx);
        let group = match line {
            Paint::None => group,
            _ => {
                let this = cx.entity();
                let fill = color_state(self, ".uno:FillColor", cx);
                group
                    .row(
                        tip("doc.props.fill"),
                        palette(
                            &this,
                            "object.fill",
                            (fill, "doc.props.no_fill"),
                            Some(("doc.props.no_fill", "object.fill_none", "0")),
                            cx,
                        ),
                    )
                    .row(tip("doc.props.transparency"), self.transparency(cx))
                    .row(
                        tip("doc.props.outline"),
                        palette(
                            &this,
                            "object.line_color",
                            (line, "doc.props.no_line"),
                            Some(("doc.props.no_line", "object.line_none", "0")),
                            cx,
                        ),
                    )
                    .row(tip("doc.props.outline_width"), self.outline_width(cx))
            }
        };
        group
            .row(
                tip("doc.props.image"),
                row([
                    button(self, "image.crop", "doc.props.crop", why, cx),
                    replace.into_any_element(),
                ]),
            )
            .row(tip("doc.props.transform"), transform)
            .row(tip("doc.props.align"), align)
            .row(tip("doc.props.anchor"), anchors)
            .row(tip("doc.props.wrap"), wraps)
            .row(tip("doc.props.order"), order)
    }

    /// Sizes the object from one side in cm.
    pub(super) fn set_extent(&mut self, tall: bool, cm: f64, cx: &mut Context<Self>) {
        let Some((width, height)) = self.state(".uno:Size", cx).as_deref().and_then(size_of) else {
            return;
        };
        let (w, h) = if self.lock_ratio {
            let mine = if tall { height } else { width };
            let scale = cm * 1000.0 / f64::from(mine);
            (f64::from(width) * scale, f64::from(height) * scale)
        } else if tall {
            (f64::from(width), cm * 1000.0)
        } else {
            (cm * 1000.0, f64::from(height))
        };
        let unchanged =
            twips_of(w) == twips_of(f64::from(width)) && twips_of(h) == twips_of(f64::from(height));
        if unchanged {
            return;
        }
        let twips = [twips_of(w).to_string(), twips_of(h).to_string()];
        self.run("image.size", &[&twips[0], &twips[1]], cx);
    }

    fn icon_action(
        &self,
        command: &'static str,
        icon: IconName,
        tip: &str,
        why: &str,
        cx: &Context<Self>,
    ) -> AnyElement {
        let this = cx.entity();
        let off = ely_lok::commands::find(command)
            .is_ok_and(|row| self.state(row.uno, cx).as_deref() == Some("disabled"));
        let said = Docs::text(cx, if off { why } else { tip }, &[]);
        IconButton::new(SharedString::from(format!("doc-props-{command}")), icon)
            .size(ControlSize::Sm)
            .tooltip(said)
            .disabled(off)
            .on_click(move |_, _, cx| send(&this, command, &[], cx))
            .into_any_element()
    }

    /// Shape fill transparency in percent.
    fn transparency(&self, cx: &Context<Self>) -> AnyElement {
        let Some(value) = self
            .state(".uno:FillTransparence", cx)
            .and_then(|raw| raw.parse::<i32>().ok())
        else {
            return muted("—".into(), cx);
        };
        let this = cx.entity();
        let field = NumberInput::new("doc-props-transparency", f64::from(value))
            .label(Docs::text(cx, "doc.props.transparency", &[]))
            .range(0.0, 100.0)
            .step(5.0)
            .precision(0)
            .size(ControlSize::Sm)
            .on_commit(move |pct, _, cx| {
                let raw = (pct.round() as i32).clamp(0, 100).to_string();
                send(&this, "object.transparency", &[&raw], cx)
            });
        div().w_full().max_w_32().child(field).into_any_element()
    }

    /// Shape outline width in points.
    fn outline_width(&self, cx: &Context<Self>) -> AnyElement {
        let Some(mm100) = self
            .state(".uno:LineWidth", cx)
            .and_then(|raw| raw.parse::<i32>().ok())
        else {
            return muted("—".into(), cx);
        };
        let this = cx.entity();
        let field = NumberInput::new("doc-props-line-width", f64::from(mm100) / POINT)
            .label(Docs::text(cx, "doc.props.outline_width", &[]))
            .range(0.0, 20.0)
            .step(0.25)
            .precision(2)
            .size(ControlSize::Sm)
            .on_commit(move |pt, _, cx| {
                let raw = ((pt * POINT).round() as i32).clamp(0, 5_000).to_string();
                send(&this, "object.line_width", &[&raw], cx)
            });
        div().w_full().max_w_32().child(field).into_any_element()
    }

    /// Width or height in cm, ratio kept.
    fn extent(&self, tall: bool, cx: &Context<Self>) -> AnyElement {
        let Some((width, height)) = self.state(".uno:Size", cx).as_deref().and_then(size_of) else {
            return muted("—".into(), cx);
        };
        if width <= 0 || height <= 0 {
            return muted("—".into(), cx);
        }
        let this = cx.entity();
        let mine = if tall { height } else { width };
        let id = SharedString::from(format!("doc-props-extent-{tall}"));
        let field = NumberInput::new(id, f64::from(mine) / 1000.0)
            .label(Docs::text(
                cx,
                if tall {
                    "doc.props.height"
                } else {
                    "doc.props.width"
                },
                &[],
            ))
            .range(0.1, 600.0)
            .step(0.1)
            .precision(2)
            .size(ControlSize::Sm)
            .on_commit(move |cm, _, cx| {
                this.update(cx, |props, cx| props.set_extent(tall, cm, cx))
            });
        div().w_full().max_w_32().child(field).into_any_element()
    }
}
