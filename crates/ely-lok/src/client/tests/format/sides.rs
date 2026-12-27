//! One side of a paragraph set; every other value stays.

use super::*;

/// Two paragraphs that differ on every side.
const TWO: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles>
 <style:style style:name="A" style:family="paragraph"><style:paragraph-properties
  fo:margin-left="1in" fo:margin-right="0in" fo:text-indent="0in" fo:margin-top="0.1in" fo:margin-bottom="0.2in"/></style:style>
 <style:style style:name="B" style:family="paragraph"><style:paragraph-properties
  fo:margin-left="0.5in" fo:margin-right="0in" fo:text-indent="-0.25in" fo:margin-top="0in" fo:margin-bottom="0.3in"/></style:style>
 </office:automatic-styles>
 <office:body><office:text><text:p text:style-name="A">Alpha</text:p><text:p text:style-name="B">Beta</text:p></office:text></office:body>
</office:document>"#;

/// The saved value of `name` on the paragraph reading `text`.
fn side(xml: &str, text: &str, name: &str) -> f64 {
    let before = &xml[..xml.find(&format!(">{text}<")).expect("the paragraph")];
    let style = before.rsplit("text:style-name=\"").next().expect("a style");
    let style = style_of(xml, style.split('"').next().expect("its name"));
    let value = style
        .split(&format!("{name}=\""))
        .nth(1)
        .and_then(|rest| rest.split("in\"").next())
        .unwrap_or_else(|| panic!("{text} has no {name}: {style}"));
    value.parse().expect("inches")
}

/// Checks one side of Alpha and Beta, in inches.
fn holds(xml: &str, name: &str, alpha: f64, beta: f64) {
    for (text, want) in [("Alpha", alpha), ("Beta", beta)] {
        let got = side(xml, text, name);
        assert!(
            (got - want).abs() < 0.002,
            "{text} {name}: {got}, not {want}"
        );
    }
}

#[test]
fn one_side_set_leaves_each_paragraph_its_others() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(TWO);
    worker
        .run(&doc, "edit.select_all", &[])
        .expect("select all");
    let mut set = |values: &[&str], file: &str| {
        worker
            .run(&doc, "paragraph.indent_set", values)
            .unwrap_or_else(|error| panic!("{values:?}: {error}"));
        saved(&dir, &mut worker, &doc, file)
    };
    // Hanging starts at the left edge each paragraph has.
    let xml = set(&["hanging", "720"], "hang.fodt");
    holds(&xml, "fo:margin-left", 1.5, 0.75);
    holds(&xml, "fo:text-indent", -0.5, -0.5);
    let xml = set(&["hanging", "0"], "flat.fodt");
    holds(&xml, "fo:margin-left", 1.0, 0.25);
    holds(&xml, "fo:text-indent", 0.0, 0.0);
    let xml = set(&["above", "240"], "above.fodt");
    holds(&xml, "fo:margin-top", 1.0 / 6.0, 1.0 / 6.0);
    holds(&xml, "fo:margin-bottom", 0.2, 0.3);
    let xml = set(&["below", "0"], "below.fodt");
    holds(&xml, "fo:margin-top", 1.0 / 6.0, 1.0 / 6.0);
    holds(&xml, "fo:margin-bottom", 0.0, 0.0);
    // Each was one step for both paragraphs.
    for _ in 0..4 {
        worker.run(&doc, "edit.undo", &[]).expect("undo");
    }
    let xml = saved(&dir, &mut worker, &doc, "undone.fodt");
    holds(&xml, "fo:margin-left", 1.0, 0.5);
    holds(&xml, "fo:text-indent", 0.0, -0.25);
    holds(&xml, "fo:margin-top", 0.1, 0.0);
    holds(&xml, "fo:margin-bottom", 0.2, 0.3);
}
