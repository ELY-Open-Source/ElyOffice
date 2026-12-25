//! Font families named in the window's language (#276).

use std::{collections::HashMap, sync::Arc, time::Instant};

use ely_gpui_component::{forms::Choice, i18n::I18n};
use fontdb::{Database, Language};
use gpui::{App, Global, SharedString};

/// Every name one font gives its family.
type Family = Arc<[(SharedString, Language)]>;

/// The installed families, under each of their names.
#[derive(Default)]
struct Names {
    families: HashMap<SharedString, Family>,
    reading: bool,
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
    if std::mem::replace(&mut cx.default_global::<Names>().reading, true) {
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
        })
    })
    .detach();
}

fn families(fonts: &Database) -> HashMap<SharedString, Family> {
    let mut families = HashMap::new();
    for face in fonts.faces() {
        let family: Family = (face.families.iter())
            .map(|(name, language)| (name.into(), *language))
            .collect();
        for (name, _) in family.iter() {
            families
                .entry(name.clone())
                .or_insert_with(|| family.clone());
        }
    }
    families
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
fn shown(family: &SharedString, names: &Family, tag: &str) -> (SharedString, Option<SharedString>) {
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
    let other = match label == *family {
        true => named(&|language| language == Language::English_UnitedStates),
        false => Some(family.clone()),
    };
    let other = other.filter(|other| *other != label);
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
    fn a_family_shows_in_the_windows_language_beside_its_other_name() {
        let (english, chinese) = ("Ely Alias Sans", "别名黑体");
        for (listed, tag, label, note) in [
            (english, "zh-CN", chinese, Some(english)),
            (chinese, "zh-CN", chinese, Some(english)),
            (english, "en-US", english, None),
            (chinese, "en-US", english, Some(chinese)),
            (english, "ja-JP", english, None),
            ("Unnamed", "zh-CN", "Unnamed", None),
        ] {
            let shown = (label.to_string(), note.map(str::to_string));
            assert_eq!(row(listed, tag), shown, "{listed} in {tag}");
        }
    }
}
