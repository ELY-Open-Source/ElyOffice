//! Font families named in the window's language (#276).

use std::{
    collections::{BTreeSet, HashMap, hash_map::Entry},
    time::Instant,
};

use ely_gpui_component::{forms::Choice, i18n::I18n};
use fontdb::{Database, Language};
use gpui::{App, Global, SharedString};

/// One name of a family, and its language.
type Name = (SharedString, Language);

/// Every name of one family.
type Family = Vec<Name>;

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

/// Each family under the names it alone has.
fn families<'a>(
    faces: impl IntoIterator<Item = &'a [(String, Language)]>,
) -> HashMap<SharedString, Family> {
    let named = |(name, language): &(String, Language)| (SharedString::from(name), *language);
    let mut faces: Vec<Family> = faces
        .into_iter()
        .map(|names| names.iter().map(named).collect())
        .collect();
    // The order the fonts were read in changes nothing.
    faces.sort_by_cached_key(|names| {
        let key = names
            .iter()
            .map(|(name, language)| (name.clone(), *language as usize));
        key.collect::<Vec<_>>()
    });
    faces.dedup();
    // A shared English name makes faces one family.
    let english = |(_, language): &&Name| language.primary_language() == "English";
    let (tied, mut alone): (Vec<Family>, Vec<Family>) = faces
        .into_iter()
        .partition(|names| names.iter().any(|name| english(&name)));
    let mut families: Vec<Family> = Vec::new();
    let mut of: HashMap<SharedString, usize> = HashMap::new();
    for face in tied {
        let at: BTreeSet<usize> = face
            .iter()
            .filter(english)
            .filter_map(|(name, _)| of.get(name).copied())
            .collect();
        // It may tie families that were apart.
        let mut family: Family = Vec::new();
        let apart = at.iter().flat_map(|at| std::mem::take(&mut families[*at]));
        for name in apart.collect::<Vec<_>>().into_iter().chain(face) {
            if !family.contains(&name) {
                family.push(name);
            }
        }
        for (name, _) in family.iter().filter(english) {
            of.insert(name.clone(), families.len());
        }
        families.push(family);
    }
    let distinct = |names: &Family| {
        let names = names.iter().map(|(name, _)| name.clone());
        names.collect::<BTreeSet<_>>()
    };
    // Without one, a face joins the family having its names.
    alone.sort_by_cached_key(|names| std::cmp::Reverse(distinct(names).len()));
    for face in alone {
        let names = distinct(&face);
        let mut holders = families
            .iter_mut()
            .filter(|family| names.is_subset(&distinct(family)));
        match (holders.next(), holders.next()) {
            (None, _) => families.push(face),
            (Some(family), None) => {
                for name in face {
                    if !family.contains(&name) {
                        family.push(name);
                    }
                }
            }
            // Its names are shared, so no row shows them.
            (Some(_), Some(_)) => {}
        }
    }
    let mut under: HashMap<SharedString, Option<&Family>> = HashMap::new();
    for family in &families {
        for name in distinct(family) {
            match under.entry(name) {
                Entry::Occupied(mut shared) => *shared.get_mut() = None,
                Entry::Vacant(free) => {
                    free.insert(Some(family));
                }
            }
        }
    }
    let under = under.into_iter();
    under
        .filter_map(|(name, family)| Some((name, family?.clone())))
        .collect()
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
    listed: &SharedString,
    family: &[Name],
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
        // The listed name first, should it fit.
        let listed = family.iter().filter(|(name, _)| name == listed);
        let named = listed.chain(family).find(|(_, language)| fits(*language));
        named.map(|(name, _)| name.clone())
    };
    let label = named(&|language| language == wanted)
        .or_else(|| named(&|language| language.primary_language() == wanted.primary_language()))
        .unwrap_or_else(|| listed.clone());
    // All are searched: the kernel's, the English one, the rest.
    let english = named(&|language| language == Language::English_UnitedStates);
    let mut others: Vec<SharedString> = Vec::new();
    for other in [Some(listed.clone()), english]
        .into_iter()
        .flatten()
        .chain(family.iter().map(|(name, _)| name.clone()))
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
    use std::{cell::RefCell, collections::HashMap, path::Path, rc::Rc};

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

    type Face = Vec<(String, fontdb::Language)>;

    /// The families, the same whatever order the faces come in.
    fn in_any_order(faces: &[Face]) -> HashMap<SharedString, super::Family> {
        fn orders(rest: &[Face], taken: &mut Vec<Face>, each: &mut dyn FnMut(&[Face])) {
            if rest.is_empty() {
                each(taken);
            }
            for at in 0..rest.len() {
                let mut rest = rest.to_vec();
                taken.push(rest.remove(at));
                orders(&rest, taken, each);
                taken.pop();
            }
        }
        let read = |faces: &[Face]| super::families(faces.iter().map(Vec::as_slice));
        let families = read(faces);
        orders(faces, &mut Vec::new(), &mut |faces| {
            assert!(read(faces) == families, "{faces:?} give other families");
        });
        families
    }

    #[test]
    fn faces_are_one_family_by_an_english_name() {
        use fontdb::Language::{
            Chinese_PeoplesRepublicOfChina as CN, Chinese_Taiwan as TW,
            English_UnitedKingdom as GB, English_UnitedStates as US, Japanese_Japan as JA, Unknown,
        };
        let (alpha, beta, shared) = ("Alpha Sans", "Beta Sans", "示例黑体");
        type Row<'a> = (&'a str, &'a str, &'a str, Option<&'a str>);
        type Bears<'a> = Vec<(&'a str, fontdb::Language)>;
        type Case<'a> = (&'a str, Vec<Bears<'a>>, Vec<Row<'a>>);
        let cases: [Case; 13] = [
            (
                "each face has its own translation",
                vec![
                    vec![("SimSun", US)],
                    vec![("SimSun", US), ("宋体", CN)],
                    vec![("SimSun", US), ("ソン", JA)],
                ],
                vec![
                    ("SimSun", "zh-CN", "宋体", Some("SimSun · ソン")),
                    ("宋体", "ja-JP", "ソン", Some("宋体 · SimSun")),
                    ("ソン", "zh-CN", "宋体", Some("ソン · SimSun")),
                ],
            ),
            (
                "two fonts share a translation",
                vec![
                    vec![(alpha, US), (shared, CN)],
                    vec![(beta, US), (shared, CN)],
                ],
                vec![
                    (alpha, "zh-CN", shared, Some(alpha)),
                    (beta, "en-US", beta, Some(shared)),
                    (shared, "en-US", shared, None),
                ],
            ),
            (
                "one face has the translation alone",
                vec![vec![("SimSun", US), ("宋体", CN)], vec![("宋体", CN)]],
                vec![
                    ("宋体", "en-US", "SimSun", Some("宋体")),
                    ("SimSun", "zh-CN", "宋体", Some("SimSun")),
                ],
            ),
            (
                "the shared translation comes first",
                vec![
                    vec![(shared, CN), (alpha, GB)],
                    vec![(shared, CN), (beta, GB)],
                ],
                vec![
                    (alpha, "zh-CN", shared, Some(alpha)),
                    (shared, "en-US", shared, None),
                ],
            ),
            (
                "a face between two fonts joins neither",
                vec![
                    vec![(alpha, US), (shared, CN)],
                    vec![(beta, US), (shared, CN)],
                    vec![(shared, CN), ("例", JA)],
                ],
                vec![
                    (alpha, "ja-JP", alpha, Some(shared)),
                    ("例", "en-US", "例", Some(shared)),
                ],
            ),
            (
                "one English name, two Chinese ones",
                vec![
                    vec![("SimSun", US), ("ソン", JA)],
                    vec![("SimSun", US), ("宋体", CN)],
                    vec![("SimSun", US), ("新宋体", CN)],
                ],
                vec![
                    ("宋体", "zh-CN", "宋体", Some("SimSun · ソン · 新宋体")),
                    ("新宋体", "zh-CN", "新宋体", Some("SimSun · ソン · 宋体")),
                ],
            ),
            (
                "English of two regions names two fonts",
                vec![
                    vec![(alpha, US), (shared, CN)],
                    vec![(beta, GB), (shared, CN)],
                ],
                vec![
                    (alpha, "en-US", alpha, Some(shared)),
                    (shared, "en-US", shared, None),
                ],
            ),
            (
                "two Chinese spellings of one font",
                vec![
                    vec![("SimSun", US), ("宋体", CN)],
                    vec![("SimSun", US), ("宋體", TW)],
                ],
                vec![
                    ("宋体", "en-US", "SimSun", Some("宋体 · 宋體")),
                    ("宋體", "zh-CN", "宋体", Some("宋體 · SimSun")),
                ],
            ),
            (
                "a name in an unknown language ties nothing",
                vec![
                    vec![(alpha, Unknown), (shared, CN)],
                    vec![(beta, Unknown), (shared, CN)],
                ],
                vec![
                    (alpha, "zh-CN", shared, Some(alpha)),
                    (shared, "en-US", shared, None),
                ],
            ),
            (
                "a face with both names ties two families",
                vec![
                    vec![(alpha, US), ("アルファ", JA)],
                    vec![("Old Alpha", US), (shared, CN)],
                    vec![("Tied", GB), (alpha, US), ("Old Alpha", US)],
                ],
                vec![
                    (
                        alpha,
                        "zh-CN",
                        shared,
                        Some("Alpha Sans · アルファ · Old Alpha · Tied"),
                    ),
                    (
                        shared,
                        "ja-JP",
                        "アルファ",
                        Some("示例黑体 · Alpha Sans · Old Alpha · Tied"),
                    ),
                ],
            ),
            (
                "a face alone tells the language of a name",
                vec![vec![("SimSun", US), ("宋体", Unknown)], vec![("宋体", CN)]],
                vec![("SimSun", "zh-CN", "宋体", Some("SimSun"))],
            ),
            (
                "without English the fuller face counts",
                vec![vec![(shared, CN)], vec![(shared, CN), ("例", JA)]],
                vec![(shared, "ja-JP", "例", Some(shared))],
            ),
            (
                "a translation alone ties nothing",
                vec![
                    vec![(alpha, US), (shared, CN)],
                    vec![("ベータ", JA), (shared, CN)],
                ],
                vec![
                    (alpha, "ja-JP", alpha, Some(shared)),
                    ("ベータ", "en-US", "ベータ", Some(shared)),
                    (shared, "zh-CN", shared, None),
                ],
            ),
        ];
        for (case, faces, rows) in cases {
            let owned = |(name, language): (&str, _)| (name.to_string(), language);
            let faces: Vec<Face> = faces
                .into_iter()
                .map(|names| names.into_iter().map(owned).collect())
                .collect();
            let families = in_any_order(&faces);
            for (listed, tag, label, note) in rows {
                let shown = families.get(listed).map_or_else(
                    || (listed.into(), None),
                    |family| super::shown(&listed.into(), family, tag),
                );
                let wanted = (label.into(), note.map(SharedString::from));
                assert_eq!(shown, wanted, "{case}: {listed} in {tag}");
            }
        }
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
