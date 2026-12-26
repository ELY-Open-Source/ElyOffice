//! Effects that stagger or repeat (#273).

use std::collections::BTreeSet;

use super::motion::{deck, effects};
use super::*;
use crate::show::{Cell, Effect, Part};

const TEXT: &str =
    r#"<text:p>One two</text:p><text:p text:id="line" xml:id="line">Three four</text:p>"#;

const STYLES: &str = r#"<style:style style:name="caps" style:family="text"><style:text-properties fo:text-transform="uppercase"/></style:style>
  <style:style style:name="small" style:family="text"><style:text-properties fo:font-variant="small-caps"/></style:style>
  <text:list-style style:name="dots"><text:list-level-style-bullet text:level="1" text:bullet-char="●"><style:list-level-properties text:space-before="0cm" text:min-label-width="1cm"/></text:list-level-style-bullet></text:list-style>
 </office:automatic-styles>"#;

/// A box of two lines, and one effect on `target`.
fn staggered(shape: &str, target: &str, more: &str) -> String {
    let sub = if target == "line" { "text" } else { "whole" };
    let deck = deck(&format!(
        r#"{shape}
 <anim:par presentation:node-type="timing-root"><anim:seq presentation:node-type="main-sequence"><anim:par smil:begin="next"><anim:par smil:begin="0s"><anim:iterate smil:begin="0s" smil:fill="hold" smil:targetElement="{target}" anim:sub-item="{sub}" {more} presentation:node-type="on-click" presentation:preset-class="entrance" presentation:preset-id="ooo-entrance-appear"><anim:set smil:begin="0s" smil:dur="0.5s" smil:fill="hold" smil:attributeName="visibility" smil:to="visible"/></anim:iterate></anim:par></anim:par></anim:seq></anim:par>"#
    ));
    assert!(deck.contains("</office:automatic-styles>"));
    deck.replacen("</office:automatic-styles>", STYLES, 1)
}

fn frame(extra: &str, text: &str) -> String {
    format!(
        r#"<draw:frame draw:style-name="t" draw:id="box" xml:id="box" {extra} svg:width="20cm" svg:height="6cm"><draw:text-box>{text}</draw:text-box></draw:frame>"#
    )
}

/// A deck's one effect and its layer's ink.
fn read(worker: &mut Worker, deck: &str) -> (Effect, (f32, f32, f32, f32)) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let path = dir.path().join("stagger.fodp");
    std::fs::write(&path, deck).expect("writes");
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    let effect = effects(worker, &doc).pop().expect("one effect");
    let layers = doc.slide_layers(worker, 0, (1280, 720)).expect("layers");
    let (w, h) = layers.size;
    let moving = (layers.list.iter())
        .find(|layer| matches!(&layer.part, Part::Moving { hash, .. } if *hash == effect.hash))
        .expect("its own layer");
    let shown: Vec<(usize, usize)> = (moving.pixels.as_chunks::<4>().0.iter().enumerate())
        .filter(|(_, pixel)| pixel[3] != 0)
        .map(|(at, _)| (at % w as usize, at / w as usize))
        .collect();
    let ends = |of: fn(&(usize, usize)) -> usize, size: u32, whole: f32| {
        let (low, high) = (shown.iter().map(of).min(), shown.iter().map(of).max());
        let share = |at: Option<usize>| at.expect("ink") as f32 / size as f32 * whole;
        (share(low), share(high))
    };
    let (x, y) = (ends(|p| p.0, w, 28000.0), ends(|p| p.1, h, 15750.0));
    worker.close_doc(doc).expect("closes");
    (effect, (x.0, y.0, x.1, y.1))
}

fn worker() -> Option<(tempfile::TempDir, Worker)> {
    let install = install()?;
    let dir = tempfile::tempdir().expect("a temp dir");
    let worker = Worker::spawn(&install, &dir.path().join("p")).expect("up");
    Some((dir, worker))
}

const PLACE: &str = r#"svg:x="2cm" svg:y="2cm""#;

