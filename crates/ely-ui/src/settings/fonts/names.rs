//! Font families named in the window's language (#276).

use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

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
        let families = families(fonts.faces().map(|face| face.families.as_slice()));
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

/// Each family's names, under every name that is its alone.
fn families<'a>(
    faces: impl IntoIterator<Item = &'a [(String, Language)]>,
) -> HashMap<SharedString, Family> {
    let mut families: HashMap<SharedString, Family> = HashMap::new();
    for names in faces {
        // `fontdb` puts the English name first.
        let Some((first, _)) = names.first() else {
            continue;
        };
        let family = families.entry(first.into()).or_default();
        for (name, language) in names {
            let name = (SharedString::from(name), *language);
            if !family.contains(&name) {
                family.push(name);
            }
        }
    }
    let mut others: HashMap<SharedString, Option<Family>> = HashMap::new();
    for family in families.values() {
        let names: HashSet<_> = family.iter().map(|(name, _)| name).collect();
        for name in names {
            if !families.contains_key(name) {
                others
                    .entry(name.clone())
                    .and_modify(|shared| *shared = None)
                    .or_insert_with(|| Some(family.clone()));
            }
        }
    }
    let others = others.into_iter();
    families.extend(others.filter_map(|(name, family)| Some((name, family?))));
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

/// The name in the language of `tag`, then the others.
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
    // All are searched: the kernel's, the English one, the rest.
    let english = named(&|language| language == Language::English_UnitedStates);
    let mut others: Vec<SharedString> = Vec::new();
    for other in [Some(family.clone()), english]
        .into_iter()
        .flatten()
        .chain(names.iter().map(|(name, _)| name.clone()))
    {
        if other != label && !others.contains(&other) {
            others.push(other);
        }
    }
    (
        label,
        (!others.is_empty()).then(|| others.join(" · ").into()),
    )
}

/// Knows only the font file at `path`.
#[cfg(any(test, feature = "test-support"))]
pub fn set_names_of(path: &std::path::Path, cx: &mut App) {
    let mut fonts = Database::new();
    fonts.load_font_file(path).expect("the font reads");
    cx.set_global(Names {
        families: families(fonts.faces().map(|face| face.families.as_slice())),
        // No later read replaces them.
        reading: true,
        again: false,
    });
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, path::Path, rc::Rc};

    use gpui::{
        Context, IntoElement, ParentElement as _, SharedString, Styled as _, TestAppContext,
        VisualTestContext, Window, div, px,
    };

    use super::super::FontBox;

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
        use fontdb::Language as L;
        let named = |name: &str, language| (name.to_string(), language);
        let english = named("SimSun", L::English_UnitedStates);
        let chinese = named("宋体", L::Chinese_PeoplesRepublicOfChina);
        let japanese = named("ソン", L::Japanese_Japan);
        let regular = [english.clone(), chinese];
        let bold = [english.clone(), japanese];
        let families = super::families([std::slice::from_ref(&english), &regular, &bold]);
        for (listed, tag, label, note) in [
            ("SimSun", "zh-CN", "宋体", "SimSun · ソン"),
            ("宋体", "ja-JP", "ソン", "宋体 · SimSun"),
        ] {
            let shown = super::shown(&listed.into(), &families[listed], tag);
            assert_eq!(shown, (label.into(), Some(note.into())), "{listed}");
        }
    }

    #[test]
    fn families_sharing_a_translated_name_stay_apart() {
        use fontdb::Language as L;
        let shared = "示例黑体";
        let faces = ["Alpha Sans", "Beta Sans"].map(|english| {
            [
                (english.to_string(), L::English_UnitedStates),
                (shared.to_string(), L::Chinese_PeoplesRepublicOfChina),
            ]
        });
        let families = super::families(faces.iter().map(|face| face.as_slice()));
        for english in ["Alpha Sans", "Beta Sans"] {
            let row = |tag| super::shown(&english.into(), &families[english], tag);
            assert_eq!(row("en-US"), (english.into(), Some(shared.into())));
            assert_eq!(row("zh-CN"), (shared.into(), Some(english.into())));
        }
        assert!(!families.contains_key(shared), "it names neither alone");
    }

    /// Lists one family of four names, 160 px wide.
    struct Fonts(Rc<RefCell<Vec<String>>>);

    impl gpui::Render for Fonts {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let picked = self.0.clone();
            let list = FontBox::new(
                "fonts",
                "Font".into(),
                vec!["Four Sans".into()],
                move |family, _| picked.borrow_mut().extend(family.map(str::to_string)),
            );
            div().child(div().w(px(160.0)).child(list))
        }
    }

    #[test]
    fn each_of_four_names_finds_the_family_in_any_language() {
        use fontdb::Language as L;
        let names = [
            ("Four Sans", L::English_UnitedStates),
            ("フォー", L::Japanese_Japan),
            ("四名黑体", L::Chinese_PeoplesRepublicOfChina),
            ("네이름", L::Korean_Korea),
        ];
        let names = names.map(|(name, language)| (name.to_string(), language));
        for (typed, _) in &names {
            let mut cx = TestAppContext::single();
            cx.update(|cx| {
                ely_gpui_component::init_for_tests(cx);
                crate::i18n::install_as("ja-JP", cx);
                let families = super::families([names.as_slice()]);
                cx.set_global(super::Names {
                    families,
                    reading: true,
                    again: false,
                });
            });
            let picked = Rc::new(RefCell::new(Vec::new()));
            let window = cx.add_window(|_, _| Fonts(picked.clone()));
            let mut cx = VisualTestContext::from_window(window.into(), &cx);
            cx.update(|window, cx| window.focus_next(cx));
            cx.simulate_keystrokes("secondary-a");
            cx.simulate_input(typed);
            cx.simulate_keystrokes("enter");
            assert_eq!(*picked.borrow(), ["Four Sans"], "{typed}");
        }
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
