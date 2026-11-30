//! The toolbar above the page (GitHub #67).

use ely_gpui_component::{
    buttons::IconButton,
    primitives::IconName,
    shell::{Toolbar, ToolbarGroup, ToolbarSeparator},
    theme::{ActiveTheme as _, ControlSize},
};
use ely_office::panel::{font_box, size_box, toggle};
use gpui::{
    AnyElement, App, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, div, rems,
};

use super::Props;
use crate::docs::Docs;

/// Word's Home row: the panel's commands, one click away.
pub struct Bar {
    props: Entity<Props>,
    _props: Subscription,
}

impl Bar {
    pub fn new(props: Entity<Props>, cx: &mut Context<Self>) -> Self {
        let observed = cx.observe(&props, |_, _, cx| cx.notify());
        Bar { props, _props: observed }
    }
}

impl Render for Bar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.props.update(cx, |props, cx| props.toolbar(window, cx))
    }
}

impl Props {
    fn toolbar(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(shown) = &self.shown else {
            return div().into_any_element();
        };
        let (undo, redo) = ely_office::undo_able(shown.view.read(cx));
        let why = "doc.why.selection";
        let mark = |props: &Self, command: &'static str, icon, tip, cx: &Context<Self>| {
            let mixed = props.mixed(command, cx);
            let button = mixed_mark(toggle(props, command, (Some(icon), ""), (tip, why), cx), mixed, cx);
            div().debug_selector(move || format!("doc-bar {command}")).child(button)
        };
        let history = ToolbarGroup::new()
            .child(history(("doc-bar-undo", IconName::Undo2, "office.undo", "office.why.undo"), undo, ely_office::Undo, cx))
            .child(history(("doc-bar-redo", IconName::Redo2, "office.redo", "office.why.redo"), redo, ely_office::Redo, cx));
        let name = Docs::text(cx, "doc.props.font", &[]);
        let font = font_box(self, ("doc-bar-font", name), &self.fonts, window, cx);
        let size = size_box(self, ("doc-bar-size", Docs::text(cx, "doc.props.size", &[])), window, cx);
        let text = ToolbarGroup::new()
            .child(div().w(rems(10.)).child(font))
            .child(div().w(rems(4.5)).child(size));
        let marks = ToolbarGroup::new()
            .child(mark(self, "format.bold", IconName::Bold, "doc.props.bold", cx))
            .child(mark(self, "format.italic", IconName::Italic, "doc.props.italic", cx))
            .child(mark(self, "format.underline", IconName::Underline, "doc.props.underline", cx))
            .child(mark(self, "format.strikeout", IconName::Strikethrough, "doc.props.strikeout", cx));
        let align = ToolbarGroup::new()
            .child(mark(self, "paragraph.left", IconName::AlignLeft, "doc.props.left", cx))
            .child(mark(self, "paragraph.center", IconName::AlignCenter, "doc.props.center", cx))
            .child(mark(self, "paragraph.right", IconName::AlignRight, "doc.props.right", cx))
            .child(mark(self, "paragraph.justify", IconName::AlignJustify, "doc.props.justify", cx));
        let lists = ToolbarGroup::new()
            .child(mark(self, "list.bullets", IconName::List, "doc.props.bullets", cx))
            .child(mark(self, "list.numbering", IconName::ListOrdered, "doc.props.numbering", cx));
        let bar = Toolbar::new()
            .child(history)
            .child(ToolbarSeparator)
            .child(text)
            .child(ToolbarSeparator)
            .child(marks)
            .child(ToolbarSeparator)
            .child(align)
            .child(ToolbarSeparator)
            .child(lists);
        // Narrow windows scroll it sideways.
        div()
            .id("doc-bar")
            .debug_selector(|| "doc-bar".into())
            .overflow_x_scroll()
            .border_b_1()
            .border_color(cx.theme().colors.border)
            .child(bar)
            .into_any_element()
    }
}

impl Props {
    /// The selection bar's marks, lit and run as the toolbar's.
    pub(crate) fn selection_marks(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        use ely_office::panel::Panel as _;
        let marks = [
            ("format.bold", ".uno:Bold", IconName::Bold, "doc.props.bold"),
            ("format.italic", ".uno:Italic", IconName::Italic, "doc.props.italic"),
            ("format.underline", ".uno:Underline", IconName::Underline, "doc.props.underline"),
            ("format.strikeout", ".uno:Strikeout", IconName::Strikethrough, "doc.props.strikeout"),
        ];
        marks
            .into_iter()
            .map(|(command, uno, icon, tip)| {
                let state = self.state(uno, cx);
                let button = toggle(self, command, (Some(icon), ""), (tip, "doc.why.selection"), cx);
                let button = mixed_mark(button, self.mixed(command, cx), cx);
                div().debug_selector(move || format!("doc-mini {command} {state:?}")).child(button).into_any_element()
            })
            .collect()
    }

    /// Whether the selection holds `command`'s look in part.
    fn mixed(&self, command: &str, cx: &App) -> bool {
        use ely_office::panel::Panel as _;
        let uno = ely_lok::commands::find(command).ok().map(|found| found.uno);
        uno.and_then(|uno| self.state(uno, cx)).as_deref() == Some(ely_lok::MIXED)
    }
}

/// A dot on a mixed icon; it takes no room.
pub(crate) fn mixed_mark(button: AnyElement, mixed: bool, cx: &App) -> AnyElement {
    use gpui::prelude::FluentBuilder as _;
    let dot = div().absolute().top(rems(0.125)).right(rems(0.125)).size(rems(0.3125)).rounded_full().bg(cx.theme().colors.accent);
    div().relative().child(button).when(mixed, |host| host.child(dot)).into_any_element()
}

/// Undo or Redo; greyed, it says why.
fn history<A: gpui::Action + Clone>(
    (id, icon, tip, why): (&'static str, IconName, &str, &str),
    able: bool,
    action: A,
    cx: &Context<Props>,
) -> impl IntoElement {
    let said = Docs::text(cx, if able { tip } else { why }, &[]);
    let selector = format!("{id} {said}");
    let button = IconButton::new(id, icon)
        .size(ControlSize::Sm)
        .tooltip(said)
        .disabled(!able)
        .on_click(move |_, window, cx| window.dispatch_action(Box::new(action.clone()), cx));
    div().debug_selector(move || selector).child(button)
}
