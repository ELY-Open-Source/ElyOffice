use super::input::{open, saved};
use super::*;

mod home;
mod mixed;
mod sentence;
mod sides;

/// How long a command may take to report.
const SETTLE: std::time::Duration = std::time::Duration::from_secs(3);

#[test]
fn text_and_paragraph_formatting_land_in_the_file() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    worker
        .run(&doc, "edit.select_all", &[])
        .expect("select all");
    for (id, values) in [
        ("format.superscript", vec![]),
        ("format.color", vec!["16711680"]),
        ("format.highlight", vec!["65280"]),
        ("paragraph.center", vec![]),
        ("paragraph.spacing_15", vec![]),
        ("paragraph.indent", vec![]),
        ("list.numbering", vec![]),
    ] {
        worker
            .run(&doc, id, &values)
            .unwrap_or_else(|error| panic!("{id}: {error}"));
    }
    let text = saved(&dir, &mut worker, &doc, "out.fodt");
    for mark in [
        "style:text-position=\"super",
        "fo:color=\"#ff0000\"",
        "fo:background-color=\"#00ff00\"",
        "fo:text-align=\"center\"",
        "fo:line-height=\"150%\"",
        "<text:list",
    ] {
        assert!(text.contains(mark), "{mark} lands");
    }
}

#[test]
fn tab_stops_add_and_remove_through_the_ruler() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    let base = poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    let state = worker.now(&doc).expect("the state");
    worker
        .run(&state, "paragraph.tab", &["1134"])
        .expect("add a 2 cm stop");
    let added = poll_until(&mut worker, &doc, &base, HANG, |seen| seen.tabs.len() == 1);
    assert_eq!(added.tabs.len(), 1, "the ruler shows one stop");
    assert!(
        (added.tabs[0].position - 2000).abs() < 10,
        "2 cm in 1/100 mm: {:?}",
        added.tabs
    );
    assert_eq!(added.tabs[0].align, crate::TabAlign::Left);
    let state = worker.now(&doc).expect("the state");
    // The removal names where the ruler showed it.
    worker
        .run(
            &state,
            "paragraph.untab",
            &["0", &added.tabs[0].position.to_string()],
        )
        .expect("remove it");
    let removed = poll_until(&mut worker, &doc, &added, HANG, |seen| seen.tabs.is_empty());
    assert!(removed.tabs.is_empty(), "the stop is gone");
}

#[test]
fn styles_are_created_and_updated_from_the_selection() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "format.bold", &[]).expect("bold");
    worker
        .run(&doc, "style.new", &["Ely Notes", "2"])
        .expect("a paragraph style");
    let styles = worker
        .values(&doc, ".uno:StyleApply")
        .expect("the style list");
    assert!(
        styles.contains("\"Ely Notes\""),
        "the kernel lists the new style"
    );
    worker.run(&doc, "format.italic", &[]).expect("italic");
    worker
        .run(&doc, "style.update", &["Ely Notes", "2"])
        .expect("the style updates");
    worker
        .run(&doc, "style.new", &["Ely Mark", "1"])
        .expect("a character style");
    assert!(
        worker.run(&doc, "style.new", &["", "2"]).is_err(),
        "a style needs a name"
    );
    let text = saved(&dir, &mut worker, &doc, "out.fodt");
    assert!(
        text.contains("style:display-name=\"Ely Notes\"")
            || text.contains("style:name=\"Ely Notes\"")
    );
    assert!(text.contains("Ely Mark"), "the character style lands");
}

#[test]
fn the_remaining_rows_reach_the_kernel() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    worker
        .run(&doc, "edit.select_all", &[])
        .expect("select all");
    for id in [
        "format.subscript",
        "paragraph.right",
        "paragraph.justify",
        "paragraph.left",
        "paragraph.indent",
        "paragraph.outdent",
        "paragraph.spacing_2",
        "paragraph.spacing_1",
        "list.bullets",
        "list.deeper",
        "list.higher",
    ] {
        worker
            .run(&doc, id, &[])
            .unwrap_or_else(|error| panic!("{id}: {error}"));
    }
}

