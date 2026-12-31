use std::io;

use super::with_doc;
use crate::commands::{Arg, Check, Command};

use crate::ffi::Document;
use crate::history::Step;
use crate::ipc::{self, Pack, Unpack};

/// `.uno:Paste` arguments, as `doc_paste` sets them.
const PASTE_ARGS: &str = r#"{"AnchorType":{"type":"unsigned short","value":"1"},"IgnoreComments":{"type":"boolean","value":"true"},"SkipDetection":{"type":"boolean","value":"true"}}"#;
/// The clipboard flavors Ely moves (LOK-06).
const CLIP_MIMES: [&str; 3] = ["text/html", "text/plain;charset=utf-8", "image/png"];

/// A failed request as its error text.
pub(super) fn invalid(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, what.to_string())
}

/// One tile, its generation and whether it was mirrored back.
fn paint(unpack: &mut Unpack) -> io::Result<(u64, Vec<u8>, bool)> {
    let id = unpack.u64()?;
    let (x, y, w, h) = (unpack.i64()?, unpack.i64()?, unpack.i64()?, unpack.i64()?);
    let (pw, ph) = (unpack.i64()?, unpack.i64()?);
    let geometry_ok = (1..=i32::MAX as i64).contains(&w)
        && (1..=i32::MAX as i64).contains(&h)
        && pw > 0
        && ph > 0;
    let len = (geometry_ok)
        .then(|| (pw as u64).checked_mul(ph as u64)?.checked_mul(4))
        .flatten()
        .filter(|len| *len <= (ipc::MAX_FRAME - 16) as u64);
    let Some(len) = len else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "bad tile geometry",
        ));
    };
    // Read first: an invalidation mid-paint must outdate it.
    let generation = crate::events::generation(id);
    let rect = (x as i32, y as i32, w as i32, h as i32);
    let (at, tile, rtl) = with_doc(id, |doc| {
        let mut tile = vec![0u8; len as usize];
        doc.paint_rect(&mut tile, (pw as i32, ph as i32), rect);
        // Calc mirrors a right-to-left sheet's tiles; flip them back.
        let rtl = doc.kind() == 1 && right_to_left(doc, doc.part());
        if rtl {
            mirror(&mut tile, pw as usize);
        }
        ((doc.part(), doc.edit_mode()), tile, rtl)
    })?;
    crate::events::painted(id, at, rect);
    Ok((generation, tile, rtl))
}

/// Whether sheet `part` is laid out right to left (#256).
fn right_to_left(doc: &Document, part: i32) -> bool {
    let info = doc.part_info(part).unwrap_or_default();
    serde_json::from_str::<serde_json::Value>(&info)
        .is_ok_and(|info| info["rtllayout"].as_u64() == Some(1))
}

/// Reverses each row of `width` four-byte pixels.
fn mirror(pixels: &mut [u8], width: usize) {
    for row in pixels.chunks_exact_mut(width * 4) {
        row.as_chunks_mut::<4>().0.reverse();
    }
}

/// One slide's whole picture at the asked pixels.
pub(super) fn part_painted(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let (id, part, master) = (unpack.u64()?, unpack.u64()?, unpack.u64()? != 0);
    let (pw, ph) = (unpack.u64()?, unpack.u64()?);
    let len = (pw > 0 && ph > 0)
        .then(|| pw.checked_mul(ph)?.checked_mul(4))
        .flatten()
        .filter(|len| *len <= (ipc::MAX_FRAME - 16) as u64)
        .ok_or_else(|| invalid("bad part geometry"))?;
    let part = i32::try_from(part).map_err(|_| invalid("bad part"))?;
    let at = (part, i32::from(master));
    let (size, pixels) = with_doc(id, |doc| {
        if part >= doc.parts() {
            return Err(invalid("no such part"));
        }
        let mut pixels = vec![0u8; len as usize];
        doc.paint_part(&mut pixels, at, (pw as i32, ph as i32));
        Ok((doc.size(), pixels))
    })??;
    // The kernel counts the whole slide as painted.
    crate::events::painted(id, at, (0, 0, size.0 as i32, size.1 as i32));
    Ok(pixels)
}

