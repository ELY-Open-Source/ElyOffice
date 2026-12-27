//! The style group: filter, search, apply, create, update (DOC-04).

use ely_gpui_component::{
    buttons::{Button, SegmentedControl},
    data_display::PropertyGroup,
    forms::{Choice, Combobox, TextInput},
    primitives::Tooltip,
    theme::ControlSize,
};
use ely_office::panel::{Panel as _, known, row, send};
use gpui::{
    AnyElement, Context, Focusable as _, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Window, div,
};

use super::Props;
use super::builtin::{self, Builtin, CHARACTER, PARAGRAPH};
use crate::docs::Docs;

/// Which paragraph styles the pickers show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum StyleFilter {
    #[default]
    Common,
    InUse,
    All,
}

impl StyleFilter {
    fn key(self) -> &'static str {
        match self {
            Self::Common => "common",
            Self::InUse => "used",
            Self::All => "all",
        }
    }

    fn from_key(key: &str) -> Self {
        match key {
            "used" => Self::InUse,
            "all" => Self::All,
            _ => Self::Common,
        }
    }
}

/// Core office paragraph styles, in Word-like order.
const COMMON_PARAGRAPH: &[&str] = &[
    "Standard",
    "Text body",
    "Title",
    "Subtitle",
    "Heading 1",
    "Heading 2",
    "Heading 3",
    "Heading 4",
    "Quotations",
    "Caption",
    "First line indent",
    "Hanging indent",
    "List",
    "Preformatted Text",
];

/// Unique paragraph style kernel names used in the body.
pub(super) fn used_from_body(paragraphs: &[ely_lok::review::Paragraph]) -> Vec<SharedString> {
    let mut used = Vec::new();
    for paragraph in paragraphs {
        if paragraph.style.is_empty() {
            continue;
        }
        // The body already gives the names the list has.
        let name = SharedString::from(paragraph.style.clone());
        if !used.contains(&name) {
            used.push(name);
        }
    }
    used
}

/// Whether `name` is one of Writer's built-in paragraph styles.
fn is_builtin_paragraph(name: &str) -> bool {
    PARAGRAPH.iter().any(|(kernel, ..)| *kernel == name)
}

/// Filters paragraph styles while keeping the active style visible.
pub(super) fn visible_paragraph_styles(
    all: &[SharedString],
    used: &[SharedString],
    current: Option<&str>,
    filter: StyleFilter,
) -> Vec<SharedString> {
    let current = current.filter(|name| known(name));
    match filter {
        StyleFilter::All => all.to_vec(),
        StyleFilter::InUse => {
            let mut out: Vec<SharedString> = all
                .iter()
                .filter(|name| used.contains(name) || current == Some(name.as_str()))
                .cloned()
                .collect();
            if out.is_empty()
                && let Some(standard) = all.iter().find(|name| name.as_str() == "Standard")
            {
                out.push(standard.clone());
            }
            out
        }
        StyleFilter::Common => {
            let mut out = Vec::new();
            for common in COMMON_PARAGRAPH {
                if let Some(found) = all.iter().find(|name| name.as_str() == *common) {
                    out.push(found.clone());
                }
            }
            for name in all {
                let keep = !is_builtin_paragraph(name) || current == Some(name.as_str());
                if keep && !out.contains(name) {
                    out.push(name.clone());
                }
            }
            out
        }
    }
}

impl Props {
    pub(super) fn style_group(&self, window: &mut Window, cx: &mut Context<Self>) -> PropertyGroup {
        let (paragraphs, used, characters) = self
            .shown
            .as_ref()
            .map(|shown| {
                (
                    shown.paragraph.clone(),
                    shown.used_styles.clone(),
                    shown.character.clone(),
                )
            })
            .unwrap_or_default();
        let current = self.state(".uno:StyleApply", cx);
        let listed_current = current
            .as_deref()
            .map(|name| builtin::listed(&PARAGRAPH, name));
        let visible = visible_paragraph_styles(
            &paragraphs,
            &used,
            listed_current.as_deref(),
            self.style_filter,
        );
        let paragraph = self.style_box(
            "doc-props-paragraph",
            visible,
            current.clone(),
            ("ParagraphStyles", &PARAGRAPH),
            window,
            cx,
        );
        let character_style = self.state(".uno:CharStyle", cx);
        let character = self.style_box(
            "doc-props-character",
            characters,
            character_style.clone(),
            ("CharacterStyles", &CHARACTER),
            window,
            cx,
        );
        let tip = |key: &str| Docs::text(cx, key, &[]);
        PropertyGroup::new(tip("doc.props.style"))
            .row(tip("doc.props.style_filter"), self.style_filter_bar(cx))
            .row(
                tip("doc.props.paragraph"),
                row([
                    paragraph,
                    self.new_style("2", cx),
                    self.update_style("2", current, cx),
                ]),
            )
            .row(
                tip("doc.props.character"),
                row([
                    character,
                    self.new_style("1", cx),
                    self.update_style("1", character_style, cx),
                ]),
            )
    }

    /// Compact paragraph style box for the top toolbar.
    pub(super) fn toolbar_style_box(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (paragraphs, used) = self
            .shown
            .as_ref()
            .map(|shown| (shown.paragraph.clone(), shown.used_styles.clone()))
            .unwrap_or_default();
        let current = self.state(".uno:StyleApply", cx);
        let listed_current = current
            .as_deref()
            .map(|name| builtin::listed(&PARAGRAPH, name));
        let visible = visible_paragraph_styles(
            &paragraphs,
            &used,
            listed_current.as_deref(),
            self.style_filter,
        );
        self.style_box(
            "doc-bar-style",
            visible,
            current,
            ("ParagraphStyles", &PARAGRAPH),
            window,
            cx,
        )
    }

