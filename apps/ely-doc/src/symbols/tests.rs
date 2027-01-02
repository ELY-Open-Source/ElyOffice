//! Insert Symbol finds, groups, types and remembers characters (GitHub #287).

use gpui::{
    App, Entity, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext,
    VisualTestContext, Window,
};

use super::{Group, InsertSymbol, RECENT_LIMIT, catalog, record_recent};
use crate::docs::Docs;
use crate::props::bar_tests::{frames, typed};
use crate::tests::{settled, text_of, with_window, written};
use ely_office::prelude::*;

/// A window root that shows the open dialog alone.
struct Shown(Entity<Docs>);

impl Render for Shown {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let dialog = self
            .0
            .update(cx, |docs, cx| docs.dialog_element(window, cx));
        gpui::div().size_full().children(dialog)
    }
}

#[track_caller]
fn click(shown: &mut VisualTestContext, selector: &'static str) {
    frames(shown);
    let bounds = shown
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("no {selector}"));
    shown.simulate_click(bounds.center(), gpui::Modifiers::none());
    frames(shown);
}

fn open(shown: &mut VisualTestContext, docs: &Entity<Docs>) {
    shown.update(|window, app| {
        docs.update(app, |docs, cx| docs.on_symbol(&InsertSymbol, window, cx));
    });
    frames(shown);
}

#[gpui::test]
fn a_name_in_either_language_a_letter_or_a_code_finds_a_symbol(cx: &mut TestAppContext) {
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        ely_ui::i18n::install_as("zh-CN", cx);
        let found = |query: &str| {
            catalog::filtered(Group::All, query, cx)
                .into_iter()
                .collect::<String>()
        };
        assert_eq!(found("").chars().count(), 172, "every symbol is offered");
        for (query, symbols) in [
            ("欧元", "€"),
            (" EURO ", "€"),
            ("章节号", "§"),
            ("section sign", "§"),
            ("≠", "≠"),
            ("Σ", "σΣ"),
            ("ς", "σΣ"),
            ("ı", ""),
            // Unicode reads the micro sign as mu.
            ("µ", "µμΜ"),
            ("u+", ""),
            ("大写字母 西格玛", "Σ"),
            ("small letter sigma", "σ"),
            ("u+00be", "¾"),
            ("00BE", "¾"),
            ("be", "βΒ♫"),
            ("nothing here", ""),
        ] {
            assert_eq!(found(query), symbols, "{query}");
        }
        assert!(catalog::filtered(Group::Math, "euro", cx).is_empty());
        ely_ui::i18n::install_as("de-DE", cx);
        for query in ["GRÖSSER", "GRÖẞER", "größer"] {
            assert_eq!(catalog::filtered(Group::Math, query, cx), ['≥'], "{query}");
        }
        for query in ["GROSSBUCHSTABE PI", "GROẞBUCHSTABE PI"] {
            assert_eq!(catalog::filtered(Group::Greek, query, cx), ['Π'], "{query}");
        }
        assert!(catalog::filtered(Group::Greek, "pı", cx).is_empty());
        ely_ui::i18n::install_as("vi-VN", cx);
        assert_eq!(
            catalog::filtered(Group::All, "nháy đơn", cx),
            ['‹', '›', '‘', '’', '‚']
        );
        assert_eq!(catalog::filtered(Group::All, "fraction", cx).len(), 9);
        ely_ui::i18n::install_as("zh-CN", cx);
        assert_eq!(catalog::tip('€', cx), "欧元符号 (U+20AC)");
        assert_eq!(catalog::tip('Ω', cx), "希腊大写字母 欧米伽 (U+03A9)");
        let named = |symbol: char, cx: &App| {
            let tip = catalog::tip(symbol, cx);
            let code = format!(" (U+{:04X})", symbol as u32);
            tip.strip_suffix(&code)
                .expect("a name and code")
                .to_string()
        };
        for language in [
            "en-US", "zh-CN", "de-DE", "es-ES", "fr-FR", "ja-JP", "ko-KR", "vi-VN",
        ] {
            ely_ui::i18n::install_as("en-US", cx);
            let symbols = catalog::filtered(Group::All, "", cx);
            let english: Vec<_> = symbols.iter().map(|&s| named(s, cx)).collect();
            ely_ui::i18n::install_as(language, cx);
            for (&symbol, english) in symbols.iter().zip(&english) {
                let mut name = named(symbol, cx);
                if ('Α'..='ω').contains(&symbol) {
                    let small: String = symbol
                        .to_lowercase()
                        .map(|small| format!("doc.symbol.name.{:04x}", small as u32))
                        .collect();
                    let letter = ely_ui::i18n::text(cx, &small, &[]);
                    assert!(name.contains(&*letter), "{symbol} in {language}");
                    name = letter.to_string();
                }
                assert!(!name.trim().is_empty(), "{symbol} in {language}");
                assert!(!name.contains("doc.symbol"), "{symbol} in {language}");
                let found = catalog::filtered(Group::All, english, cx);
                assert!(found.contains(&symbol), "{english} in {language}");
            }
        }
    });
}

#[test]
fn the_last_symbols_stay_once_each() {
    let mut recent = Vec::new();
    for symbol in "abcdefghijklmnopk".chars() {
        record_recent(&mut recent, symbol);
    }
    assert_eq!(recent.iter().collect::<String>(), "kponmljihgfe");
    assert_eq!(recent.len(), RECENT_LIMIT);
}

#[test]
fn symbols_are_searched_grouped_and_picked_with_keys_and_mouse() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, _)) = typed(&mut cx, dir.path(), "Price ") else {
        return eprintln!("SKIP: no LOK build");
    };
    let window = cx.add_window(|_, _| Shown(docs.clone()));
    let mut shown = VisualTestContext::from_window(window.into(), &cx);
    shown.update(|window, _| window.activate_window());

    open(&mut shown, &docs);
    let middle = shown.update(|window, _| window.viewport_size().width / 2.0);
    let search = shown.debug_bounds("input-root").expect("the search box");
    assert!(
        (search.center().x - middle).abs() < gpui::px(1.0),
        "the dialog cuts its side off: {search:?} about {middle:?}"
    );
    assert!(shown.debug_bounds("doc-symbol-recent-0 €").is_none());
    shown.simulate_keystrokes("e u r o");
    click(&mut shown, "doc-symbol-0 €");
    assert!(
        cx.update(|app| docs.read(app).dialog.is_none()),
        "a pick closes the dialog"
    );

    open(&mut shown, &docs);
    click(&mut shown, "doc.symbol.currency");
    assert!(
        shown.debug_bounds("doc-symbol-0 €").is_some(),
        "the group alone"
    );
    click(&mut shown, "doc-symbol-1 £");

    open(&mut shown, &docs);
    assert!(shown.debug_bounds("doc-symbol-recent-0 £").is_some());
    click(&mut shown, "doc-symbol-recent-1 €");
    settled(&cx, &docs);
    let recent = cx.update(|app| docs.read(app).recent_symbols.clone());
    assert_eq!(recent, ['€', '£']);

    let path = dir.path().join("symbols.docx");
    let id = cx.update(|app| docs.read(app).active_tab().expect("a tab").id);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx);
    });
    written(&cx, &path, None);
    assert!(
        text_of(&mut cx, &docs, &path).contains("Price €£€"),
        "all three land in order"
    );
}
