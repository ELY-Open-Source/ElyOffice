//! Keys, mouse, IME and clipboard for LokView (LOK-06, LOK-07).

use ely_gpui_component::secondary;
use std::io;

use ely_platform::clipboard;
use gpui::{
    App, Context, KeyBinding, KeyDownEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Window, actions,
};

use super::{LokView, clip, clock::Picture, handles};
use crate::{Doc, Mouse, Rect, Worker};

actions!(
    lok_view,
    [Copy, Cut, Paste, PasteText, NextField, PreviousField]
);

/// AltGr's characters are text, though Ctrl and Alt show.
pub fn types(event: &KeyDownEvent) -> bool {
    let keys = &event.keystroke;
    event.prefer_character_input
        && keys.key_char.is_some()
        && keys.modifiers.control
        && keys.modifiers.alt
}

/// The key context of every LokView.
pub const CONTEXT: &str = "LokView";

/// Binds the clipboard keys; call once at startup.
pub fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(secondary!("c"), Copy, Some(CONTEXT)),
        KeyBinding::new(secondary!("x"), Cut, Some(CONTEXT)),
        KeyBinding::new(secondary!("v"), Paste, Some(CONTEXT)),
        // The document owns Tab, as office apps do.
        KeyBinding::new("tab", NextField, Some(CONTEXT)),
        KeyBinding::new("shift-tab", PreviousField, Some(CONTEXT)),
    ]);
}

/// A write the app queues; it says whether it wrote.
pub(super) type Write = Box<dyn FnOnce(&mut Worker, &Doc) -> bool + Send>;