/// A painted tile behind its generation.
pub(super) fn painted(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let (generation, tile, rtl) = paint(unpack)?;
    let mut body = Pack::new().u64(generation).u64(u64::from(rtl)).bytes();
    body.extend_from_slice(&tile);
    Ok(body)
}

/// The kernel's accelerators that close its frame or quit.
const CLOSING: [i64; 3] = [534, 771, 528];
/// Edit Mode and the Extension Manager crash the kernel here.
const CRASHING: [i64; 2] = [0x320c, 0x6204];

/// Refuses the keys that end the frame or the kernel.
pub(super) fn allowed(key_code: i64) -> io::Result<()> {
    // Mod1 with W, F4 or Q closes our document.
    let why = if key_code & 0x2000 != 0 && CLOSING.contains(&(key_code & 0x0fff)) {
        "closes the kernel's frame"
    } else if CRASHING.contains(&key_code) {
        "would crash the kernel"
    } else {
        return Ok(());
    };
    Err(io::Error::other(format!(
        "{}key {key_code} {why}",
        ipc::NO_KEY
    )))
}

/// A key press and release (LOK-06).
pub(super) fn key(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let (id, char_code, key_code) = (unpack.u64()?, unpack.i64()?, unpack.i64()?);
    allowed(key_code)?;
    // Return opens a selected formula in the app (#270).
    if key_code == RETURN && crate::events::open_formula(id) {
        return Ok(Vec::new());
    }
    with_doc(id, |doc| {
        doc.post_key(0, char_code as i32, key_code as i32);
        doc.post_key(1, char_code as i32, key_code as i32);
    })?;
    Ok(Vec::new())
}

/// Return, with no modifier.
const RETURN: i64 = 1280;

/// Turns `step` parts in order, or posts the arrow (-1).
pub(super) fn turn(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let (id, step, char_code, key_code) =
        (unpack.u64()?, unpack.i64()?, unpack.i64()?, unpack.i64()?);
    allowed(key_code)?;
    // Earlier input's callbacks already landed here.
    if key_code != 0 && crate::events::picked(id) {
        with_doc(id, |doc| {
            doc.post_key(0, char_code as i32, key_code as i32);
            doc.post_key(1, char_code as i32, key_code as i32);
        })?;
        return Ok(Pack::new().i64(-1).bytes());
    }
    let shown = with_doc(id, |doc| {
        let (part, last) = (i64::from(doc.part()), i64::from(doc.parts()) - 1);
        let next = (part + step).clamp(0, last.max(0));
        if next != part {
            doc.set_part(next as i32);
        }
        next
    })?;
    Ok(Pack::new().i64(shown).bytes())
}

/// One mouse event: kind, x, y, count, buttons, modifiers.
pub(super) fn mouse(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let id = unpack.u64()?;
    let mut event = [0i32; 6];
    for slot in &mut event {
        *slot = unpack.i64()? as i32;
    }
    if !(0..=2).contains(&event[0]) {
        return Err(invalid("bad mouse event"));
    }
    let [kind, x, y, count, buttons, modifiers] = event;
    // A double click opens a formula in the app (#270).
    let kept = buttons == 1
        && match kind {
            0 => crate::events::press_formula(id, (x, y), if modifiers == 0 { count } else { 1 }),
            kind => crate::events::held_press(id, kind == 1),
        };
    if !kept {
        with_doc(id, |doc| doc.post_mouse(event))?;
    }
    Ok(Vec::new())
}

/// A selected object's handle drag: 0 start, 1 end.
pub(super) fn graphic(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let (id, kind, x, y) = (unpack.u64()?, unpack.i64()?, unpack.i64()?, unpack.i64()?);
    if !(0..=1).contains(&kind) {
        return Err(invalid("bad graphic selection"));
    }
    with_doc(id, |doc| {
        doc.set_graphic_selection(kind as i32, x as i32, y as i32)
    })?;
    Ok(Vec::new())
}

