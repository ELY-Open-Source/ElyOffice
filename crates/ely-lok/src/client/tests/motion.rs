use super::analysis::steps;
use super::show::open_deck;
use super::*;
use crate::show::{self, Transition};

fn transition(worker: &mut Worker, doc: &Doc) -> Transition {
    let read = worker.values(doc, show::TRANSITION).expect("reads");
    show::transition(&read).expect("parses")
}

pub(super) fn effects(worker: &mut Worker, doc: &Doc) -> Vec<show::Effect> {
    let read = worker.values(doc, show::ANIMATIONS).expect("reads");
    show::effects(&read).expect("parses")
}

fn fade() -> Transition {
    Transition {
        preset: "fade-smoothly".into(),
        duration: 1.5,
        auto: true,
        time: 4.0,
    }
}

#[test]
fn transitions_set_read_and_undo_as_one_step() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open_deck();
    assert_eq!(transition(&mut worker, &doc).preset, "");
    let before = steps(&mut worker, &doc);
    let json = show::transition_json(&fade(), false);
    worker
        .run(&doc, "slide.transition", &[&json])
        .expect("sets");
    assert_eq!(transition(&mut worker, &doc), fade());
    assert_eq!(steps(&mut worker, &doc), before + 1);
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    assert_eq!(transition(&mut worker, &doc).preset, "");
    // Every offered preset goes in and reads back.
    for preset in show::TRANSITIONS {
        let one = Transition {
            preset: preset.into(),
            ..fade()
        };
        let json = show::transition_json(&one, false);
        worker
            .run(&doc, "slide.transition", &[&json])
            .expect("sets");
        assert_eq!(transition(&mut worker, &doc).preset, preset);
    }
    let push = Transition {
        preset: "push-left".into(),
        ..fade()
    };
    let json = show::transition_json(&push, true);
    worker
        .run(&doc, "slide.transition", &[&json])
        .expect("sets all");
    doc.show_sheet(&mut worker, 1).expect("the second slide");
    assert_eq!(transition(&mut worker, &doc).preset, "push-left");
    let before = steps(&mut worker, &doc);
    for bad in [
        r#"{"preset":"no-such-thing"}"#,
        r#"{"preset":"dissolve","duration":0}"#,
        r#"{"preset":"dissolve","advance":"later"}"#,
        r#"{"preset":"dissolve","duration":"2"}"#,
        r#"{"preset":"dissolve","all":"yes"}"#,
    ] {
        assert!(
            worker.run(&doc, "slide.transition", &[bad]).is_err(),
            "{bad}"
        );
    }
    assert_eq!(steps(&mut worker, &doc), before);
}