#[test]
fn list_levels_go_deeper_and_back() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "list.numbering", &[]).expect("numbering");
    worker
        .run(&doc, "list.deeper", &[])
        .expect("one level deeper");
    let deeper = saved(&dir, &mut worker, &doc, "deeper.fodt");
    assert_eq!(
        deeper.matches("<text:list-item").count(),
        2,
        "level 2 nests"
    );
    worker.run(&doc, "list.higher", &[]).expect("back up");
    let higher = saved(&dir, &mut worker, &doc, "higher.fodt");
    assert_eq!(
        higher.matches("<text:list-item").count(),
        1,
        "level 1 again"
    );
}

#[test]
fn spacing_above_and_below_set_apart() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    worker
        .run(&doc, "paragraph.spacing", &["0", "212"])
        .expect("6 pt below");
    let below = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        state(seen, ".uno:ULSpacing") == Some("0,212")
    });
    worker
        .run(&doc, "paragraph.spacing", &["423", "212"])
        .expect("12 pt above");
    poll_until(&mut worker, &doc, &below, HANG, |seen| {
        state(seen, ".uno:ULSpacing") == Some("423,212")
    });
    let text = saved(&dir, &mut worker, &doc, "spacing.fodt");
    assert!(
        text.contains("fo:margin-top=\"0.1665in\" fo:margin-bottom=\"0.0835in\""),
        "above changed, below kept"
    );
}

#[test]
fn the_character_style_is_reported() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    worker
        .run(&doc, "edit.select_all", &[])
        .expect("select all");
    worker
        .run(&doc, "format.style", &["Emphasis", "CharacterStyles"])
        .expect("emphasis");
    let seen = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        state(seen, ".uno:CharStyle") == Some("Emphasis")
    });
    assert_eq!(state(&seen, ".uno:CharStyle"), Some("Emphasis"));
}

/// The latest value of `uno` in a batch.
fn state<'a>(seen: &'a Events, uno: &str) -> Option<&'a str> {
    seen.states
        .iter()
        .rev()
        .find(|(name, _)| name == uno)
        .map(|(_, value)| value.as_str())
}

#[test]
fn mixed_selections_report_dont_care() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    for key in "One".chars() {
        worker.post_key(&doc, key as u32, 0).expect("a key");
    }
    worker
        .run(&doc, "format.style", &["Heading 1", "ParagraphStyles"])
        .expect("a heading");
    worker.post_key(&doc, 0, 1029).expect("end");
    worker.post_key(&doc, 13, 1280).expect("enter");
    for key in "Two".chars() {
        worker.post_key(&doc, key as u32, 0).expect("a key");
    }
    worker
        .post_key(&doc, 0, 1028 | 0x1000)
        .expect("select the word");
    worker
        .run(&doc, "format.style", &["Emphasis", "CharacterStyles"])
        .expect("emphasis");
    worker
        .run(&doc, "edit.select_all", &[])
        .expect("select all");
    let names = [
        ".uno:Italic",
        ".uno:CharStyle",
        ".uno:StyleApply",
        ".uno:ULSpacing",
    ];
    let seen = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        names
            .iter()
            .all(|name| state(seen, name) == Some(crate::MIXED))
    });
    for name in names {
        assert_eq!(state(&seen, name), Some(crate::MIXED), "{name} is mixed");
    }
}

#[test]
fn character_styles_mix_their_attributes() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    for key in "Alpha Beta".chars() {
        worker.post_key(&doc, key as u32, 0).expect("a key");
    }
    worker.post_key(&doc, 0, 1028).expect("home");
    for _ in 0..5 {
        worker.post_key(&doc, 0, 1027 | 0x1000).expect("select");
    }
    worker
        .run(&doc, "format.style", &["Source Text", "CharacterStyles"])
        .expect("a monospace style");
    worker.post_key(&doc, 0, 1029).expect("end");
    for _ in 0..4 {
        worker.post_key(&doc, 0, 1026 | 0x1000).expect("select");
    }
    worker
        .run(
            &doc,
            "format.style",
            &["Strong Emphasis", "CharacterStyles"],
        )
        .expect("a bold style");
    worker
        .run(&doc, "edit.select_all", &[])
        .expect("select all");
    let names = [".uno:CharFontName", ".uno:Bold", ".uno:CharStyle"];
    let seen = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        names
            .iter()
            .all(|name| state(seen, name) == Some(crate::MIXED))
    });
    for name in names {
        assert_eq!(state(&seen, name), Some(crate::MIXED), "{name} is mixed");
    }
}