/// IME text: 0 composing, 2 commit (LOK-07).
pub(super) fn text(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let (id, kind, text) = (unpack.u64()?, unpack.i64()?, unpack.str()?);
    if kind != 0 && kind != 2 {
        return Err(invalid("bad text event"));
    }
    with_doc(id, |doc| doc.post_text(kind as i32, &text))??;
    Ok(Vec::new())
}

/// How long a state check waits for the kernel.
const STATE_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

/// Runs a table command and confirms it took (LOK-02, LOK-08).
pub(super) fn uno(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let (id, name) = (unpack.u64()?, unpack.str()?);
    let values = (0..unpack.u64()?)
        .map(|_| unpack.str())
        .collect::<io::Result<Vec<_>>>()?;
    let values: Vec<&str> = values.iter().map(String::as_str).collect();
    let command = crate::commands::find(&name)?;
    let args = command.args_json(&values)?;
    with_doc(id, |doc| {
        // Timing edits keep earlier effect numbers valid.
        let timing = name == "animation.change" && values.first().is_some_and(|json| retimes(json));
        let before = timing
            .then(|| super::slides::effect_order(doc))
            .transpose()?;
        run_checked(id, doc, command, &values, args.as_deref())?;
        if let Some(before) = before {
            super::revision::retime(id, before, super::slides::effect_order(doc)?);
        }
        io::Result::Ok(())
    })??;
    log::info!("lok-worker: ran {name}");
    Ok(Vec::new())
}

/// Whether an effect change leaves every effect in place.
fn retimes(json: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(json)
        .is_ok_and(|edit| edit.get("move").is_none() && edit.get("remove").is_none())
}

