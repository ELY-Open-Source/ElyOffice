//! Which corner each stair starts from, read from its filter.

use std::{io, path::Path};

use ely_lok::show::Effect;
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};

const PRESET: &str = "ooo-entrance-diagonal-squares";

/// A slide's stairs in order; `None` has no known filter.
type Stairs = Vec<Option<&'static str>>;

/// Whether any effect is a stair.
pub fn any(effects: &[Effect]) -> bool {
    effects.iter().any(|effect| effect.preset == PRESET)
}

/// Each slide's stairs in `copy`, an ODP.
pub fn read(copy: &Path) -> io::Result<Vec<Stairs>> {
    let content = ely_office::files::part(copy, "content.xml")?
        .ok_or_else(|| bad("the copy has no content.xml"))?;
    parse(&content)
}

/// Names stairs for their start; a PPTX's say their end.
pub fn name(effects: &mut [Effect], stairs: &[Option<&'static str>]) {
    let own = || effects.iter().filter(|effect| effect.preset == PRESET);
    let count = own().count();
    if count != stairs.len() {
        let read = stairs.len();
        return log::warn!("show: {count} stairs but {read} in the copy; they keep their words");
    }
    let own = effects.iter_mut().filter(|effect| effect.preset == PRESET);
    for (effect, corner) in own.zip(stairs) {
        match corner {
            Some(corner) => effect.direction = (*corner).into(),
            None => log::warn!("show: a stair's filter is not known; it keeps its word"),
        }
    }
}

fn bad(what: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_string())
}

fn attr(tag: &BytesStart, key: &str) -> io::Result<Option<String>> {
    let found = tag.try_get_attribute(key).map_err(bad)?;
    found
        .map(|found| found.normalized_value(quick_xml::XmlVersion::Implicit1_0))
        .transpose()
        .map(|value| value.map(|value| value.into_owned()))
        .map_err(bad)
}

/// The word of the kernel's own stair with this filter.
fn corner(filter: &BytesStart) -> io::Result<Option<&'static str>> {
    if attr(filter, "smil:type")?.as_deref() != Some("waterfallWipe") {
        return Ok(None);
    }
    let back = match attr(filter, "smil:direction")?.as_deref() {
        None | Some("forward") => false,
        Some("reverse") => true,
        Some(_) => return Ok(None),
    };
    let subtype = attr(filter, "smil:subtype")?;
    Ok(match (subtype.as_deref(), back) {
        (Some("horizontalLeft"), false) => Some("left-to-bottom"),
        (Some("horizontalRight"), true) => Some("left-to-top"),
        (Some("horizontalRight"), false) => Some("right-to-bottom"),
        (Some("horizontalLeft"), true) => Some("right-to-top"),
        _ => None,
    })
}

fn parse(xml: &[u8]) -> io::Result<Vec<Stairs>> {
    let mut reader = Reader::from_reader(xml);
    let (mut buf, mut slides) = (Vec::new(), Vec::<Stairs>::new());
    // How deep in a slide's main sequence; 0 is outside.
    let mut depth = 0usize;
    // The depth inside the stair being read; 0 is none.
    let mut stair = 0usize;
    loop {
        let event = reader.read_event_into(&mut buf).map_err(bad)?;
        let opens = matches!(event, Event::Start(_));
        match &event {
            Event::Start(tag) | Event::Empty(tag) => {
                if tag.name().as_ref() == b"draw:page" {
                    slides.push(Stairs::new());
                }
                let role = attr(tag, "presentation:node-type")?;
                if depth > 0 || role.as_deref() == Some("main-sequence") {
                    depth += usize::from(opens);
                    let stairs = slides.last_mut().ok_or_else(|| bad("no slide"))?;
                    if let Some(preset) = attr(tag, "presentation:preset-id")? {
                        let own = preset == PRESET;
                        stair = if own && opens { depth } else { 0 };
                        stairs.extend(own.then_some(None));
                    }
                    if stair > 0 && tag.name().as_ref() == b"anim:transitionFilter" {
                        stair = 0;
                        if let Some(last) = stairs.last_mut() {
                            *last = corner(tag)?;
                        }
                    }
                }
            }
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                if depth < stair {
                    stair = 0;
                }
            }
            Event::Eof => return Ok(slides),
            _ => {}
        }
        buf.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::{super::timeline::tests::effect, *};

    /// One effect of `preset`, its filter as `filter` says.
    fn node(preset: &str, filter: &str) -> String {
        format!(
            r#"<anim:par><anim:par presentation:preset-id="{preset}" presentation:preset-sub-type="left-to-bottom"><anim:set smil:to="visible"/>{filter}</anim:par></anim:par>"#
        )
    }

    fn filter(subtype: &str, more: &str) -> String {
        format!(
            r#"<anim:transitionFilter smil:type="waterfallWipe" smil:subtype="{subtype}"{more}/>"#
        )
    }

    fn page(role: &str, nodes: &str) -> String {
        format!(
            r#"<draw:page><anim:par><anim:seq presentation:node-type="{role}">{nodes}</anim:seq></anim:par></draw:page>"#
        )
    }

    #[test]
    fn a_stair_is_named_by_its_filter() {
        const BACK: &str = r#" smil:direction="reverse""#;
        let nodes = [
            node(PRESET, &filter("horizontalLeft", "")),
            node("ooo-entrance-wipe", &filter("leftToRight", BACK)),
            node(PRESET, &filter("horizontalRight", BACK)),
            node(PRESET, &filter("horizontalRight", "")),
            node(
                "ooo-exit-diagonal-squares",
                &filter("horizontalRight", BACK),
            ),
            node(PRESET, &filter("horizontalLeft", BACK)),
            node(PRESET, ""),
            // What follows a stair without one is not its own.
            filter("horizontalLeft", ""),
            node("ooo-entrance-box", &filter("horizontalRight", "")),
            node(PRESET, &filter("sideways", "")),
            node(PRESET, &filter("horizontalLeft", r#" smil:direction="up""#)),
            node(
                PRESET,
                &filter("horizontalLeft", "").replace("waterfallWipe", "barWipe"),
            ),
        ];
        let other = page(
            "interactive-sequence",
            &node(PRESET, &filter("horizontalLeft", "")),
        );
        let text = format!(
            "<office:document-content>{}{other}<draw:page/></office:document-content>",
            page("main-sequence", &nodes.concat())
        );
        let slides = parse(text.as_bytes()).expect("reads");
        let want = [
            Some("left-to-bottom"),
            Some("left-to-top"),
            Some("right-to-bottom"),
            Some("right-to-top"),
            None,
            None,
            None,
            None,
        ];
        assert_eq!(slides, [want.to_vec(), vec![], vec![]]);
        assert!(parse(b"<a><b></a>").is_err(), "a broken file says so");
    }

    #[test]
    fn stairs_that_do_not_pair_keep_their_words() {
        let stair = || Effect {
            direction: "left-to-top".into(),
            ..effect(PRESET, "click", 1.0, 0.0)
        };
        let fade = || effect("ooo-entrance-fade-in", "click", 1.0, 0.0);
        let named = |stairs: &[Option<&'static str>]| {
            let mut effects = [fade(), stair(), fade(), stair()];
            name(&mut effects, stairs);
            effects.map(|effect| effect.direction)
        };
        let corner = Some("right-to-bottom");
        assert_eq!(
            named(&[corner, None]),
            ["", "right-to-bottom", "", "left-to-top"]
        );
        assert_eq!(named(&[corner]), ["", "left-to-top", "", "left-to-top"]);
        assert!(any(&[fade(), stair()]) && !any(&[fade()]));
    }
}
