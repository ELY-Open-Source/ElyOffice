//! The object group: size, crop, replace, anchor, wrap, order (DOC-08).

use ely_gpui_component::{
    buttons::{Button, IconButton},
    data_display::PropertyGroup,
    forms::{NumberInput, Switch},
    primitives::IconName,
    theme::ControlSize,
};
use ely_lok::show::Paint;
use ely_office::panel::{
    Panel as _, button, color_state, muted, palette, row, send, toggle, uno_of,
};
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    Styled as _, div,
};

use super::Props;
use super::sheet::size_of;
use crate::docs::Docs;

/// A point in 1/100 mm.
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
            self.pressed("image.wrap_behind", "doc.props.wrap_behind", cx),
        ]);
        let aligns = [
            (
                "object.align_left",
                IconName::AlignStartVertical,
                "doc.props.left",
            ),
            (
                "object.align_center",
                IconName::AlignCenterVertical,
                "doc.props.center",
            ),
            (
                "object.align_right",
                IconName::AlignEndVertical,
                "doc.props.right",
            ),
        ];
        let align =
            row(aligns.map(|(command, icon, key)| self.icon_action(command, icon, key, cx)));
        // The kernel turns pictures only, and keeps their flips alone.
        let picture = self.state(uno_of("image.rotate_left"), cx).as_deref() == Some("enabled");
        let flips = [
            ("image.flip_h", "doc.props.flip_h"),
            ("image.flip_v", "doc.props.flip_v"),
        ]
        .map(|(command, key)| match picture {
            true => self.pressed(command, key, cx),
            false => div()
                .debug_selector(move || command.into())
                .child(button(self, command, key, why, cx))
                .into_any_element(),
        });
        let turns = [
            (
                "image.rotate_left",
                IconName::RotateCcw,
                "doc.props.rotate_left",
            ),
            (
                "image.rotate_right",
                IconName::RotateCw,
                "doc.props.rotate_right",
            ),
            (
                "image.rotate_reset",
                IconName::RefreshCw,
                "doc.props.rotate_reset",
            ),
        ];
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
        let group = PropertyGroup::new(tip("doc.props.object"))
            .row(tip("doc.props.width"), self.extent(false, cx))
            .row(tip("doc.props.height"), self.extent(true, cx))
            .row(tip("doc.props.lock_ratio"), self.ratio_switch(cx));
        // Only a drawing shape reports a line color (0248).
        let line = color_state(self, ".uno:XLineColor", cx);
        let turns = turns
            .into_iter()
            .filter(|_| picture)
            .map(|(command, icon, key)| self.icon_action(command, icon, key, cx));
        let transform: Vec<_> = turns.chain(flips).collect();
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
            .row(tip("doc.props.transform"), row(transform))
            .row(tip("doc.props.align"), align)
            .row(tip("doc.props.anchor"), anchors)
            .row(tip("doc.props.wrap"), wraps)
            .row(tip("doc.props.order"), order)
    }

    /// Sizes the image from one side in cm.
    pub(super) fn set_extent(&mut self, tall: bool, cm: f64, cx: &mut Context<Self>) {
        let Some((width, height)) = self.state(".uno:Size", cx).as_deref().and_then(size_of) else {
            return;
        };
        let (width_now, height_now) = (f64::from(width), f64::from(height));
        let asked = cm * 1000.0;
        let (w, h) = match (self.lock_ratio, tall) {
            (true, false) => (asked, height_now * asked / width_now),
            (true, true) => (width_now * asked / height_now, asked),
            (false, false) => (asked, height_now),
            (false, true) => (width_now, asked),
        };
        let unchanged =
            twips_of(w) == twips_of(f64::from(width)) && twips_of(h) == twips_of(f64::from(height));
        if unchanged {
            return;
        }
        let twips = [twips_of(w).to_string(), twips_of(h).to_string()];
        self.run("image.size", &[&twips[0], &twips[1]], cx);
    }

    /// A toggle that lights with the object's state.
    fn pressed(&self, command: &'static str, key: &str, cx: &Context<Self>) -> AnyElement {
        let label = Docs::text(cx, key, &[]);
        let button = toggle(self, command, (None, &label), ("", "doc.why.selection"), cx);
        div()
            .debug_selector(move || command.into())
            .child(button)
            .into_any_element()
    }

    fn icon_action(
        &self,
        command: &'static str,
        icon: IconName,
        key: &str,
        cx: &Context<Self>,
    ) -> AnyElement {
        let this = cx.entity();
        let uno = uno_of(command);
        let off = self.state(uno, cx).as_deref() == Some("disabled");
        let action = Docs::text(cx, key, &[]);
        let said = match off {
            true => {
                let why = Docs::text(cx, "doc.why.selection", &[]);
                let args = [("action", &*action), ("why", &*why)];
                Docs::text(cx, "office.props.disabled_named", &args)
            }
            false => action,
        };
        let button = IconButton::new(SharedString::from(command), icon)
            .size(ControlSize::Sm)
            .tooltip(said)
            .disabled(off)
            .on_click(move |_, _, cx| send(&this, command, &[], cx));
        div()
            .debug_selector(move || command.into())
            .child(button)
            .into_any_element()
    }

    fn ratio_switch(&self, cx: &Context<Self>) -> AnyElement {
        let this = cx.entity();
        let switch = Switch::new("doc-props-lock-ratio", self.lock_ratio)
            .name(Docs::text(cx, "doc.props.lock_ratio", &[]))
            .on_change(move |on, _, cx| {
                this.update(cx, |props, cx| {
                    props.lock_ratio = on;
                    cx.notify();
                })
            });
        div()
            .debug_selector(|| "doc-props-lock-ratio".into())
            .child(switch)
            .into_any_element()
    }

    /// The fill's transparency in percent.
    fn transparency(&self, cx: &Context<Self>) -> AnyElement {
        let said = ("doc-props-transparency", "doc.props.transparency");
        self.style_number(said, ("object.transparency", 1.0), (100.0, 5.0, 0), cx)
    }

    /// The outline's width in points.
    fn outline_width(&self, cx: &Context<Self>) -> AnyElement {
        let said = ("doc-props-line-width", "doc.props.outline_width");
        self.style_number(said, ("object.line_width", POINT), (20.0, 0.25, 2), cx)
    }

    /// A field for `command`, in `unit`s of the kernel's.
    fn style_number(
        &self,
        (id, key): (&'static str, &str),
        (command, unit): (&'static str, f64),
        (max, step, precision): (f64, f64, usize),
        cx: &Context<Self>,
    ) -> AnyElement {
        let uno = uno_of(command);
        let Some(value) = self.state(uno, cx).and_then(|raw| raw.parse::<f64>().ok()) else {
            return muted("—".into(), cx);
        };
        let this = cx.entity();
        let field = NumberInput::new(id, value / unit)
            .label(Docs::text(cx, key, &[]))
            .range(0.0, max)
            .step(step)
            .precision(precision)
            .size(ControlSize::Sm)
            .on_commit(move |value, _, cx| {
                let raw = (value * unit).round().to_string();
                send(&this, command, &[&raw], cx)
            });
        div()
            .debug_selector(move || id.into())
            .w_full()
            .max_w_32()
            .child(field)
            .into_any_element()
    }

    /// Width or height in cm.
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
        div()
            .debug_selector(move || format!("doc-props-extent-{tall}"))
            .w_full()
            .max_w_32()
            .child(field)
            .into_any_element()
    }
}