#[test]
fn small_caps_and_spacing_report_their_states() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    for key in "Alpha Beta".chars() {
        worker.post_key(&doc, key as u32, 0).expect("a key");
    }
    worker.post_key(&doc, 0, 1028).expect("home");
    for _ in 0..5 {
        worker.post_key(&doc, 0, 1027 | 0x1000).expect("select");
    }
    let caps = ".uno:SmallCaps";
    let start = Events::default();
    let seen = poll_until(&mut worker, &doc, &start, HANG, |seen| {
        state(seen, caps) == Some("false") && state(seen, ".uno:Spacing") == Some("0")
    });
    assert_eq!(state(&seen, caps), Some("false"));
    assert_eq!(state(&seen, ".uno:Spacing"), Some("0"));
    for (id, want) in [
        ("format.small_caps", "true"),
        ("edit.select_all", crate::MIXED),
    ] {
        worker.run(&doc, id, &[]).expect("the command runs");
        let seen = poll_until(&mut worker, &doc, &start, HANG, |seen| {
            state(seen, caps) == Some(want)
        });
        assert_eq!(state(&seen, caps), Some(want), "{id}");
    }
}

/// A paragraph default with Chinese as its Asian language.
const ZH: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:styles><style:default-style style:family="paragraph"><style:text-properties fo:language="en" fo:country="US" style:language-asian="zh" style:country-asian="CN"/></style:default-style></office:styles>
 <office:body><office:text><text:p/></office:text></office:body>
</office:document>"#;

/// The automatic style named `name` in `xml`.
fn style_of<'a>(xml: &'a str, name: &str) -> &'a str {
    let start = xml
        .find(&format!("<style:style style:name=\"{name}\""))
        .expect("the style");
    let end = start + xml[start..].find("</style:style>").expect("its end");
    &xml[start..end]
}

/// Bare-cursor size sets every script (#62).
#[test]
fn a_size_on_an_empty_line_sets_every_script() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(ZH);
    click(&mut worker, &doc, 150, 150);
    worker
        .run(&doc, "format.size", &["14"])
        .expect("the size takes on the empty line");
    worker
        .post_text(&doc, false, "中文")
        .expect("the text posts");
    worker.post_text(&doc, true, "").expect("the commit posts");
    let xml = saved(&dir, &mut worker, &doc, "out.fodt");
    let at = xml.find("中文</text:p>").expect("the typed text");
    let tag = "<text:p text:style-name=\"";
    let open = xml[..at].rfind(tag).expect("its paragraph") + tag.len();
    let name = &xml[open..open + xml[open..].find('"').expect("the name")];
    let style = style_of(&xml, name);
    assert!(style.contains("fo:font-size=\"14pt\""), "Western: {style}");
    assert!(
        style.contains("style:font-size-asian=\"14pt\""),
        "Asian: {style}"
    );
}

