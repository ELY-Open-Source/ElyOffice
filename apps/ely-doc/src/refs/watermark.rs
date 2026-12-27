//! The watermark dialog: presets, text, font, angle, opacity, color.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, SegmentedControl},
    data_display::DescriptionList,
    forms::{Choice, ColorPalette, Input, InputEvent, NumberInput, Select, TextInput},
    overlays::Dialog as Card,
    theme::ControlSize,
};
use gpui::{
    App, AppContext as _, Context, Entity, Focusable as _, Hsla, ParentElement as _, SharedString,
    Styled as _, Window, div, rgb,
};

use crate::actions::{Dialog, Over};
use crate::docs::Docs;

/// Default watermark font, angle, transparency, and silver color.
pub(super) const DEFAULT_FONT: &str = "Liberation Sans";
pub(super) const DEFAULT_ANGLE: i32 = 45;
pub(super) const DEFAULT_TRANSPARENCY: i32 = 50;
pub(super) const DEFAULT_COLOR: u32 = 0xC0_C0C0;

/// Built-in watermark preset message keys.
const PRESETS: [&str; 4] = [
    "doc.watermark.preset.confidential",
    "doc.watermark.preset.draft",
    "doc.watermark.preset.do_not_copy",
    "doc.watermark.preset.sample",
];

/// Curated watermark color swatches, silver first.
const SWATCHES: [u32; 8] = [
    0xC0_C0C0, 0x80_8080, 0x33_4155, 0xDC_2626, 0x25_63EB, 0x16_A34A, 0xD9_7706, 0x7C_3AED,
];

/// The watermark dialog's current fields.
pub struct WatermarkFields<'a> {
    pub field: &'a Entity<TextInput>,
    pub font: &'a SharedString,
    pub angle: i32,
    pub transparency: i32,
    pub color: u32,
    pub over: &'a Over,
    /// Handed in: Docs is being drawn and cannot be read.
    pub fonts: &'a [SharedString],
}

impl Docs {
    /// Opens the watermark dialog with kernel defaults.
    pub(crate) fn ask_watermark(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(over) = self.front(cx) else {
            return self.no_document(cx);
        };
        let field = cx.new(|cx| TextInput::new(window, cx));
        let opened = over.opened;
        cx.subscribe(&field, move |docs, _, event: &InputEvent, cx| match event {
            InputEvent::Submit => docs.send_watermark(opened, cx),
            InputEvent::Changed => cx.notify(),
            InputEvent::Focus | InputEvent::Blur => {}
        })
        .detach();
        self.dialog = Some(Dialog::Watermark {
            field,
            font: DEFAULT_FONT.into(),
            angle: DEFAULT_ANGLE,
            transparency: DEFAULT_TRANSPARENCY,
            color: DEFAULT_COLOR,
            over,
        });
        cx.notify();
    }

    /// Sends watermark dialog `opened` if text is non-empty.
    pub(crate) fn send_watermark(&mut self, opened: u64, cx: &mut Context<Self>) {
        let Some(Dialog::Watermark {
            field,
            font,
            angle,
            transparency,
            color,
            over,
        }) = self.dialog_opened(opened)
        else {
            return log::info!("doc: watermark dialog {opened} is gone");
        };
        let (field, font, angle, transparency, color, over) = (
            field.clone(),
            font.clone(),
            *angle,
            *transparency,
            *color,
            over.clone(),
        );
        let text = field.read(cx).text().trim().to_string();
        if text.is_empty() {
            return log::info!("doc: watermark dialog held back: empty text");
        }
        if !self.asked_in_front(&over, cx) {
            return;
        }
        self.apply_watermark(&text, &font, angle, transparency, color, cx);
        cx.notify();
    }

    /// Applies a watermark; an empty `text` removes it.
    pub(super) fn apply_watermark(
        &mut self,
        text: &str,
        font: &str,
        angle: i32,
        transparency: i32,
        color: u32,
        cx: &mut Context<Self>,
    ) {
        let angle = angle.clamp(0, 360).to_string();
        let transparency = transparency.clamp(0, 100).to_string();
        let color = (color & 0xFF_FFFF).to_string();
        self.run_active(
            "page.watermark",
            &[text, font, &angle, &transparency, &color],
            cx,
        );
    }
}

/// Builds the watermark dialog card.
pub fn watermark_dialog(
    this: Entity<Docs>,
    shown: WatermarkFields<'_>,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let text = |key: &str| Docs::text(cx, key, &[]);
    let opened = shown.over.opened;
    let empty = shown.field.read(cx).text().trim().is_empty();
    let presets = preset_row(shown.field, cx);
    let font_select = font_picker(&this, opened, (shown.font, shown.fonts), cx);
    let angle_row = angle_controls(&this, opened, shown.angle, cx);
    let opacity_input = transparency_input(&this, opened, shown.transparency, cx);
    let colors = color_row(&this, opened, shown.color);
    let fields = DescriptionList::new()
        .item(text("doc.watermark.presets"), presets)
        .item(
            text("doc.watermark.text"),
            div().w_full().max_w_64().child(Input::new(shown.field)),
        )
        .item(
            text("doc.watermark.font"),
            div().w_full().max_w_64().child(font_select),
        )
        .item(text("doc.watermark.angle"), angle_row)
        .item(text("doc.watermark.transparency"), opacity_input)
        .item(text("doc.watermark.color"), colors);
    let insert = text("doc.insert.insert");
    Card::new(
        SharedString::from(format!("doc-watermark-{opened}")),
        text("doc.watermark.title"),
        dismiss,
    )
    .focus_first(shown.field.read(cx).focus_handle(cx))
    .child(fields)
    .action(ely_office::cancel(cx))
    .action(move |_| {
        Button::new("doc-watermark-go", insert)
            .variant(ButtonVariant::Primary)
            .disabled(empty)
            .on_click(move |_, _, cx| {
                this.update(cx, |docs, cx| docs.send_watermark(opened, cx));
            })
    })
}