/// Dispatches `command` and applies its check.
fn run_checked(
    id: u64,
    doc: &Document,
    command: &Command,
    values: &[&str],
    args: Option<&str>,
) -> io::Result<()> {
    let refuse = |why: String| Err(io::Error::other(format!("{}: {why}", command.id)));
    for (arg, value) in command.args.iter().zip(values) {
        if matches!(arg, Arg::Font(_)) && !font_listed(doc, value)? {
            return refuse(format!("the kernel lists no font {value}"));
        }
    }
    if command.check == Check::History && matches!(doc.kind(), 1 | 2) {
        return super::history::history(doc, command, args);
    }
    if command.check == Check::Offered
        && !super::history::runs(doc, &[command.uno])?.allows(command.uno)
    {
        return Err(io::Error::other(format!(
            "{}{}: not offered now",
            ipc::NOTHING,
            command.id
        )));
    }
    let history = format!("{}Count", command.uno);
    let before = if command.check == Check::History {
        let count = history_count(doc, &history)?;
        if count == 0 {
            return Err(io::Error::other(format!(
                "{}{}: {history} is 0",
                ipc::NOTHING,
                command.id
            )));
        }
        count
    } else {
        0
    };
    // Writer's font state shows the caret's script only.
    let fonts_before = match command.args.first() {
        Some(Arg::Font(_)) if doc.kind() == 0 => Some(char_fonts(doc)?),
        _ => None,
    };
    let undo_before = undo_entries(doc)?;
    crate::events::clear_result(id);
    doc.post_uno_notify(command.uno, args)?;
    let checked = match command.check {
        Check::Result => match crate::events::take_result(id) {
            Some((_, true)) => Ok(()),
            // Text being edited changes without the kernel's word.
            _ if text_steps(&undo_before, &undo_entries(doc)?) > 0 => Ok(()),
            outcome => refuse(format!("the kernel reported {outcome:?}")),
        },
        Check::History => match history_count(doc, &history)? {
            after if after + 1 == before => Ok(()),
            after => refuse(format!("{history} went {before} to {after}")),
        },
        Check::Undoable | Check::Offered => match new_steps(&undo_before, &undo_entries(doc)?) {
            0 => unmoved(doc, command),
            _ => Ok(()),
        },
        Check::Changed => match new_steps(&undo_before, &undo_entries(doc)?) {
            0 => match crate::events::take_result(id) {
                Some((_, true)) => Err(io::Error::other(format!(
                    "{}{}: no change",
                    ipc::NOTHING,
                    command.id
                ))),
                outcome => refuse(format!(
                    "the undo history did not move; the kernel reported {outcome:?}"
                )),
            },
            _ => Ok(()),
        },
        Check::Listed => {
            let json = doc.command_values(".uno:StyleApply")?;
            let styles = crate::commands::styles(&json, values[1])?;
            if styles.iter().any(|name| name == values[0]) {
                Ok(())
            } else {
                refuse(format!("the style list lacks {}", values[0]))
            }
        }
        Check::Answered => match crate::events::take_result(id) {
            Some((_, true)) => Ok(()),
            Some((_, false)) => Err(io::Error::other(format!(
                "{}{}: nothing done",
                ipc::NOTHING,
                command.id
            ))),
            None => refuse("the kernel reported no completion".into()),
        },
        Check::Finished => match crate::events::take_result(id) {
            Some(_) => Ok(()),
            None => refuse("the kernel reported no completion".into()),
        },
        Check::Cropping => match crate::events::wait_cropping(id, STATE_WAIT) {
            true => Ok(()),
            false => refuse("the image did not enter crop mode".into()),
        },
        Check::Reports => match &fonts_before {
            // As Word: Western set, Asian set or kept.
            Some(Some([_, asian_before])) => match char_fonts(doc)? {
                Some([western, asian])
                    if western == values[0] && (asian == values[0] || asian == *asian_before) =>
                {
                    Ok(())
                }
                fonts => refuse(format!("the fonts are {fonts:?}, not {}", values[0])),
            },
            // Too long to read: the history must move.
            Some(None) => match new_steps(&undo_before, &undo_entries(doc)?) {
                0 => unmoved(doc, command),
                _ => {
                    log::info!("lok-worker: {} past the font lookup limit", command.id);
                    Ok(())
                }
            },
            None if past_lookup(doc, command)? => {
                match new_steps(&undo_before, &undo_entries(doc)?) {
                    // Only spacing answers that the text has it already.
                    0 if command.id != "format.spacing"
                        || !matches!(crate::events::take_result(id), Some((_, true))) =>
                    {
                        unmoved(doc, command)
                    }
                    _ => {
                        log::info!("lok-worker: {} past the lookup limit", command.id);
                        Ok(())
                    }
                }
            }
            None => {
                let want = reported_form(&command.args[0], values[0]);
                match crate::events::wait_state(id, command.uno, &want, STATE_WAIT) {
                    Some(state) if state == want => Ok(()),
                    state => refuse(format!("the kernel reports {state:?}, not {want}")),
                }
            }
        },
    };
    // A value the text already has leaves nothing to save.
    if checked.is_ok()
        && command.check == Check::Reports
        && crate::commands::edits(command.id)
        && new_steps(&undo_before, &undo_entries(doc)?) == 0
        && !modified(doc)?
    {
        return Err(ipc::nothing(&format!("{}: already so", command.id)));
    }
    if checked.is_err() && command.check != Check::History {
        let steps = take_back(doc, &undo_before)?;
        log::warn!("lok-worker: {} failed, {steps} steps undone", command.id);
    }
    checked
}

/// No undo step came; says when nothing needs saving either.
fn unmoved(doc: &Document, command: &Command) -> io::Result<()> {
    let kept = if modified(doc)? { "" } else { ipc::UNTOUCHED };
    Err(io::Error::other(format!(
        "{kept}{}: {}",
        command.id,
        ipc::UNMOVED
    )))
}

/// Whether the document has changes to save, asked now.
fn modified(doc: &Document) -> io::Result<bool> {
    match doc.command_values(crate::commands::MODIFIED_NOW)?.trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(io::Error::other(format!("a bad modified state: {other}"))),
    }
}

/// The kernel's synchronous history depth.
pub(super) fn history_count(doc: &Document, command: &str) -> io::Result<usize> {
    let count = doc.command_values(command)?;
    count
        .trim()
        .parse()
        .map_err(|_| io::Error::other(format!("a bad {command}: {count}")))
}

/// How the kernel spells a value in its state.
fn reported_form(arg: &Arg, value: &str) -> String {
    match arg {
        Arg::Points(_) => value
            .parse::<f64>()
            .map_or_else(|_| value.to_string(), |points| points.to_string()),
        _ => value.to_string(),
    }
}