/// Letters, words and paragraphs, each where the picture shows it.
#[test]
fn a_staggered_effect_lists_its_units_where_they_lie() {
    let Some((_dir, mut worker)) = worker() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    for (kind, by, target, units) in [
        ("by-letter", 2, "box", 7 + 10),
        ("by-letter", 2, "line", 10),
        ("by-word", 1, "box", 3 + 3),
        ("by-word", 1, "line", 3),
        ("by-paragraph", 0, "box", 2),
    ] {
        let more = format!(r#"anim:iterate-type="{kind}" anim:iterate-interval="0.1s""#);
        let deck = staggered(&frame(PLACE, TEXT), target, &more);
        let (effect, ink) = read(&mut worker, &deck);
        let said = format!("{kind} on {target}: {effect:?}, ink {ink:?}");
        assert_eq!((effect.by, effect.units), (by, units), "{said}");
        assert_eq!(effect.cells.len(), units as usize, "{said}");
        assert_eq!((effect.interval, effect.repeat), (0.1, Some(1.0)), "{said}");
        let rows: BTreeSet<_> = effect.cells.iter().map(|cell| (cell.4, cell.5)).collect();
        let want = if target == "line" { 1..2 } else { 0..2 };
        assert!(rows.into_iter().eq(want.map(|line| (line, 0))), "{said}");
        // Together they cover the ink, and hardly more sideways.
        let right = |cell: &Cell| cell.0 + cell.2;
        let left = effect.cells.iter().map(|cell| cell.0).min().expect("some") as f32;
        let end = effect.cells.iter().map(right).max().expect("some") as f32;
        assert!(
            (left - ink.0).abs() < 150.0 && (end - ink.2).abs() < 150.0,
            "{said}"
        );
        let top = effect.cells.iter().map(|cell| cell.1).min().expect("some") as f32;
        let low = effect
            .cells
            .iter()
            .map(|cell| cell.1 + cell.3)
            .max()
            .expect("some") as f32;
        assert!(top <= ink.1 + 30.0 && low >= ink.3 - 30.0, "{said}");
        // On one line each starts where the one before ends.
        for pair in effect
            .cells
            .windows(2)
            .filter(|pair| pair[0].1 == pair[1].1)
        {
            assert!(
                (right(&pair[0]) - pair[1].0).abs() <= 2,
                "{pair:?} in {said}"
            );
        }
    }
}

/// A line that wraps goes on in the next row.
#[test]
fn a_wrapped_text_has_rows_of_units() {
    let Some((_dir, mut worker)) = worker() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let text = format!("<text:p>{}</text:p>", ["word"; 60].join(" "));
    let more = r#"anim:iterate-type="by-word" anim:iterate-interval="0.1s""#;
    let (effect, _) = read(&mut worker, &staggered(&frame(PLACE, &text), "box", more));
    let rows: BTreeSet<_> = effect.cells.iter().map(|cell| (cell.1, cell.5)).collect();
    let lines = 0..rows.len() as i64;
    assert!(rows.len() > 1, "{effect:?}");
    assert!(rows.iter().map(|row| row.1).eq(lines), "{effect:?}");
    let letters = more.replace("word", "letter");
    let (effect, _) = read(
        &mut worker,
        &staggered(&frame(PLACE, &text), "box", &letters),
    );
    assert_eq!(effect.units, 60 * 4 + 59, "each letter and space once");
    // An overlong word has one unit per row.
    let long = format!("<text:p>{}</text:p>", "word".repeat(60));
    let (effect, _) = read(&mut worker, &staggered(&frame(PLACE, &long), "box", more));
    let rows: BTreeSet<_> = effect.cells.iter().map(|cell| cell.1).collect();
    assert!(rows.len() > 1, "{effect:?}");
    assert_eq!(rows.len(), effect.cells.len(), "{effect:?}");
}

/// What the slideshow counts though it shows little.
#[test]
fn empty_paragraphs_and_like_fields_each_count() {
    let Some((_dir, mut worker)) = worker() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut units = |kind: &str, text: &str| {
        let more = format!(r#"anim:iterate-type="{kind}" anim:iterate-interval="0.1s""#);
        read(&mut worker, &staggered(&frame(PLACE, text), "box", &more)).0
    };
    let gap = units(
        "by-paragraph",
        "<text:p>One</text:p><text:p/><text:p>Two</text:p>",
    );
    assert_eq!((gap.units, gap.cells.len()), (3, 3), "{gap:?}");
    assert_eq!(gap.cells[1], (0, 0, 0, 0, 1, 0), "{gap:?}");
    assert!(gap.cells[2].1 > gap.cells[0].1, "{gap:?}");
    let number = "<text:page-number>1</text:page-number>";
    let twice = format!("<text:p>{number}{number}</text:p>");
    for kind in ["by-letter", "by-word"] {
        let fields = units(kind, &twice);
        assert_eq!((fields.units, fields.cells.len()), (2, 2), "{fields:?}");
        assert!(fields.cells[1].0 > fields.cells[0].0, "{fields:?}");
    }
}

/// Capitals from a format do not end a word.
#[test]
fn a_word_with_changing_capitals_is_one_unit() {
    let Some((_dir, mut worker)) = worker() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    for text in [
        r#"<text:p>ab<text:span text:style-name="caps">cd</text:span> ef</text:p>"#,
        r#"<text:p><text:span text:style-name="small">aBcd</text:span> ef</text:p>"#,
    ] {
        for (kind, units) in [("by-word", 3), ("by-letter", 7)] {
            let more = format!(r#"anim:iterate-type="{kind}" anim:iterate-interval="0.1s""#);
            let (effect, _) = read(&mut worker, &staggered(&frame(PLACE, text), "box", &more));
            assert_eq!(effect.units, units, "{kind} in {text}: {effect:?}");
            assert_eq!(effect.cells.len(), units as usize, "{text}: {effect:?}");
        }
    }
}

/// A bullet comes with its own paragraph, though alone there.
#[test]
fn a_paragraph_takes_its_bullet_along() {
    let Some((_dir, mut worker)) = worker() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let item = |text: &str| format!("<text:list-item><text:p>{text}</text:p></text:list-item>");
    let list = format!(
        r#"<text:list text:style-name="dots">{}{}</text:list>"#,
        item("<text:tab/>"),
        item("Two")
    );
    let more = r#"anim:iterate-type="by-paragraph" anim:iterate-interval="0.1s""#;
    let (effect, ink) = read(&mut worker, &staggered(&frame(PLACE, &list), "box", more));
    assert_eq!(effect.cells.len(), 2, "{effect:?}");
    for (x, _, w, h, ..) in effect.cells.iter() {
        assert!(*w > 0 && *h > 0, "{effect:?}");
        assert!((*x as f32 - ink.0).abs() < 150.0, "{effect:?}, ink {ink:?}");
    }
    assert!(effect.cells[1].1 > effect.cells[0].1, "{effect:?}");
}

/// Without letters it is the paragraphs that count.
#[test]
fn a_shape_without_letters_counts_its_paragraphs() {
    let Some((_dir, mut worker)) = worker() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    for (text, kind, units) in [
        ("", "by-letter", 0),
        ("<text:p/><text:p/><text:p/>", "by-letter", 0),
        ("<text:p/><text:p/><text:p/>", "by-paragraph", 3),
    ] {
        let shape = format!(
            r#"<draw:custom-shape draw:style-name="g" draw:id="box" xml:id="box" svg:x="2cm" svg:y="2cm" svg:width="20cm" svg:height="6cm">{text}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#
        );
        let more = format!(r#"anim:iterate-type="{kind}" anim:iterate-interval="0.1s""#);
        let (effect, _) = read(&mut worker, &staggered(&shape, "box", &more));
        assert_eq!(effect.units, units, "{kind} in {text:?}: {effect:?}");
        assert!(effect.cells.is_empty(), "{kind} in {text:?}: {effect:?}");
    }
}

/// Text that cannot be cut still tells its count.
#[test]
fn a_turned_or_filled_box_moves_as_one() {
    let Some((_dir, mut worker)) = worker() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let more = r#"anim:iterate-type="by-letter" anim:iterate-interval="0.1s""#;
    let turned = r#"draw:transform="rotate (0.5) translate (4cm 10cm)""#;
    let arabic = "<text:p>\u{645}\u{631}\u{62d}\u{628}\u{627}</text:p>";
    let filled = r#"<draw:custom-shape draw:style-name="g" draw:id="box" xml:id="box" svg:x="2cm" svg:y="2cm" svg:width="20cm" svg:height="6cm"><text:p>One two</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#;
    for (shape, units) in [
        (frame(turned, TEXT), 17),
        (frame(PLACE, arabic), 5),
        (filled.to_string(), 7),
    ] {
        let (effect, _) = read(&mut worker, &staggered(&shape, "box", more));
        assert_eq!(effect.units, units, "{shape}: {effect:?}");
        assert!(effect.cells.is_empty(), "{shape}: {effect:?}");
    }
    // One line of it is a picture of letters alone.
    let line = r#"<text:p text:id="line" xml:id="line">One two</text:p>"#;
    let shape = filled.replacen("<text:p>One two</text:p>", line, 1);
    let (effect, _) = read(&mut worker, &staggered(&shape, "line", more));
    assert_eq!((effect.units, effect.cells.len()), (7, 7), "{effect:?}");
}

/// A line with own effects leaves its box's layer.
#[test]
fn a_line_with_its_own_effect_is_a_layer_apart() {
    let Some((dir, mut worker)) = worker() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let more = r#"anim:iterate-type="by-letter" anim:iterate-interval="0.1s""#;
    let away = r#"<anim:par smil:begin="next"><anim:par smil:begin="0s"><anim:par smil:begin="0s" smil:fill="hold" presentation:node-type="on-click" presentation:preset-class="exit" presentation:preset-id="ooo-exit-disappear"><anim:set smil:begin="0s" smil:dur="0.5s" smil:fill="hold" smil:targetElement="line" anim:sub-item="text" smil:attributeName="visibility" smil:to="hidden"/></anim:par></anim:par></anim:par></anim:seq>"#;
    let deck = staggered(&frame(PLACE, TEXT), "box", more).replacen("</anim:seq>", away, 1);
    let path = dir.path().join("apart.fodp");
    std::fs::write(&path, deck).expect("writes");
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    let list = effects(&mut worker, &doc);
    let [whole, line] = &list[..] else {
        panic!("two effects: {list:?}");
    };
    assert_eq!(line.hash, format!("{}_1", whole.hash), "{list:?}");
    assert_eq!(whole.units, 17, "the line's letters too: {whole:?}");
    let layers = (doc.slide_layers(&mut worker, 0, (1280, 720))).expect("layers");
    let moving: Vec<_> = (layers.list.iter())
        .filter_map(|layer| match &layer.part {
            Part::Moving { hash, visible, .. } => Some((hash.clone(), *visible)),
            _ => None,
        })
        .collect();
    // The kernel looks at the line's own effects alone.
    assert_eq!(
        moving,
        [(whole.hash.clone(), false), (line.hash.clone(), true)]
    );
    worker.close_doc(doc).expect("closes");
}

/// An effect tells whether it moves the background alone.
#[test]
fn a_background_effect_says_so() {
    let Some((_dir, mut worker)) = worker() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let whole = staggered(&frame(PLACE, TEXT), "box", "");
    let back = whole.replacen(r#"sub-item="whole""#, r#"sub-item="background""#, 1);
    assert_ne!(whole, back);
    for (deck, want) in [(whole, false), (back, true)] {
        let (effect, _) = read(&mut worker, &deck);
        assert_eq!(effect.background, want, "{effect:?}");
    }
}

/// Lines closer than their letters are tall tell so.
#[test]
fn units_are_as_tall_as_their_ink() {
    let Some((_dir, mut worker)) = worker() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let more = r#"anim:iterate-type="by-letter" anim:iterate-interval="0.1s""#;
    for (height, apart) in [("100%", true), ("50%", false)] {
        let tight = format!(
            r#"<style:style style:name="tight" style:family="paragraph"><style:paragraph-properties fo:line-height="{height}"/></style:style></office:automatic-styles>"#
        );
        let text = r#"<text:p text:style-name="tight">Egg</text:p><text:p text:style-name="tight">Egg</text:p>"#;
        let deck = staggered(&frame(PLACE, text), "box", more);
        let deck = deck.replacen("</office:automatic-styles>", &tight, 1);
        let (effect, ink) = read(&mut worker, &deck);
        let (first, second) = (effect.cells[0], effect.cells[3]);
        let said = format!("{height}: {effect:?}, ink {ink:?}");
        assert_eq!(second.1 >= first.1 + first.3, apart, "{said}");
        assert!((first.1 as f32 - ink.1).abs() < 60.0, "{said}");
        let low = (second.1 + second.3) as f32;
        assert!((low - ink.3).abs() < 60.0, "{said}");
    }
}

#[test]
fn an_effect_says_how_often_it_plays() {
    let Some((_dir, mut worker)) = worker() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    for (count, want) in [("3", Some(3.0)), ("indefinite", None)] {
        let more = format!(r#"smil:repeatCount="{count}""#);
        let (effect, _) = read(&mut worker, &staggered(&frame(PLACE, TEXT), "box", &more));
        assert_eq!(effect.repeat, want, "{effect:?}");
        assert_eq!((effect.interval, effect.units), (0.0, 0), "no stagger");
    }
}