/// One queued request; the queue keeps input order.
pub(super) enum Input {
    Key {
        char_code: u32,
        key_code: i32,
    },
    Mouse(Mouse),
    /// The composition becomes `text`; `ends` commits it.
    Text {
        text: String,
        ends: bool,
    },
    Copy {
        cut: bool,
    },
    Paste,
    /// The clipboard's plain text, in the caret's format.
    PasteText,
    /// Paste Special from the held copy, checked as it runs.
    PasteOnly(&'static str),
    /// A function the kernel offers then, else Enter or Tab.
    Complete {
        name: Option<String>,
        key: Option<(u32, i32)>,
    },
    /// The kernel's color scheme, tinted for reading; not an edit.
    Theme(Option<String>),
    /// Commands in order, from one read.
    Run {
        commands: Vec<(&'static str, Vec<String>)>,
        /// The document as read, for commands by number.
        at: Option<crate::Doc>,
    },
    /// A handle of the selected object, moved.
    Drag {
        from: (i32, i32),
        to: (i32, i32),
    },
    /// The area shown in twips, and the tile scale.
    Visible(Rect, (u32, i32)),
    /// One continuous picture while Writer lays out later pages.
    First(Rect, (u32, u32)),
    /// As `Visible`, a scroll that may wait for tiles.
    Scrolled(Rect, (u32, i32)),
    /// Shows sheet or slide `part`, from 0.
    Part(usize),
    /// Turns `step` parts; a picked object takes the arrow `key`.
    Turn {
        step: i32,
        key: Option<(u32, i32)>,
    },
    /// A write the app made; its caller gets the outcome.
    Write(Write),
}

/// What an input gives back.
pub(super) enum Back {
    First(Option<crate::Tile>),
    Copied,
    Shown(usize),
    /// A sheet ask's part before and after.
    Sheet(usize, usize),
    /// Whether a function was taken.
    Completed(bool),
}

impl Input {
    /// For the log: the kind, never the text.
    pub(super) fn kind(&self) -> &'static str {
        match self {
            Input::Key { .. } => "key",
            Input::Mouse(_) => "mouse",
            Input::Text { .. } => "text",
            Input::Copy { .. } => "copy",
            Input::Paste | Input::PasteText | Input::PasteOnly(_) => "paste",
            Input::Complete { .. } => "complete",
            Input::Theme(_) => "theme",
            Input::Run { commands, .. } => commands.first().map_or("run", |(id, _)| id),
            Input::Drag { .. } => "drag",
            Input::Visible(..) => "visible",
            Input::First(..) => "first screen",
            Input::Scrolled(..) => "scrolled",
            Input::Part(_) | Input::Turn { .. } => "part",
            Input::Write(_) => "write",
        }
    }

    /// Whether the input may change the document.
    pub(super) fn edits(&self) -> bool {
        match self {
            Input::Key { key_code, .. } => !crate::commands::moves(*key_code),
            Input::Mouse(_)
            | Input::Turn { .. }
            | Input::Copy { cut: false }
            | Input::Visible(..)
            | Input::First(..)
            | Input::Scrolled(..)
            | Input::Part(_)
            | Input::Theme(_) => false,
            Input::Run { commands, .. } => {
                commands.iter().any(|(id, _)| crate::commands::edits(id))
            }
            Input::Text { .. }
            | Input::Copy { cut: true }
            | Input::Paste
            | Input::PasteText
            | Input::PasteOnly(_)
            | Input::Drag { .. }
            | Input::Complete { .. }
            | Input::Write(_) => true,
        }
    }

    /// Changes are decided, and named files written, under a cover.
    pub(super) fn reaches_covered(&self) -> bool {
        match self {
            Input::Write(_) => true,
            // A click paints with an armed brush.
            Input::Mouse(_) => false,
            Input::Run { commands, .. } => {
                !self.edits() || commands.iter().all(|(id, _)| id.starts_with("track."))
            }
            _ => !self.edits(),
        }
    }

    /// Whether it is a Replace All, which changes any part.
    pub(super) fn replaces_all(&self) -> bool {
        let Input::Run { commands, .. } = self else {
            return false;
        };
        commands.iter().any(|(id, values)| {
            matches!(*id, "find.replace" | "text.replace" | "text.replace_breaks")
                && values.get(2).is_some_and(|command| command == "3")
        })
    }
}

/// vcl modifier bits.
const SHIFT: i32 = 0x1000;
const MOD1: i32 = 0x2000;
const MOD2: i32 = 0x4000;
const MOD3: i32 = 0x8000;

/// vcl bits for GPUI modifiers; macOS Cmd is MOD1.
fn vcl_modifiers(modifiers: &Modifiers) -> i32 {
    let mut bits = 0;
    if modifiers.shift {
        bits |= SHIFT;
    }
    if modifiers.alt {
        bits |= MOD2;
    }
    if cfg!(target_os = "macos") {
        if modifiers.platform {
            bits |= MOD1;
        }
        if modifiers.control {
            bits |= MOD3;
        }
    } else if modifiers.control {
        bits |= MOD1;
    }
    bits
}

/// A non-text keystroke as (char, vcl code).
pub(super) fn vcl_key(keystroke: &Keystroke) -> Option<(u32, i32)> {
    let modifiers = &keystroke.modifiers;
    let command =
        modifiers.control || modifiers.platform || (modifiers.alt && !cfg!(target_os = "macos"));
    let named = match keystroke.key.as_str() {
        "down" => Some(1024),
        "up" => Some(1025),
        "left" => Some(1026),
        "right" => Some(1027),
        "home" => Some(1028),
        "end" => Some(1029),
        "pageup" => Some(1030),
        "pagedown" => Some(1031),
        "enter" => Some(1280),
        "escape" => Some(1281),
        "tab" => Some(1282),
        "backspace" => Some(1283),
        "space" if command => Some(1284),
        "insert" => Some(1285),
        "delete" => Some(1286),
        // Kernel help is LibreOffice's manual.
        "f1" => return None,
        key => key
            .strip_prefix('f')
            .and_then(|n| n.parse::<i32>().ok())
            .filter(|n| (1..=26).contains(n))
            .map(|n| 767 + n),
    };
    let code = match named {
        Some(code) => code,
        None if !command => return None,
        None => {
            let mut chars = keystroke.key.chars();
            match (chars.next(), chars.next()) {
                (Some(c @ 'a'..='z'), None) => 512 + (c as i32 - 'a' as i32),
                (Some(c @ '0'..='9'), None) => 256 + (c as i32 - '0' as i32),
                _ => return None,
            }
        }
    };
    Some((0, code | vcl_modifiers(modifiers)))
}

/// LOK mouse buttons: 1 left, 2 middle, 4 right.
fn lok_button(button: MouseButton) -> Option<i32> {
    match button {
        MouseButton::Left => Some(1),
        MouseButton::Middle => Some(2),
        MouseButton::Right => Some(4),
        _ => None,
    }
}

/// Revision, tile generation and events heard after an input.
pub(super) type Read = Option<(u64, u64, u64)>;

/// Runs one input; its outcome, read and picture.
pub(super) fn run(
    worker: &mut Worker,
    doc: &Doc,
    input: Input,
) -> (io::Result<Option<Back>>, Read, Picture) {
    let (counts, edits) = (
        !matches!(
            input,
            Input::Visible(..) | Input::Scrolled(..) | Input::First(..)
        ),
        input.edits(),
    );
    let state = |worker: &mut Worker| {
        worker
            .state(doc)
            .inspect_err(|error| log::warn!("lok: state unread: {}", crate::logged(error)))
            .ok()
    };
    let before = edits.then(|| state(worker)).flatten();
    let done = apply(worker, doc, input);
    // A failed input may have moved the revision too.
    let now = counts.then(|| state(worker)).flatten();
    let picture = super::clock::picture(before, now, done.is_err());
    (
        done,
        now.map(|(rev, generation, _, heard)| (rev, generation, heard)),
        picture,
    )
}

fn apply(worker: &mut Worker, doc: &Doc, input: Input) -> io::Result<Option<Back>> {
    let done = match input {
        Input::Key {
            char_code,
            key_code,
        } => worker.post_key(doc, char_code, key_code),
        Input::Turn { step, key } => return Ok(worker.turn(doc, step, key)?.map(Back::Shown)),
        Input::Mouse(event) => worker.post_mouse(doc, event),
        Input::Drag { from, to } => worker.drag_graphic(doc, from, to),
        Input::First(area, pixels) => {
            let tile = doc
                .paint_tile(worker, area, pixels)
                .inspect_err(|e| log::warn!("lok: first screen fallback: {}", crate::logged(e)))
                .ok();
            return Ok(Some(Back::First(tile)));
        }
        Input::Visible(area, scale) | Input::Scrolled(area, scale) => {
            doc.visible_area(worker, area, scale)
        }
        Input::Part(part) => {
            let (before, shown) = doc.show_sheet(worker, part)?;
            return Ok(Some(Back::Sheet(before, shown)));
        }
        Input::Complete { name, key } => {
            let taken = doc.complete_function(worker, name.as_deref(), key)?;
            return Ok(Some(Back::Completed(taken)));
        }
        Input::Theme(None) => worker.run(doc, "view.theme", &[super::SCHEME]),
        Input::Theme(Some(tint)) => worker
            .run(doc, "view.theme", &[super::READING])
            .and_then(|()| worker.run(doc, "view.tint", &[&tint])),
        Input::Text { text, ends } => worker.post_text(doc, false, &text).and_then(|()| {
            if ends {
                worker.post_text(doc, true, "")
            } else {
                Ok(())
            }
        }),
        Input::Copy { cut } => {
            let copied = clip::copy_out(worker, doc, cut, |clip| {
                clipboard::write(clip).map_err(io::Error::other)
            });
            return copied.map(|copied| copied.map(|_| Back::Copied));
        }
        Input::Run { commands, at } => {
            let values: Vec<Vec<&str>> = commands
                .iter()
                .map(|(_, values)| values.iter().map(String::as_str).collect())
                .collect();
            let commands: Vec<(&str, &[&str])> = commands
                .iter()
                .zip(&values)
                .map(|((id, _), values)| (*id, values.as_slice()))
                .collect();
            worker.run_all(at.as_ref().unwrap_or(doc), &commands)
        }
        Input::Paste => clip::paste(worker, doc),
        Input::PasteText => clip::paste_text(worker, doc),
        Input::PasteOnly(id) => clip::paste_copied(worker, doc, id),
        Input::Write(write) => {
            if write(worker, doc) {
                Ok(())
            } else {
                Err(crate::nothing("the write"))
            }
        }
    };
    done.map(|()| None)
}

impl LokView {
    /// Shows part `part` after the input queued before it.
    pub fn show_part(&mut self, part: usize) {
        log::info!("lok: shows part {part}");
        self.stop_moving();
        self.part = part;
        self.send(Input::Part(part));
        // Timed from the last ask; armed by its own answer.
        self.switching = Some((self.sent, std::time::Instant::now()));
    }