/// Writer's Western and Asian fonts, unless past its lookup limit.
fn char_fonts(doc: &Document) -> io::Result<Option<[String; 2]>> {
    crate::commands::char_fonts(&doc.command_values(".uno:CharFonts")?)
}

/// Whether `command` formats more text than Writer reads back.
fn past_lookup(doc: &Document, command: &Command) -> io::Result<bool> {
    Ok(doc.kind() == 0 && crate::commands::edits(command.id) && char_fonts(doc)?.is_none())
}

/// Whether the kernel's font list names `family`.
fn font_listed(doc: &Document, family: &str) -> io::Result<bool> {
    let json = doc.command_values(".uno:CharFontName")?;
    Ok(crate::commands::fonts(&json)?
        .iter()
        .any(|name| name == family))
}

/// A kernel list: fonts or styles (LOK-05).
pub(super) fn values(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let (id, command) = (unpack.u64()?, unpack.str()?);
    let base = command.split('?').next().expect("split has a first part");
    if !crate::commands::VALUES.contains(&command.as_str())
        && !crate::commands::QUERIES.contains(&base)
    {
        return Err(invalid(&format!("{command} is not a readable list")));
    }
    let json = with_doc(id, |doc| doc.command_values(&command))??;
    Ok(Pack::new().str(&json).bytes())
}

/// Deletes the shown slide, then reads; no turn between.
pub(super) fn delete_read(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let (id, command) = (unpack.u64()?, unpack.str()?);
    if ![crate::show::SLIDES, crate::show::OBJECTS].contains(&command.as_str()) {
        return Err(invalid(&format!("{command} is not a probe read")));
    }
    let delete = crate::commands::find("slide.delete")?;
    super::revision::changed(id);
    let (json, before, after) = with_doc(id, |doc| {
        run_checked(id, doc, delete, &[], None)?;
        // No page shown reads as size zero.
        let before = doc.size() != (0, 0);
        let json = doc.command_values(&command)?;
        io::Result::Ok((json, before, doc.size() != (0, 0)))
    })??;
    Ok(Pack::new()
        .str(&json)
        .u64(u64::from(before))
        .u64(u64::from(after))
        .bytes())
}

/// Copies the selection; its flavors come back (LOK-06).
pub(super) fn copy(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let id = unpack.u64()?;
    let entries = with_doc(id, |doc| {
        // A picture reads as no selection.
        if doc.selection_type() == 0 && !crate::events::object(id) {
            return Ok(Vec::new());
        }
        doc.post_uno(".uno:Copy", None)?;
        let entries = doc.clipboard(&CLIP_MIMES)?;
        if entries.is_empty() {
            return Err(io::Error::other("the copy produced no flavor"));
        }
        Ok(entries)
    })??
    .into_iter()
    .map(|(mime, mut data)| {
        // LOK's HTML ends in a NUL.
        if mime.starts_with("text/") {
            while data.last() == Some(&0) {
                data.pop();
            }
        }
        (mime, data)
    })
    .collect::<Vec<_>>();
    log::info!("lok-worker: copied {} flavors", entries.len());
    let pack = Pack::new().u64(entries.len() as u64);
    Ok(entries
        .iter()
        .fold(pack, |pack, (mime, data)| pack.str(mime).blob(data))
        .bytes())
}

/// Cuts the selection; cutting nothing is an error.
pub(super) fn cut(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let id = unpack.u64()?;
    with_doc(id, |doc| {
        // Text must go; an object needs an undo step.
        if doc.selection_type() != 0 {
            doc.post_uno(".uno:Cut", None)?;
            if doc.selection_type() != 0 {
                return Err(io::Error::other("the selection survived the cut"));
            }
            return Ok(());
        }
        let before = undo_entries(doc)?;
        doc.post_uno(".uno:Cut", None)?;
        if new_steps(&before, &undo_entries(doc)?) == 0 {
            return Err(io::Error::other("the cut removed nothing"));
        }
        Ok(())
    })??;
    Ok(Vec::new())
}