/// Two looks, `pairs` times; `kind` says how.
fn two_looks(kind: &str, pairs: usize) -> String {
    let look = |name: &str, family: &str, font: &str, size: &str, ink: &str, back: &str| {
        format!(
            r#"<style:style style:name="{name}" style:family="{family}"><style:text-properties style:font-name="{font}" fo:font-size="{size}" fo:color="{ink}" fo:background-color="{back}"/></style:style>"#
        )
    };
    let (styles, automatic, span) = match kind {
        "styles" => (
            look("ElyA", "text", "Serif", "12pt", "#ff0000", "#ffff00")
                + &look("ElyB", "text", "Mono", "18pt", "#0000ff", "#00ff00"),
            String::new(),
            ["ElyA", "ElyB"],
        ),
        _ => (
            String::new(),
            look("T1", "text", "Serif", "12pt", "#ff0000", "#ffff00")
                + &look("T2", "text", "Mono", "18pt", "#0000ff", "#00ff00"),
            ["T1", "T2"],
        ),
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:font-face-decls><style:font-face style:name="Serif" svg:font-family="&apos;Liberation Serif&apos;"/><style:font-face style:name="Mono" svg:font-family="&apos;Liberation Mono&apos;"/></office:font-face-decls>
 <office:styles>{styles}</office:styles>
 <office:automatic-styles>{automatic}</office:automatic-styles>
 <office:body><office:text><text:p>{}</text:p></office:text></office:body>
</office:document>"#,
        format!(r#"<text:span text:style-name="{}">Alpha</text:span> <text:span text:style-name="{}">Beta</text:span>"#, span[0], span[1]).repeat(pairs)
    )
}

#[test]
fn mixed_colors_and_highlights_report_dont_care() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    for kind in ["styles", "direct"] {
        let (_dir, mut worker, doc) = open(&two_looks(kind, 1));
        worker
            .run(&doc, "edit.select_all", &[])
            .expect("select all");
        let names = [".uno:FontColor", ".uno:CharBackColor", ".uno:FontHeight"];
        let seen = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
            names
                .iter()
                .all(|name| state(seen, name) == Some(crate::MIXED))
        });
        for name in names {
            assert_eq!(
                state(&seen, name),
                Some(crate::MIXED),
                "{kind}: {name} is mixed"
            );
        }
    }
}

#[test]
fn one_size_and_font_go_over_two_character_styles() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    for (id, value, mark) in [
        ("format.size", "14", "fo:font-size=\"14pt\""),
        ("format.font", "Liberation Sans", "Liberation Sans"),
    ] {
        let (dir, mut worker, doc) = open(&two_looks("styles", 1));
        worker
            .run(&doc, "edit.select_all", &[])
            .expect("select all");
        worker
            .run(&doc, id, &[value])
            .unwrap_or_else(|error| panic!("{id}: {error}"));
        let text = saved(&dir, &mut worker, &doc, "out.fodt");
        assert!(text.contains(mark), "{id} {value} is not in the file");
    }
}

#[test]
fn a_long_paragraph_of_styles_answers_its_state_at_once() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(&two_looks("styles", 8000));
    worker
        .run(&doc, "edit.select_all", &[])
        .expect("select all");
    let asked = ".uno:CommandStates?commands=.uno:FontHeight";
    worker.values(&doc, asked).expect("the state");
    // Load delays an ask; a scan slows every one.
    let until = std::time::Instant::now() + HANG;
    let mut best = HANG;
    while std::time::Instant::now() < until {
        let started = std::time::Instant::now();
        worker.values(&doc, asked).expect("the state");
        best = best.min(started.elapsed());
        // A scan per style and attribute took 400 ms.
        if best < std::time::Duration::from_millis(50) {
            return;
        }
    }
    panic!("16000 styled runs never took less than {best:?}");
}

/// #251: the format panel's states come with the load.
#[test]
fn a_loaded_document_reports_its_format_at_once() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, worker, doc) = open(EMPTY_SPAN);
    // Writer's idle update waits 300 ms; this asks sooner.
    let seen = worker.poll_events(&doc, 0, 100).expect("the poll returns");
    for uno in [
        ".uno:CharFontName",
        ".uno:FontHeight",
        ".uno:StyleApply",
        ".uno:AttributePageSize",
    ] {
        assert!(state(&seen, uno).is_some(), "{uno} waits for idle");
    }
}

