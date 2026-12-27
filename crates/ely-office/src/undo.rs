//! Undo and Redo: keys and the Edit menu (#15).

use ely_gpui_component::{
    buttons::IconButton, primitives::IconName, secondary, theme::ControlSize,
};
use ely_lok::LokView;
use ely_ui::commands;
use gpui::{
    App, Context, Div, InteractiveElement as _, IntoElement, KeyBinding, MenuItem,
    ParentElement as _, actions, div,
};

use crate::{
    Host,
    lok::{Commands as _, Lok},
    text,
};

actions!(office, [Undo, Redo, Kept]);

/// Binds the page's chords, kept from macOS's menu bar elsewhere.
pub fn bind_page_keys(chords: Vec<KeyBinding>, cx: &mut App) {
    let kept: Vec<KeyBinding> = chords
        .iter()
        .filter_map(|chord| match kept(chord, cx) {
            Ok(binding) => Some(binding),
            Err(error) => {
                log::error!("office: a page chord has no counterpart: {error}");
                None
            }
        })
        .collect();
    cx.bind_keys(kept);
    cx.bind_keys(chords);
}

/// `chord` as the window's own, doing nothing.
fn kept(chord: &KeyBinding, cx: &App) -> anyhow::Result<KeyBinding> {
    let keys: Vec<String> = chord
        .keystrokes()
        .iter()
        .map(|key| key.inner().unparse(cx.platform_info().os))
        .collect();
    let window = gpui::KeyBindingContextPredicate::parse(commands::CONTEXT)?;
    let window = Some(std::rc::Rc::new(window));
    let binding = KeyBinding::load(&keys.join(" "), Box::new(Kept), window, false, None, cx)?;
    Ok(binding)
}

/// Command-Z, Shift-Command-Z; Ctrl+Y off the Mac.
pub fn bind_undo_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(secondary!("z"), Undo, Some(commands::CONTEXT)),
        KeyBinding::new(secondary!("shift-z"), Redo, Some(commands::CONTEXT)),
    ]);
    #[cfg(not(target_os = "macos"))]
    cx.bind_keys([KeyBinding::new("ctrl-y", Redo, Some(commands::CONTEXT))]);
}

/// A toolbar's Undo or Redo; greyed, it says why.
pub fn history_button<A: gpui::Action + Clone>(
    (id, icon, tip, why): (&'static str, IconName, &str, &str),
    able: bool,
    action: A,
    cx: &App,
) -> impl IntoElement + use<A> {
    let said = text(cx, if able { tip } else { why }, &[]);
    let selector = format!("{id} {said}");
    let button = IconButton::new(id, icon)
        .size(ControlSize::Sm)
        .tooltip(said)
        .disabled(!able)
        .on_click(move |_, window, cx| window.dispatch_action(Box::new(action.clone()), cx));
    div().debug_selector(move || selector).child(button)
}

/// Undo and Redo, greyed where the kernel can't.
pub fn undo_items((undo, redo): (bool, bool), cx: &App) -> [MenuItem; 2] {
    [
        MenuItem::action(text(cx, "office.undo", &[]), Undo).disabled(!undo),
        MenuItem::action(text(cx, "office.redo", &[]), Redo).disabled(!redo),
    ]
}

/// Whether the kernel last said Undo and Redo may run.
pub fn undo_able(view: &LokView) -> (bool, bool) {
    let on = |uno| view.state(uno) == Some("enabled");
    (on(".uno:Undo"), on(".uno:Redo"))
}

/// The kernel's undo, after input already sent.
pub trait Undoing: Host<Engine = Lok> {
    /// The window root, answering Undo and Redo.
    fn bind_undo(root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(
            cx.listener(|host: &mut Self, _: &Undo, _, cx| host.step_history("edit.undo", cx)),
        )
        .on_action(
            cx.listener(|host: &mut Self, _: &Redo, _, cx| host.step_history("edit.redo", cx)),
        )
        .on_action(|_: &Kept, _, _| log::info!("office: the page's chord, off the page"))
    }

    /// Runs `id`, Undo or Redo, where edits are taken.
    fn step_history(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.refuses(cx) {
            self.run_active(id, &[], cx);
        }
    }
}

impl<H: Host<Engine = Lok>> Undoing for H {}

/// Whether a write changed the document; unknown failures count.
pub fn wrote<T>(done: &std::io::Result<T>) -> bool {
    !matches!(done, Err(error) if ely_lok::is_nothing(error) || ely_lok::is_stale(error))
}

/// As `wrote`; `Ok(false)` is the write's own check stopping it.
pub fn wrote_if(done: &std::io::Result<bool>) -> bool {
    done.as_ref().map_or_else(|_| wrote(done), |wrote| *wrote)
}

/// As `wrote`; `Ok(Err(..))` is the write's own refusal.
pub fn wrote_checked<T, E>(done: &std::io::Result<Result<T, E>>) -> bool {
    done.as_ref().map_or_else(|_| wrote(done), Result::is_ok)
}