/// Undo entries, newest first.
#[derive(Clone, Default)]
struct Histories {
    document: Vec<Step>,
    /// Those an open text edit keeps to itself.
    text: Vec<Step>,
    /// Whether that edit was typed in; none without one.
    typed: Option<bool>,
}

/// The document's history and an open text edit's.
fn undo_entries(doc: &Document) -> io::Result<Histories> {
    let edit = doc.command_values(crate::commands::EDIT_STEPS)?;
    Ok(Histories {
        document: crate::history::steps(&doc.command_values(".uno:Undo")?)?,
        text: crate::history::steps(&edit)?,
        typed: crate::history::typed(&edit)?,
    })
}

/// Entries added to either history since `before`.
fn new_steps(before: &Histories, after: &Histories) -> usize {
    added(&before.document, &after.document) + text_steps(before, after)
}

/// Steps the text being edited gained.
fn text_steps(before: &Histories, after: &Histories) -> usize {
    added(&before.text, &after.text)
}

/// The steps a failed command left, all its own.
fn own_steps(before: &Histories, after: &Histories) -> usize {
    // Undo reaches only the text while it is edited.
    if !after.text.is_empty() {
        return text_steps(before, after);
    }
    let document = added(&before.document, &after.document);
    // Ending the edit made what was typed a step.
    match before.typed == Some(true) && after.typed != Some(true) {
        true => document.saturating_sub(1),
        false => document,
    }
}

/// Undoes what a failed command did; returns the steps.
fn take_back(doc: &Document, before: &Histories) -> io::Result<usize> {
    let steps = own_steps(before, &undo_entries(doc)?);
    for _ in 0..steps {
        doc.post_uno(".uno:Undo", None)?;
    }
    Ok(steps)
}

/// Entries added since `before`; a full history drops old ones.
fn added(before: &[Step], after: &[Step]) -> usize {
    let on_top = |new: usize, same: fn(&Step, &Step) -> bool| {
        let kept = &after[new..];
        kept.len() <= before.len() && kept.iter().zip(before).all(|(now, then)| same(now, then))
    };
    // A step's name follows its object's text; its time stays.
    let same_time = |now: &Step, then: &Step| now.1 == then.1;
    let grown = after.len().checked_sub(before.len());
    grown
        .filter(|&new| on_top(new, same_time))
        .or_else(|| (0..after.len()).find(|&new| on_top(new, |now, then| now == then)))
        .or_else(|| (0..after.len()).find(|&new| on_top(new, same_time)))
        .unwrap_or(after.len())
}

/// The payload the engine gets; refuses what it would drop.
fn checked_payload(mime: &str, data: Vec<u8>) -> io::Result<Vec<u8>> {
    if data.is_empty() {
        return Err(invalid("an empty paste"));
    }
    if mime == "image/png" {
        image::load_from_memory_with_format(&data, image::ImageFormat::Png)
            .map_err(|error| invalid(&format!("the png does not decode: {error}")))?;
        return Ok(data);
    }
    let text = std::str::from_utf8(&data).map_err(|_| invalid("the text is not UTF-8"))?;
    if mime == "text/html" {
        return super::pasted::rebuild(text).map(String::into_bytes);
    }
    Ok(data)
}

/// Whether a pasted image ends selected.
fn image_marked(doc: &Document) -> io::Result<bool> {
    // Impress reports only edited text as a selection.
    if doc.kind() != 2 {
        return Ok(doc.selection_type() == 3);
    }
    let read = crate::show::objects(&doc.command_values(crate::show::OBJECTS)?)?;
    Ok(read
        .selection
        .is_some_and(|marked| marked.count == 1 && marked.kind == "image"))
}