/// Two styles under one direct look, and an empty span.
const EMPTY_SPAN: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:styles><style:style style:name="A" style:family="text"><style:text-properties fo:font-size="12pt" fo:color="#ff0000"/></style:style><style:style style:name="B" style:family="text"><style:text-properties fo:font-size="18pt" fo:color="#0000ff"/></style:style></office:styles>
 <office:automatic-styles><style:style style:name="X" style:family="text"><style:text-properties fo:font-size="14pt" fo:color="#00aa00"/></style:style><style:style style:name="Z" style:family="text"><style:text-properties fo:font-size="16pt"/></style:style></office:automatic-styles>
 <office:body><office:text><text:p><text:span text:style-name="A"><text:span text:style-name="X">Alpha<text:span text:style-name="Z"></text:span></text:span></text:span><text:span text:style-name="B"><text:span text:style-name="X">Beta</text:span></text:span></text:p></office:text></office:body>
</office:document>"##;

#[test]
fn an_empty_span_hides_no_direct_formatting() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(EMPTY_SPAN);
    worker
        .run(&doc, "edit.select_all", &[])
        .expect("select all");
    let seen = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        state(seen, ".uno:FontHeight") == Some("14") && state(seen, ".uno:FontColor").is_some()
    });
    assert_eq!(
        state(&seen, ".uno:FontHeight"),
        Some("14"),
        "one height covers both styles"
    );
    assert_ne!(
        state(&seen, ".uno:FontColor"),
        Some(crate::MIXED),
        "one color covers both styles"
    );
}

#[test]
fn a_text_box_and_a_shape_land_in_the_page() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    worker
        .run(&doc, "draw.shape", &["rectangle", "true"])
        .expect("a shape");
    worker
        .run(&doc, "draw.text_box", &["true"])
        .expect("a text box");
    let text = saved(&dir, &mut worker, &doc, "shapes.fodt");
    assert!(
        text.contains("draw:type=\"rectangle\""),
        "the rectangle lands"
    );
    assert!(text.contains("draw:text-box"), "the text box lands");
}

#[test]
fn a_watermark_is_added_and_removed() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    // Red, not the kernel's default silver.
    let rest = ["Liberation Sans", "45", "50", "16711680"];
    worker
        .run(
            &doc,
            "page.watermark",
            &["DRAFT", rest[0], rest[1], rest[2], rest[3]],
        )
        .expect("a watermark");
    let marked = saved(&dir, &mut worker, &doc, "marked.fodt");
    assert!(
        marked.contains("PowerPlusWaterMarkObject"),
        "the mark lands"
    );
    assert!(
        marked.contains("draw:fill-color=\"#ff0000\""),
        "the mark is red"
    );
    worker
        .run(
            &doc,
            "page.watermark",
            &["", rest[0], rest[1], rest[2], rest[3]],
        )
        .expect("removes it");
    let clean = saved(&dir, &mut worker, &doc, "clean.fodt");
    assert!(!clean.contains("PowerPlusWaterMarkObject"), "the mark goes");
}