#[test]
fn effects_add_change_move_and_go_as_single_steps() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open_deck();
    worker
        .run(&doc, "draw.shape", &["rectangle", "true"])
        .expect("draws");
    let objects =
        show::objects(&worker.values(&doc, show::OBJECTS).expect("reads")).expect("parses");
    let rect = objects
        .objects
        .iter()
        .position(|o| o.selected)
        .expect("the new shape");
    let add = |worker: &mut Worker, preset: &str| {
        let json = serde_json::json!({ "preset": preset }).to_string();
        worker.run(&doc, "animation.add", &[&json]).expect("adds");
    };
    let before = steps(&mut worker, &doc);
    add(&mut worker, "ooo-entrance-fade-in");
    assert_eq!(steps(&mut worker, &doc), before + 1);
    let list = effects(&mut worker, &doc);
    assert_eq!(list.len(), 1);
    let first = &list[0];
    assert_eq!(
        (
            first.preset.as_str(),
            first.class.as_str(),
            first.target,
            first.start.as_str()
        ),
        ("ooo-entrance-fade-in", "entrance", Some(rect), "click")
    );
    assert!(!first.hash.is_empty());
    add(&mut worker, "ooo-entrance-fly-in");
    let change = r#"{"index":1,"start":"after","duration":1.25,"delay":0.5}"#;
    let before = steps(&mut worker, &doc);
    let now = worker.now(&doc).expect("the state");
    worker
        .run(&now, "animation.change", &[change])
        .expect("changes");
    assert_eq!(steps(&mut worker, &doc), before + 1);
    let second = effects(&mut worker, &doc)[1].clone();
    assert_eq!(
        (second.start.as_str(), second.duration, second.delay),
        ("after", 1.25, 0.5)
    );
    let now = worker.now(&doc).expect("the state");
    worker
        .run(&now, "animation.change", &[r#"{"index":1,"move":-1}"#])
        .expect("moves");
    let order: Vec<String> = effects(&mut worker, &doc)
        .into_iter()
        .map(|e| e.preset)
        .collect();
    assert_eq!(order, ["ooo-entrance-fly-in", "ooo-entrance-fade-in"]);
    let now = worker.now(&doc).expect("the state");
    worker
        .run(&now, "animation.change", &[r#"{"index":0,"remove":true}"#])
        .expect("removes");
    assert_eq!(effects(&mut worker, &doc).len(), 1);
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    assert_eq!(
        effects(&mut worker, &doc).len(),
        2,
        "the removal comes back"
    );
    // Every offered effect goes in.
    for preset in show::EFFECTS {
        add(&mut worker, preset);
        assert_eq!(
            effects(&mut worker, &doc).last().expect("one").preset,
            preset
        );
    }
    let before = steps(&mut worker, &doc);
    for (id, bad) in [
        ("animation.add", r#"{"preset":"no-such-effect"}"#),
        (
            "animation.add",
            r#"{"preset":"ooo-entrance-fade-in","duration":0}"#,
        ),
        ("animation.change", r#"{"index":99,"duration":1}"#),
        ("animation.change", r#"{"index":0,"start":"later"}"#),
        ("animation.change", r#"{"index":0,"move":-1}"#),
        ("animation.change", r#"{"index":0,"remove":"yes"}"#),
    ] {
        let now = worker.now(&doc).expect("the state");
        assert!(worker.run(&now, id, &[bad]).is_err(), "{bad}");
    }
    assert_eq!(steps(&mut worker, &doc), before);
}

#[test]
fn an_animated_object_is_its_own_layer_under_its_effect_hash() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open_deck();
    worker
        .run(&doc, "draw.shape", &["rectangle", "true"])
        .expect("draws");
    let json = serde_json::json!({ "preset": "ooo-entrance-fade-in" }).to_string();
    worker.run(&doc, "animation.add", &[&json]).expect("adds");
    let hash = effects(&mut worker, &doc)[0].hash.clone();
    let layers = doc
        .slide_layers(&mut worker, 0, (480, 270))
        .expect("layers");
    assert_eq!(layers.size, (480, 270));
    let moving: Vec<(&str, bool, i64)> = (layers.list.iter())
        .filter_map(|layer| match &layer.part {
            show::Part::Moving {
                hash,
                visible,
                bounds,
                ..
            } => Some((hash.as_str(), *visible, bounds.2)),
            _ => None,
        })
        .collect();
    assert_eq!(moving.len(), 1);
    assert_eq!(
        (moving[0].0, moving[0].1),
        (hash.as_str(), false),
        "an entrance starts hidden"
    );
    assert!(moving[0].2 > 0, "it has a width");
    let still = layers
        .list
        .iter()
        .filter(|l| l.part == show::Part::Still)
        .count();
    assert!(still >= 2, "background and the rest");
    let bytes = 480 * 270 * 4;
    assert!(layers.list.iter().all(|l| l.pixels.len() == bytes));
}

#[test]
fn layers_larger_than_one_frame_arrive_one_by_one() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open_deck();
    worker
        .run(&doc, "draw.shape", &["rectangle", "true"])
        .expect("draws");
    let json = serde_json::json!({ "preset": "ooo-entrance-fade-in" }).to_string();
    worker.run(&doc, "animation.add", &[&json]).expect("adds");
    // Three layers at this size pass one 64 MB frame.
    let layers = doc
        .slide_layers(&mut worker, 0, (5000, 2812))
        .expect("layers");
    let (w, h) = layers.size;
    let bytes = w as usize * h as usize * 4;
    assert!(
        layers.list.len() * bytes > crate::ipc::MAX_FRAME,
        "{} layers of {bytes}",
        layers.list.len()
    );
    assert!(
        layers.list.iter().all(|layer| layer.pixels.len() == bytes),
        "every layer arrives whole"
    );
}

#[test]
fn a_layer_larger_than_one_frame_arrives_in_pieces() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open_deck();
    worker
        .run(&doc, "slide.size", &["10000", "120000", "true"])
        .expect("a tall slide");
    worker
        .run(&doc, "draw.shape", &["rectangle", "true"])
        .expect("draws");
    let layers = doc
        .slide_layers(&mut worker, 0, (1280, 15360))
        .expect("layers");
    let (w, h) = layers.size;
    let bytes = w as usize * h as usize * 4;
    assert!(bytes > crate::ipc::MAX_FRAME, "one layer of {bytes} bytes");
    assert!(
        layers.list.iter().all(|layer| layer.pixels.len() == bytes),
        "every layer arrives whole"
    );
    // The rectangle lands where the kernel put it.
    let objects =
        show::objects(&worker.values(&doc, show::OBJECTS).expect("reads")).expect("parses");
    let shape = objects
        .objects
        .iter()
        .find(|o| o.selected)
        .expect("the new rectangle");
    let want = ((shape.rect.1 + shape.rect.3 / 2) as f64 / 120000.0 * f64::from(h)) as usize;
    let row = |layer: &show::Layer, y: usize| {
        layer.pixels[y * w as usize * 4..(y + 1) * w as usize * 4]
            .chunks(4)
            .any(|px| px[3] != 0)
    };
    let inked = |layer: &show::Layer| {
        (0..h as usize)
            .filter(|y| row(layer, *y))
            .collect::<Vec<_>>()
    };
    assert!(
        want > 16 * 1024 * 1024 / (w as usize * 4),
        "the shape lies past the first piece"
    );
    let around = want - 20..want + 20;
    let found = layers
        .list
        .iter()
        .map(inked)
        .any(|rows| around.clone().all(|y| rows.contains(&y)) && rows.len() < h as usize);
    assert!(found, "no layer inks rows {around:?}");
}

#[test]
fn closing_a_deck_drops_its_waiting_layers() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open_deck();
    let id = worker.doc_id(&doc).expect("the id");
    let ask = crate::ipc::Pack::new()
        .u64(id)
        .u64(0)
        .u64(1920)
        .u64(1080)
        .bytes();
    worker
        .request(crate::ipc::tag::SLIDE_LAYERS, &ask)
        .expect("layers wait");
    worker.close_doc(doc).expect("closes");
    let late = crate::ipc::Pack::new().u64(id).u64(0).u64(0).bytes();
    assert!(
        worker.request(crate::ipc::tag::SLIDE_LAYER, &late).is_err(),
        "no layer outlives its deck"
    );
}

/// #254: a 22% blurred shadow, not a grey box.
#[test]
fn a_soft_transparent_shadow_stays_soft_in_slide_layers() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install().expect("LOK"), &dir.path().join("p")).expect("up");
    let path = dir.path().join("shadow.pptx");
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/show/shadow.pptx");
    std::fs::copy(fixture, &path).expect("copies");
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    let w = 1280;
    let layers = doc
        .slide_layers(&mut worker, 0, (1280, 720))
        .expect("layers");
    // The shapes' layer: both rectangles, nothing at the slide's corner.
    let alpha = |layer: &show::Layer, x: usize, y: usize| layer.pixels[(y * w + x) * 4 + 3];
    let layer = (layers.list.iter())
        .find(|l| alpha(l, 360, 240) == 255 && alpha(l, 920, 240) == 255 && alpha(l, 5, 5) == 0)
        .expect("the shapes' layer");
    let a = |x: usize, y: usize| alpha(layer, x, y);
    // The shadow's buffer spans about x 185..530, y 144..343.
    assert_eq!(a(188, 147), 0, "the buffer's corner, far from the shadow");
    assert_eq!(a(527, 340), 0, "the other corner");
    let below: Vec<u8> = (321..346).map(|y| a(360, y)).collect();
    assert!(below.iter().all(|&v| v <= 59), "at most 22%: {below:?}");
    assert!(below.iter().any(|&v| v > 0), "some shadow: {below:?}");
    assert!(
        below.windows(2).all(|pair| pair[1] <= pair[0]) && below[2] > below[12],
        "fading away from the shape: {below:?}"
    );
    assert_eq!(a(920, 330), 0, "no shadow under the plain rectangle");
}

const GLASS: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.presentation">
 <office:automatic-styles>
 <style:page-layout style:name="PM"><style:page-layout-properties fo:page-width="28cm" fo:page-height="15.75cm"/></style:page-layout>
 <style:style style:name="g" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="solid" draw:fill-color="#dde9e8" draw:opacity="56%"/></style:style>
 <style:style style:name="t" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="none"/></style:style>
 </office:automatic-styles>
 <office:master-styles><style:master-page style:name="M" style:page-layout-name="PM"/></office:master-styles>
 <office:body><office:presentation><draw:page draw:name="p1" draw:master-page-name="M">
 <draw:rect draw:style-name="g" svg:x="16cm" svg:y="9cm" svg:width="7cm" svg:height="3cm"/>
 </draw:page></office:presentation></office:body>
</office:document>"##;

/// #273: a see-through shape keeps its color and place.
#[test]
fn a_moving_layer_has_its_own_color_and_lies_in_its_bounds() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("p")).expect("up");
    let path = dir.path().join("glass.fodp");
    std::fs::write(&path, GLASS).expect("writes");
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    let seen = worker.now(&doc).expect("the state");
    worker
        .run(&seen, "object.select", &["0", "false"])
        .expect("picks it");
    let json = serde_json::json!({ "preset": "ooo-entrance-zoom" }).to_string();
    worker.run(&doc, "animation.add", &[&json]).expect("adds");
    let (w, h) = (1280usize, 720usize);
    let layers = doc
        .slide_layers(&mut worker, 0, (w as u32, h as u32))
        .expect("layers");
    let (pixels, bounds) = (layers.list.iter())
        .find_map(|layer| match &layer.part {
            show::Part::Moving { bounds, .. } => Some((&layer.pixels, *bounds)),
            show::Part::Still => None,
        })
        .expect("its own layer");
    // Its middle, on a slide 28 by 15.75 cm.
    let middle = (
        (bounds.0 + bounds.2 / 2) as f64 / 28000.0,
        (bounds.1 + bounds.3 / 2) as f64 / 15750.0,
    );
    let off = (middle.0 - 19.5 / 28.0, middle.1 - 10.5 / 15.75);
    assert!(off.0.abs() < 0.002 && off.1.abs() < 0.002, "{bounds:?}");
    let at = ((middle.1 * h as f64) as usize * w + (middle.0 * w as f64) as usize) * 4;
    let pixel = &pixels[at..at + 4];
    // Blue, green, red, then alpha; not darkened by it.
    for (got, want) in pixel.iter().zip([0xe8u8, 0xe9, 0xdd, 143]) {
        assert!(got.abs_diff(want) <= 3, "{pixel:?}");
    }
}