/// Pastes one flavor; a failed import is undone and reported.
pub(super) fn paste(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let (id, mime, data) = (unpack.u64()?, unpack.str()?, unpack.blob()?);
    if !CLIP_MIMES.contains(&mime.as_str()) {
        return Err(invalid("unsupported paste flavor"));
    }
    let data = checked_payload(&mime, data)?;
    with_doc(id, |doc| {
        let before = undo_entries(doc)?;
        doc.set_clipboard(&mime, &data)?;
        doc.post_uno(".uno:Paste", Some(PASTE_ARGS))?;
        let steps = new_steps(&before, &undo_entries(doc)?);
        let landed = steps > 0 && (mime != "image/png" || image_marked(doc)?);
        if landed {
            return Ok(());
        }
        let steps = take_back(doc, &before)?;
        log::warn!("lok-worker: paste of {mime} failed, {steps} steps undone");
        Err(io::Error::other(format!("the engine did not paste {mime}")))
    })??;
    log::info!("lok-worker: pasted {mime}, {} bytes", data.len());
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(comment: &str, time: &str) -> (String, String) {
        (comment.into(), time.into())
    }

    #[test]
    fn new_steps_survive_a_full_history() {
        let old = vec![entry("Typing", "1"), entry("Typing", "0")];
        let grown = vec![entry("Paste", "2"), entry("Typing", "1")];
        assert_eq!(added(&old, &grown), 1, "the cap dropped the oldest");
        assert_eq!(added(&old, &old), 0);
        assert_eq!(added(&[], &grown), 2);
        let named = vec![entry("Edit text", "2"), entry("Typing 'Plum'", "1")];
        assert_eq!(added(&old, &named), 1, "the step was renamed");
        let twin = vec![
            entry("Attributes", "1"),
            entry("Typing 'Plum'", "1"),
            entry("Typing", "0"),
        ];
        assert_eq!(added(&old, &twin), 1, "renamed, and one more at once");
        let again = vec![
            entry("Typing", "1"),
            entry("Typing", "1"),
            entry("Typing", "0"),
        ];
        assert_eq!(added(&old, &again), 1, "a twin of the last");
        let history = |document: &[Step], text: &[Step]| Histories {
            document: document.to_vec(),
            text: text.to_vec(),
            typed: Some(true),
        };
        let edited = history(&old, &grown);
        assert_eq!(new_steps(&history(&old, &old), &edited), 1);
        let ended = history(&grown, &[]);
        assert_eq!(new_steps(&edited, &ended), 1, "the edit became a step");
    }

    #[test]
    fn a_failed_command_never_takes_back_what_was_typed() {
        let open = |document: &[Step], text: &[Step], typed: bool| Histories {
            document: document.to_vec(),
            text: text.to_vec(),
            typed: Some(typed),
        };
        let shut = |document: &[Step]| Histories {
            document: document.to_vec(),
            ..Histories::default()
        };
        let old = vec![entry("Insert", "0")];
        let typed = vec![entry("Typing", "1")];
        let kept = vec![entry("Edit text", "2"), entry("Insert", "0")];
        let done = vec![
            entry("Delete", "3"),
            entry("Edit text", "2"),
            entry("Insert", "0"),
        ];
        // The second was undone down to an empty history.
        for editing in [open(&old, &typed, true), open(&old, &[], true)] {
            assert_eq!(own_steps(&editing, &shut(&kept)), 0);
            assert_eq!(own_steps(&editing, &shut(&done)), 1);
            assert_eq!(own_steps(&editing, &shut(&old)), 0);
            assert_eq!(own_steps(&editing, &open(&kept, &[], false)), 0);
        }
        let untouched = open(&old, &[], false);
        assert_eq!(own_steps(&untouched, &shut(&kept)), 1, "nothing was typed");
        let editing = open(&old, &typed, true);
        let more = vec![entry("Attributes", "2"), entry("Typing", "1")];
        assert_eq!(own_steps(&editing, &open(&kept, &more, true)), 1);
        assert_eq!(own_steps(&shut(&old), &shut(&kept)), 1);
        assert_eq!(own_steps(&shut(&kept), &open(&kept, &typed, true)), 1);
    }

    #[test]
    fn html_reaches_the_engine_rebuilt() {
        let bad = r#"<img src="data:image/png;base64,dGhpcyBpcyBub3QgYSBwbmc=">"#;
        assert!(checked_payload("text/html", bad.into()).is_err());
        let plain = checked_payload("text/html", b"<b>a &amp; b</b><!-- x -->".to_vec())
            .expect("plain HTML");
        assert_eq!(plain, b"<b>a &amp; b</b>");
        assert!(checked_payload("text/html", Vec::new()).is_err());
    }
}