#[test]
fn line_spacing_borders_flow_and_formatting_marks_land_in_writer() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    worker
        .run(&doc, "edit.select_all", &[])
        .expect("select all");
    worker
        .run(&doc, "paragraph.spacing_115", &[])
        .expect("1.15 spacing");
    let xml = saved(&dir, &mut worker, &doc, "s115.fodt");
    assert!(xml.contains("fo:line-height=\"115%\""), "1.15 lands");

    worker
        .run(&doc, "paragraph.line_spacing", &["0", "130"])
        .expect("custom multiple");
    let xml = saved(&dir, &mut worker, &doc, "s130.fodt");
    assert!(xml.contains("fo:line-height=\"130%\""), "130% lands");

    worker
        .run(&doc, "paragraph.line_spacing", &["1", "494"])
        .expect("at least 14pt");
    let xml = saved(&dir, &mut worker, &doc, "atleast.fodt");
    assert!(
        xml.contains("style:line-height-at-least="),
        "at least lands"
    );

    worker
        .run(&doc, "paragraph.line_spacing", &["3", "494"])
        .expect("exact 14pt");
    let xml = saved(&dir, &mut worker, &doc, "exact.fodt");
    assert!(xml.contains("fo:line-height=\"0.19"), "exact lands");

    worker
        .run(
            &doc,
            "paragraph.border",
            &["keep", "keep", "keep", "0:35:16711680"],
        )
        .expect("bottom border");
    let xml = saved(&dir, &mut worker, &doc, "border.fodt");
    assert!(
        xml.contains("fo:border-bottom=\"0.99pt solid #ff0000\""),
        "paragraph border lands"
    );

    worker
        .run(&doc, "paragraph.keep_next", &["true"])
        .expect("keep with next");
    worker
        .run(&doc, "paragraph.split", &["false"])
        .expect("keep lines together");
    let xml = saved(&dir, &mut worker, &doc, "flow.fodt");
    assert!(
        xml.contains("fo:keep-with-next=\"always\""),
        "keep with next lands"
    );
    assert!(
        xml.contains("fo:keep-together=\"always\""),
        "keep together lands"
    );

    let before = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        state(seen, ".uno:ControlCodes").is_some()
    });
    let was = state(&before, ".uno:ControlCodes") == Some("true");
    let want = if was { "false" } else { "true" };
    worker
        .run(&doc, "view.formatting_marks", &[])
        .expect("toggle formatting marks");
    let after = poll_until(&mut worker, &doc, &before, HANG, |seen| {
        state(seen, ".uno:ControlCodes") == Some(want)
    });
    assert_eq!(state(&after, ".uno:ControlCodes"), Some(want));
}

#[test]
fn extra_shapes_lines_and_special_breaks_land_in_writer() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    for kind in [
        "round-rectangle",
        "diamond",
        "right-triangle",
        "parallelogram",
        "hexagon",
        "cross",
    ] {
        worker
            .run(&doc, "draw.shape", &[kind, "true"])
            .unwrap_or_else(|e| panic!("{kind}: {e}"));
    }
    worker.run(&doc, "draw.line", &[]).expect("a line");
    worker.run(&doc, "draw.arrow", &[]).expect("an arrow");
    let text = saved(&dir, &mut worker, &doc, "more_shapes.fodt");
    for kind in [
        "round-rectangle",
        "diamond",
        "right-triangle",
        "parallelogram",
        "hexagon",
        "cross",
    ] {
        assert!(
            text.contains(&format!("draw:type=\"{kind}\"")),
            "{kind} lands"
        );
    }
    assert_eq!(
        text.matches("<draw:line ").count(),
        2,
        "line and arrow both land"
    );
    assert!(text.contains("draw:marker-end="), "arrow keeps its tip");
    let (dir2, mut worker2, doc2) = open(FODT);
    click(&mut worker2, &doc2, 150, 150);
    for ch in "Hello".chars() {
        worker2.post_key(&doc2, ch as u32, 0).expect("key");
    }
    worker2
        .run(&doc2, "text.nbsp", &[])
        .expect("non-breaking space");
    for ch in "world".chars() {
        worker2.post_key(&doc2, ch as u32, 0).expect("key");
    }
    worker2
        .run(&doc2, "text.nbhyphen", &[])
        .expect("non-breaking hyphen");
    for ch in "wide".chars() {
        worker2.post_key(&doc2, ch as u32, 0).expect("key");
    }
    worker2
        .run(&doc2, "text.soft_hyphen", &[])
        .expect("soft hyphen");
    for ch in "test".chars() {
        worker2.post_key(&doc2, ch as u32, 0).expect("key");
    }
    worker2
        .run(&doc2, "text.line_break", &[])
        .expect("line break");
    for ch in "Next".chars() {
        worker2.post_key(&doc2, ch as u32, 0).expect("key");
    }
    let special = saved(&dir2, &mut worker2, &doc2, "special.fodt");
    assert!(special.contains("<text:line-break/>"), "line break lands");
    assert!(special.contains('\u{00a0}'), "nbsp lands");
    assert!(special.contains('\u{2011}'), "nbhyphen lands");
    assert!(special.contains('\u{00ad}'), "soft hyphen lands");
}