    /// Whether a possible edit is still queued.
    pub fn edit_pending(&self) -> bool {
        self.applied < self.last_edit
    }

    /// How many edits reached the kernel.
    pub fn edited(&self) -> u64 {
        self.edited
    }

    /// The sequence number of the last queued input.
    pub fn sent(&self) -> u64 {
        self.sent
    }

    /// The last input the kernel took.
    pub fn applied(&self) -> u64 {
        self.applied
    }

    /// Whether input `seq` reached the kernel.
    pub fn reached(&self, seq: u64) -> bool {
        self.applied >= seq
    }

    /// Whether every queued input landed and was reported.
    pub fn settled(&self) -> bool {
        self.applied >= self.sent && !self.unreported
    }

    /// Posts a non-text key; text waits for the IME.
    pub(super) fn key_down(&mut self, keystroke: &Keystroke) -> bool {
        if keystroke.key == "enter" && keystroke.modifiers == Modifiers::none() {
            self.complete_or_press(keystroke);
            return true;
        }
        let Some((char_code, key_code)) = vcl_key(keystroke) else {
            return false;
        };
        self.send(Input::Key {
            char_code,
            key_code,
        });
        true
    }

    /// Posts a mouse event at a view position (LOK-04).
    pub(super) fn mouse(
        &mut self,
        kind: i32,
        position: gpui::Point<Pixels>,
        button: i32,
        count: usize,
        modifiers: &Modifiers,
    ) {
        if (kind, button) == (0, 1) {
            self.mend();
        }
        // The kernel reads clicks in tile twips.
        let (x, y) = self.tile_point(position);
        self.send(Input::Mouse(Mouse {
            kind,
            x,
            y,
            count: count.max(1) as i32,
            buttons: button,
            modifiers: vcl_modifiers(modifiers),
        }));
    }

