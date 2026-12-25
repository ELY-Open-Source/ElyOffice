//! Font families named in the window's language (#276).

use std::{collections::HashMap, time::Instant};

use ely_gpui_component::{forms::Choice, i18n::I18n};
use fontdb::{Database, Language};
use gpui::{App, Global, SharedString};

/// Every name one font gives its family.
type Family = Vec<(SharedString, Language)>;

/// The installed families, under each of their names.
#[derive(Default)]
struct Names {
    families: HashMap<SharedString, Family>,
    reading: bool,
    /// Asked for while reading: a font may have come since.
    again: bool,
}

impl Global for Names {}

/// Reads the names once, for the first list drawn.
pub fn need_names(cx: &mut App) {
    if !cx.has_global::<Names>() {
        read_names(cx);
    }
}

/// Reads the installed fonts' names off the window thread.
pub fn read_names(cx: &mut App) {
    let names = cx.default_global::<Names>();
    if std::mem::replace(&mut names.reading, true) {
        names.again = true;
        return;
    }
    let read = cx.background_executor().spawn(async {
        let began = Instant::now();
        let mut fonts = Database::new();
        fonts.load_system_fonts();
        let families = families(&fonts);
        log::info!(
            "fonts: {} faces name their families in {} ways, read in {:?}",
            fonts.len(),
            families.len(),
            began.elapsed()
        );
        families
    });
    cx.spawn(async move |cx| {
        let families = read.await;
        cx.update(|cx| {
            let names = cx.default_global::<Names>();
            names.reading = false;
            if names.families != families {
                names.families = families;
                cx.refresh_windows();
            }
            if std::mem::take(&mut cx.default_global::<Names>().again) {
                read_names(cx);
            }
        })
    })
    .detach();
}

fn families(fonts: &Database) -> HashMap<SharedString, Family> {
    let mut families = HashMap::new();
    for face in fonts.faces() {
        add_face(&mut families, &face.families);
    }
    families
}

/// Adds one face's names to its family's.
fn add_face(families: &mut HashMap<SharedString, Family>, names: &[(String, Language)]) {
    for (key, _) in names {
        let family = families.entry(key.into()).or_default();
        for (name, language) in names {
            let name = (SharedString::from(name), *language);
            if !family.contains(&name) {
                family.push(name);
            }
        }
    }
}

/// The row of a listed `family`, found by either name.
pub fn choice(family: &SharedString, cx: &App) -> Choice {
    let names = cx
        .try_global::<Names>()
        .and_then(|names| names.families.get(family));
    let Some(names) = names else {
        return Choice::new(family.clone(), family.clone());
    };
    let (label, other) = shown(family, names, cx.global::<I18n>().locale().tag);
    let choice = Choice::new(family.clone(), label);
    match other {
        Some(other) => choice.note(other),
        None => choice,
    }
}

/// The name in the language of `tag`, then another.
fn shown(
    family: &SharedString,
    names: &[(SharedString, Language)],
    tag: &str,
) -> (SharedString, Option<SharedString>) {
    let wanted = match tag {
        "zh-CN" => Language::Chinese_PeoplesRepublicOfChina,
        "ja-JP" => Language::Japanese_Japan,
        "ko-KR" => Language::Korean_Korea,
        "vi-VN" => Language::Vietnamese_Vietnam,
        "fr-FR" => Language::French_France,
        "de-DE" => Language::German_Germany,
        "es-ES" => Language::Spanish_ModernSort_Spain,
        _ => Language::English_UnitedStates,
    };
    let named = |fits: &dyn Fn(Language) -> bool| {
        let named = names.iter().find(|(_, language)| fits(*language));
        named.map(|(name, _)| name.clone())
    };
    let label = named(&|language| language == wanted)
        .or_else(|| named(&|language| language.primary_language() == wanted.primary_language()))
        .unwrap_or_else(|| family.clone());
    // The kernel's name, then the English one, then any.
    let english = named(&|language| language == Language::English_UnitedStates);
    let other = [Some(family.clone()), english]
        .into_iter()
        .flatten()
        .chain(names.iter().map(|(name, _)| name.clone()))
        .find(|other| *other != label);
    (label, other)
}

/// Knows only the font file at `path`.
#[cfg(any(test, feature = "test-support"))]
pub fn set_names_of(path: &std::path::Path, cx: &mut App) {
    let mut fonts = Database::new();
    fonts.load_font_file(path).expect("the font reads");
    cx.set_global(Names {
        families: families(&fonts),
        // No later read replaces them.
        reading: true,
        again: false,
    });
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use gpui::{SharedString, TestAppContext};

    /// `family`'s label and note, `alias.ttf` alone installed.
    fn row(family: &str, tag: &'static str) -> (String, Option<String>) {
        let cx = TestAppContext::single();
        cx.update(|cx| {
            crate::i18n::install_as(tag, cx);
            let font = "../../tests/fixtures/office/alias.ttf";
            super::set_names_of(&Path::new(env!("CARGO_MANIFEST_DIR")).join(font), cx);
            let choice = super::choice(&SharedString::from(family.to_string()), cx);
            assert_eq!(choice.value.as_ref(), family, "the kernel's name goes out");
            (
                choice.label.to_string(),
                choice.note.map(|note| note.to_string()),
            )
        })
    }

    #[test]
    fn a_read_asked_for_while_reading_follows_the_first() {
        let cx = TestAppContext::single();
        let state = |cx: &TestAppContext| {
            cx.read(|cx| {
                let names = cx.global::<super::Names>();
                (names.reading, names.again)
            })
        };
        cx.update(super::read_names);
        assert_eq!(state(&cx), (true, false));
        cx.update(super::read_names);
        assert_eq!(state(&cx), (true, true));
        cx.run_until_parked();
        assert_eq!(state(&cx), (false, false));
    }

    #[test]
    fn a_family_takes_the_names_of_all_its_faces() {
        use fontdb::Language::{Chinese_PeoplesRepublicOfChina as CHINESE, English_UnitedStates};
        let english = ("SimSun".to_string(), English_UnitedStates);
        let mut families = Default::default();
        super::add_face(&mut families, std::slice::from_ref(&english));
        super::add_face(&mut families, &[english, ("宋体".into(), CHINESE)]);
        let shown = super::shown(&"SimSun".into(), &families["SimSun"], "zh-CN");
        assert_eq!(shown, ("宋体".into(), Some("SimSun".into())));
    }

    #[test]
    fn a_family_shows_in_the_windows_language_beside_its_other_name() {
        let (english, chinese) = ("Ely Alias Sans", "别名黑体");
        for (listed, tag, label, note) in [
            (english, "zh-CN", chinese, Some(english)),
            (chinese, "zh-CN", chinese, Some(english)),
            (english, "en-US", english, Some(chinese)),
            (chinese, "en-US", english, Some(chinese)),
            (english, "ja-JP", english, Some(chinese)),
            ("Unnamed", "zh-CN", "Unnamed", None),
        ] {
            let shown = (label.to_string(), note.map(str::to_string));
            assert_eq!(row(listed, tag), shown, "{listed} in {tag}");
        }
    }
}