#[test]
fn small_caps_page_numbers_and_all_margins_land_in_writer() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    worker
        .run(&doc, "edit.select_all", &[])
        .expect("select all");
    worker
        .run(&doc, "format.small_caps", &[])
        .expect("small caps");
    let roman = ["21000", "29700", "false", "0", "3"];
    worker
        .run(&doc, "page.orientation", &roman)
        .expect("lower roman page numbers");
    let before = saved(&dir, &mut worker, &doc, "before.fodt");
    assert!(before.contains("fo:font-variant=\"small-caps\""));
    assert!(before.contains("style:num-format=\"i\""));
    let sides = |xml: &str| {
        ["left=\"2in", "right=\"2in", "top=\"0.5in", "bottom=\"0.5in"]
            .map(|side| xml.contains(&format!("fo:margin-{side}")))
    };
    assert_eq!(sides(&before), [false; 4], "none of them is there yet");
    worker
        .run(&doc, "page.margins", &["5080", "5080", "1270", "1270"])
        .expect("four margins");
    let set = saved(&dir, &mut worker, &doc, "set.fodt");
    assert_eq!(sides(&set), [true; 4], "one command sets all four");
    worker.run(&doc, "edit.undo", &[]).expect("undo");
    let undone = saved(&dir, &mut worker, &doc, "undone.fodt");
    assert_eq!(sides(&undone), [false; 4], "one step takes all four back");
}

#[test]
fn text_effects_spacing_and_toggled_case_land_in_docx() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    worker
        .run(&doc, "edit.select_all", &[])
        .expect("select all");
    for cmd in [
        "format.double_underline",
        "format.overline",
        "format.shadow",
        "format.outline",
        "format.case_toggle",
    ] {
        worker.run(&doc, cmd, &[]).expect(cmd);
    }
    worker
        .run(&doc, "format.spacing", &["106"])
        .expect("loose spacing");
    let seen = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        state(seen, ".uno:Shadowed") == Some("true")
            && state(seen, ".uno:OutlineFont") == Some("true")
            && state(seen, ".uno:Spacing") == Some("106")
    });
    assert_eq!(state(&seen, ".uno:Shadowed"), Some("true"));
    assert_eq!(state(&seen, ".uno:OutlineFont"), Some("true"));
    assert_eq!(state(&seen, ".uno:Spacing"), Some("106"));
    let text = saved(&dir, &mut worker, &doc, "typo.fodt");
    assert!(
        text.contains("style:text-underline-type=\"double\""),
        "double underline lands"
    );
    assert!(
        text.contains("style:text-overline-style="),
        "overline lands"
    );
    assert!(text.contains("fo:text-shadow="), "shadow lands");
    assert!(
        text.contains("style:text-outline=\"true\""),
        "outline lands"
    );
    assert!(
        text.contains("fo:letter-spacing="),
        "character spacing lands"
    );
    let docx = dir.path().join("typo.docx");
    doc.save_as(&mut worker, &crate::file_url(&docx), "docx")
        .expect("saves docx");
    let again = worker.load(&crate::file_url(&docx)).expect("loads docx");
    let round = saved(&dir, &mut worker, &again, "round.fodt");
    assert!(
        round.contains("style:text-underline-type=\"double\""),
        "double underline survives docx"
    );
    assert!(round.contains("fo:text-shadow="), "shadow survives docx");
    assert!(
        round.contains("style:text-outline=\"true\""),
        "outline survives docx"
    );
    assert!(
        round.contains("fo:letter-spacing="),
        "character spacing survives docx"
    );
}

/// At a bare caret each preset is taken and reported.
#[test]
fn character_spacing_at_a_caret_is_reported() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    for value in ["-106", "-53", "106", "212", "212", "0", "-53"] {
        worker
            .run(&doc, "format.spacing", &[value])
            .unwrap_or_else(|e| panic!("{value}: {e}"));
    }
    for key in "tight".chars() {
        worker.post_key(&doc, key as u32, 0).expect("a key");
    }
    let xml = saved(&dir, &mut worker, &doc, "tight.fodt");
    assert!(
        xml.contains("fo:letter-spacing=\"-0.0"),
        "it is typed tight"
    );
}