/// Three lines: one flies in, their box wipes out.
fn lines() -> String {
    let effect = |start: &str, class: &str, id: &str, way: &str, target: &str| {
        format!(
            r#"<anim:par smil:begin="{start}"><anim:par smil:begin="0s"><anim:par smil:begin="0s" smil:fill="hold" presentation:node-type="on-click" presentation:preset-class="{class}" presentation:preset-id="{id}" presentation:preset-sub-type="{way}"><anim:set smil:begin="0s" smil:dur="0.5s" smil:fill="hold" smil:targetElement="{target}" anim:sub-item="{sub}" smil:attributeName="visibility" smil:to="{to}"/></anim:par></anim:par></anim:par>"#,
            sub = if target == "line" { "text" } else { "whole" },
            to = if class == "exit" { "hidden" } else { "visible" },
        )
    };
    let effects = [
        effect(
            "next",
            "entrance",
            "ooo-entrance-fly-in",
            "from-top",
            "line",
        ),
        effect("next", "exit", "ooo-exit-wipe", "from-left", "box"),
    ];
    let page = format!(
        r#"<draw:frame draw:style-name="t" draw:id="box" xml:id="box" svg:x="2cm" svg:y="2cm" svg:width="20cm" svg:height="12cm"><draw:text-box><text:p>One</text:p><text:p text:id="line" xml:id="line">Two</text:p><text:p>Three</text:p></draw:text-box></draw:frame>
 <anim:par presentation:node-type="timing-root"><anim:seq presentation:node-type="main-sequence">{}</anim:seq></anim:par>"#,
        effects.concat()
    );
    deck(&page)
}