fn preset_row(field: &Entity<TextInput>, cx: &App) -> gpui::Div {
    let mut row = div().flex().flex_wrap().gap_1();
    for (index, key) in PRESETS.iter().enumerate() {
        let label = Docs::text(cx, key, &[]);
        let fill = label.clone();
        let field = field.clone();
        row = row.child(
            Button::new(
                SharedString::from(format!("doc-watermark-preset-{index}")),
                label,
            )
            .size(ControlSize::Sm)
            .on_click(move |_, _, cx| {
                field.update(cx, |input, cx| input.set_text(fill.as_ref(), cx));
            }),
        );
    }
    row
}

fn font_picker(
    this: &Entity<Docs>,
    opened: u64,
    (current, listed): (&SharedString, &[SharedString]),
    cx: &App,
) -> Select {
    let mut names: Vec<SharedString> = listed.to_vec();
    if !names.iter().any(|name| name == current) {
        names.insert(0, current.clone());
    }
    let choices = names
        .into_iter()
        .map(|name| Choice::new(name.clone(), name));
    let this = this.clone();
    Select::new("doc-watermark-font", choices)
        .label(Docs::text(cx, "doc.watermark.font", &[]))
        .size(ControlSize::Sm)
        .selected(current.clone())
        .on_change(move |picked, _, cx| {
            let picked = SharedString::from(picked.to_string());
            this.update(cx, |docs, cx| {
                if let Some(Dialog::Watermark { font, .. }) = docs.dialog_opened(opened) {
                    *font = picked;
                }
                cx.notify();
            })
        })
}

fn angle_controls(this: &Entity<Docs>, opened: u64, angle: i32, cx: &App) -> gpui::Div {
    let layout = match angle {
        45 => "diagonal",
        0 => "horizontal",
        _ => "",
    };
    let seg_this = this.clone();
    let segmented = SegmentedControl::new("doc-watermark-layout", layout)
        .size(ControlSize::Sm)
        .segment(
            "diagonal",
            Docs::text(cx, "doc.watermark.diagonal", &[]),
            None,
        )
        .segment(
            "horizontal",
            Docs::text(cx, "doc.watermark.horizontal", &[]),
            None,
        )
        .on_change(move |value, _, cx| {
            let next = if value.as_ref() == "horizontal" {
                0
            } else {
                45
            };
            seg_this.update(cx, |docs, cx| {
                if let Some(Dialog::Watermark { angle, .. }) = docs.dialog_opened(opened) {
                    *angle = next;
                }
                cx.notify();
            })
        });
    let num_this = this.clone();
    let number = NumberInput::new("doc-watermark-angle", f64::from(angle))
        .label(Docs::text(cx, "doc.watermark.angle", &[]))
        .range(0.0, 360.0)
        .step(5.0)
        .precision(0)
        .size(ControlSize::Sm)
        .on_change(move |value, _, cx| {
            let next = value.round().clamp(0.0, 360.0) as i32;
            num_this.update(cx, |docs, cx| {
                if let Some(Dialog::Watermark { angle, .. }) = docs.dialog_opened(opened) {
                    *angle = next;
                }
                cx.notify();
            })
        });
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(segmented)
        .child(div().w_24().child(number))
}

fn transparency_input(this: &Entity<Docs>, opened: u64, transparency: i32, cx: &App) -> gpui::Div {
    let this = this.clone();
    let input = NumberInput::new("doc-watermark-transparency", f64::from(transparency))
        .label(Docs::text(cx, "doc.watermark.transparency", &[]))
        .range(0.0, 100.0)
        .step(5.0)
        .precision(0)
        .size(ControlSize::Sm)
        .on_change(move |value, _, cx| {
            let next = value.round().clamp(0.0, 100.0) as i32;
            this.update(cx, |docs, cx| {
                if let Some(Dialog::Watermark { transparency, .. }) = docs.dialog_opened(opened) {
                    *transparency = next;
                }
                cx.notify();
            })
        });
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(div().w_24().child(input))
        .child("%")
}

fn color_row(this: &Entity<Docs>, opened: u64, current: u32) -> ColorPalette {
    let swatches = SWATCHES.map(|code| (format!("#{code:06X}"), Hsla::from(rgb(code))));
    let this = this.clone();
    let mut palette = ColorPalette::new("doc-watermark-color", swatches.clone())
        .columns(8)
        .on_change(move |picked, _, cx| {
            if let Some(index) = swatches.iter().position(|(_, swatch)| *swatch == picked) {
                let code = SWATCHES[index];
                this.update(cx, |docs, cx| {
                    if let Some(Dialog::Watermark { color, .. }) = docs.dialog_opened(opened) {
                        *color = code;
                    }
                    cx.notify();
                });
            }
        });
    if SWATCHES.contains(&current) {
        palette = palette.selected(rgb(current));
    }
    palette
}