    fn style_filter_bar(&self, cx: &Context<Self>) -> AnyElement {
        let this = cx.entity();
        SegmentedControl::new("doc-props-style-filter", self.style_filter.key())
            .size(ControlSize::Sm)
            .segment(
                "common",
                Docs::text(cx, "doc.props.styles_common", &[]),
                None,
            )
            .segment("used", Docs::text(cx, "doc.props.styles_used", &[]), None)
            .segment("all", Docs::text(cx, "doc.props.styles_all", &[]), None)
            .on_change(move |value, _, cx| {
                let filter = StyleFilter::from_key(value.as_ref());
                this.update(cx, |props, cx| props.filter_styles(filter, cx))
            })
            .into_any_element()
    }

    /// Shows the styles of `filter`; reads those in use.
    pub(super) fn filter_styles(&mut self, filter: StyleFilter, cx: &mut Context<Self>) {
        self.style_filter = filter;
        if filter == StyleFilter::InUse {
            self.read_styles(cx);
        }
        cx.notify();
    }

    /// A searchable style box; mixed states show as placeholder.
    fn style_box(
        &self,
        id: &'static str,
        names: Vec<SharedString>,
        current: Option<SharedString>,
        (family, styles): (&'static str, &'static [Builtin]),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let this = cx.entity();
        let input = window.use_keyed_state(
            SharedString::from(format!("{id}-input")),
            cx,
            TextInput::new,
        );
        let current = current.map(|name| SharedString::from(builtin::listed(styles, &name)));
        let label = Docs::text(
            cx,
            if family == "ParagraphStyles" {
                "doc.props.paragraph"
            } else {
                "doc.props.character"
            },
            &[],
        );
        let hint = match current.as_deref() {
            Some(ely_lok::MIXED) => Docs::text(cx, "office.props.mixed", &[]),
            Some(name) if known(name) && !names.iter().any(|listed| listed.as_ref() == name) => {
                builtin::shown(styles, name, cx)
            }
            _ => Docs::text(cx, "doc.props.choose", &[]),
        };
        if input.read(cx).label_text() != &label {
            input.update(cx, |input, cx| input.set_label(label, cx));
        }
        if input.read(cx).placeholder_text() != &hint {
            input.update(cx, |input, cx| input.set_placeholder(hint, cx));
        }
        let selected =
            current.filter(|name| known(name) && names.iter().any(|listed| listed == name));
        if selected.is_none()
            && !input.read(cx).focus_handle(cx).is_focused(window)
            && !input.read(cx).text().is_empty()
        {
            input.update(cx, |input, cx| input.set_text("", cx));
        }
        let choices = names.into_iter().map(|name| {
            let label = builtin::shown(styles, &name, cx);
            Choice::new(name, label)
        });
        let mut menu = Combobox::new(id, &input, choices)
            .size(ControlSize::Sm)
            .on_change(move |name, _, cx| {
                this.update(cx, |props, cx| {
                    props.run("format.style", &[name.as_ref(), family], cx)
                })
            });
        if let Some(name) = selected {
            menu = menu.selected(name);
        }
        menu.into_any_element()
    }

    fn new_style(&self, family: &'static str, cx: &Context<Self>) -> AnyElement {
        let this = cx.entity();
        Button::new(
            SharedString::from(format!("doc-props-new-style-{family}")),
            Docs::text(cx, "doc.props.new_style", &[]),
        )
        .size(ControlSize::Sm)
        .on_click(move |_, _, cx| {
            this.update(cx, |props, cx| {
                props.naming = Some(family);
                cx.notify();
            })
        })
        .into_any_element()
    }

    fn update_style(
        &self,
        family: &'static str,
        name: Option<SharedString>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let this = cx.entity();
        let id = format!("doc-props-update-style-{family}");
        let name = name.filter(|name| known(name));
        let button = Button::new(
            SharedString::from(id.clone()),
            Docs::text(cx, "doc.props.update_style", &[]),
        )
        .size(ControlSize::Sm)
        .disabled(name.is_none())
        .on_click({
            let name = name.clone();
            move |_, _, cx| {
                if let Some(name) = &name {
                    send(&this, "style.update", &[name.as_ref(), family], cx);
                }
            }
        });
        if name.is_some() {
            return button.into_any_element();
        }
        div()
            .id(SharedString::from(format!("{id}-why")))
            .child(button)
            .tooltip(Tooltip::text(Docs::text(cx, "doc.props.no_style", &[])))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_filter_orders_core_styles_and_keeps_custom_and_active() {
        let all: Vec<SharedString> = [
            "Header",
            "Heading 2",
            "My Company Note",
            "Standard",
            "Heading 1",
            "Footer",
            "Text body",
        ]
        .into_iter()
        .map(SharedString::from)
        .collect();
        let common = visible_paragraph_styles(&all, &[], Some("Footer"), StyleFilter::Common);
        assert_eq!(
            common,
            [
                "Standard",
                "Text body",
                "Heading 1",
                "Heading 2",
                "My Company Note",
                "Footer"
            ]
            .map(SharedString::from)
        );
        let used = ["Heading 1".into()];
        let in_use = visible_paragraph_styles(&all, &used, Some("Standard"), StyleFilter::InUse);
        assert_eq!(in_use, ["Standard", "Heading 1"].map(SharedString::from));
        assert_eq!(
            visible_paragraph_styles(&all, &used, None, StyleFilter::All),
            all
        );
    }
}