/// One slide, 28 by 15.75 cm, that holds `page`.
pub(super) fn deck(page: &str) -> String {
    let spaces = r#"<office:document xmlns:anim="urn:oasis:names:tc:opendocument:xmlns:animation:1.0" xmlns:smil="urn:oasis:names:tc:opendocument:xmlns:smil-compatible:1.0" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" "#;
    let start = GLASS.find(" <draw:rect").expect("the shape");
    let end = GLASS.find(" </draw:page>").expect("the page");
    let deck = format!("{}{page}\n{}", &GLASS[..start], &GLASS[end..]);
    deck.replacen("<office:document ", spaces, 1)
}

/// #273: directions come along, a line has its place.
#[test]
fn an_effect_tells_its_direction_and_a_line_its_own_place() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("p")).expect("up");
    let path = dir.path().join("lines.fodp");
    std::fs::write(&path, lines()).expect("writes");
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    let ways: Vec<_> = (effects(&mut worker, &doc).into_iter())
        .map(|effect| (effect.preset, effect.direction))
        .collect();
    let want = [
        ("ooo-entrance-fly-in", "from-top"),
        ("ooo-exit-wipe", "from-left"),
    ];
    assert_eq!(ways, want.map(|(a, b)| (a.to_string(), b.to_string())));
    let layers = doc
        .slide_layers(&mut worker, 0, (1280, 720))
        .expect("layers");
    let lines: Vec<_> = (layers.list.iter())
        .filter_map(|layer| match layer.part {
            show::Part::Moving { ink: Some(ink), .. } => Some(ink),
            _ => None,
        })
        .collect();
    assert_eq!(lines.len(), 1, "one line is its own layer");
    let (x, y, w, h) = lines[0];
    // The box spans most of the slide.
    assert!(x > 0.06 && w > 0.0 && w < 0.3, "{:?}", lines[0]);
    assert!(y > 0.14 && h > 0.0 && h < 0.2, "{:?}", lines[0]);
    // One added here says where it comes from too.
    let seen = worker.now(&doc).expect("the state");
    worker
        .run(&seen, "object.select", &["0", "false"])
        .expect("picks the box");
    for preset in ["ooo-entrance-fly-in", "ooo-entrance-wipe"] {
        let json = serde_json::json!({ "preset": preset }).to_string();
        worker.run(&doc, "animation.add", &[&json]).expect("adds");
        let way = effects(&mut worker, &doc).pop().expect("one").direction;
        assert!(way.starts_with("from-"), "{preset}: {way:?}");
    }
}