    pub(super) fn on_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if types(event) {
            return;
        }
        if let Some(action) = clip::chord(&event.keystroke) {
            log::info!("lok: clipboard key {} as its action", event.keystroke.key);
            window.dispatch_action(action, cx);
            cx.stop_propagation();
            return;
        }
        let completing = self.completion.pending();
        if self.walk(&event.keystroke, cx)
            || self.turn_key(&event.keystroke)
            || self.key_down(&event.keystroke)
        {
            if !completing && self.completion.pending() {
                cx.notify();
            }
            cx.stop_propagation();
        }
    }

    pub(super) fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(button) = lok_button(event.button) else {
            return;
        };
        // Another button waits until the held thing is let go.
        if event.button != MouseButton::Left && self.holds_own() {
            return;
        }
        window.focus(&self.focus, cx);
        if event.button == MouseButton::Middle && self.autoscrolls() {
            return self.start_autoscroll(event.position, window, cx);
        }
        self.activate_pane(event.position);
        self.right_at = (event.button == MouseButton::Right).then_some(event.position);
        // The kernel would edit the chart in place.
        if event.button == MouseButton::Left && self.opens_chart(event) {
            cx.emit(crate::view::ChartOpened);
            return;
        }
        if event.button == MouseButton::Left
            && !self.on_formula(event)
            && (self.grab(event.position)
                || self.hold_border(event.position)
                || self.pick(event.position, event.click_count, &event.modifiers))
        {
            cx.notify();
            return;
        }
        if event.button == MouseButton::Left {
            self.press(cx);
        }
        self.mouse(
            0,
            event.position,
            button,
            event.click_count,
            &event.modifiers,
        );
        if event.button == MouseButton::Left {
            self.pressed(event.click_count);
        }
    }

    pub(super) fn on_mouse_up(
        &mut self,
        event: &MouseUpEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let left = event.button == MouseButton::Left;
        if !left && self.holds_own() {
            return;
        }
        // The kernel never saw this button go down.
        if event.button == MouseButton::Middle && self.autoscrolls() || left && self.ends_opening()
        {
            return;
        }
        if left
            && (self.drop_border(event.position, cx)
                || self.drop_carry(event.position, event.click_count, &event.modifiers)
                || self.drop_grip(event.position))
        {
            cx.notify();
            return;
        }
        let Some(button) = lok_button(event.button) else {
            return;
        };
        if left {
            // The kernel hears a release only of its press.
            if !self.dragging {
                return;
            }
            self.release(cx);
        }
        self.mouse(
            1,
            event.position,
            button,
            event.click_count,
            &event.modifiers,
        );
    }

    /// Ends a drag released outside the view.
    pub(super) fn on_mouse_up_out(
        &mut self,
        event: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.holds() {
            self.on_mouse_up(event, window, cx);
        }
    }

    pub(super) fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.grip.is_some() {
            let to = self.doc_point(event.position);
            self.grip = self.grip.map(|grip| handles::Grip { to, ..grip });
            cx.notify();
            return;
        }
        if self.move_border(event.position) {
            cx.notify();
            return;
        }
        // A drag's moves come from the window (render.rs).
        if event.pressed_button.is_none() && !self.stale() {
            // A hover: the kernel answers with its pointer.
            self.mouse(2, event.position, 0, 1, &event.modifiers);
        }
    }

    pub(super) fn on_copy(&mut self, _: &Copy, _: &mut Window, _: &mut Context<Self>) {
        self.copy(false);
    }

    /// Copies the selection out, or cuts it.
    pub fn copy(&mut self, cut: bool) {
        self.send(Input::Copy { cut });
    }

    /// Pastes the system clipboard.
    pub fn paste(&mut self) {
        self.send(Input::Paste);
    }

    pub(super) fn on_next_field(&mut self, _: &NextField, _: &mut Window, cx: &mut Context<Self>) {
        self.next_field();
        cx.notify();
    }

    /// Tab takes the offered function, else moves on.
    pub(super) fn next_field(&mut self) {
        self.complete_or_press(&Keystroke::parse("tab").expect("a keystroke"));
    }

    pub(super) fn on_previous_field(
        &mut self,
        _: &PreviousField,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
        self.key_down(&Keystroke::parse("shift-tab").expect("a keystroke"));
    }

    pub(super) fn on_cut(&mut self, _: &Cut, _: &mut Window, _: &mut Context<Self>) {
        self.copy(true);
    }

    pub(super) fn on_paste(&mut self, _: &Paste, _: &mut Window, _: &mut Context<Self>) {
        self.paste();
    }

    pub(super) fn on_paste_text(&mut self, _: &PasteText, _: &mut Window, _: &mut Context<Self>) {
        self.paste_text();
    }

    /// Pastes values or formulas alone (TABLE-08).
    pub fn paste_only(&mut self, id: &'static str) {
        self.send(Input::PasteOnly(id));
    }
}

#[cfg(test)]
mod tests;
