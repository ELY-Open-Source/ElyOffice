use super::{EN_MODULES, catalogs, resolve, zh_tw};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn traditional_tags_select_traditional_chinese() {
    for tag in ["zh-TW", "zh_TW.UTF-8", "ZH-tw", "zh-HK", "zh_HK.Big5", "zh-MO", "zh-Hant", "zh-Hant-HK"] {
        assert_eq!(resolve(tag), "zh-TW", "{tag}");
    }
    for tag in ["zh", "zh-CN", "zh-SG", "zh-Hans", "zh-Hans-HK"] {
        assert_eq!(resolve(tag), "zh-CN", "{tag}");
    }
}

fn arguments(message: &str) -> BTreeSet<&str> {
    message
        .split('{')
        .skip(1)
        .map(|part| part.split_once('}').expect("closed argument").0)
        .collect()
}

#[test]
fn traditional_chinese_translates_every_module_once_with_its_arguments() {
    for (english, chinese) in EN_MODULES.iter().zip(zh_tw::ZH_TW) {
        let source: BTreeSet<_> = english.iter().map(|(key, _)| *key).collect();
        let translated: BTreeSet<_> = chinese.iter().map(|(key, _)| *key).collect();
        assert_eq!(source, translated, "a module's keys");
    }
    let [en, _, _, _, _, _, _, traditional, _] = catalogs();
    let tw: BTreeMap<_, _> = traditional.iter().copied().collect();
    assert_eq!(tw.len(), traditional.len(), "duplicate Traditional Chinese key");
    for (key, english) in en {
        assert_eq!(arguments(english), arguments(tw[key]), "{key}");
        assert!(!tw[key].trim().is_empty(), "{key}");
    }
}

#[gpui::test]
fn traditional_chinese_catalog_renders_menus_counts_and_kernel_text(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        super::install_as("zh-TW", cx);
        assert_eq!(super::text(cx, "command.file.save_as", &[]), "另存新檔…");
        assert_eq!(super::text(cx, "menu.edit", &[]), "編輯");
        assert_eq!(super::text(cx, "settings.paper.letter", &[]), super::text(cx, "doc.paper.letter", &[]));
        assert_eq!(super::word_count(cx, 1, 1, None), "1 字，1 字元");
        assert_eq!(super::word_count(cx, 2, 3, Some(1)), "已選 1 / 2 字");
        assert_eq!(super::text(cx, "table.error.div_zero", &[]), "錯誤：除以零");
        assert_eq!(super::text(cx, "table.style.accent1", &[]), "輔色 1");
        assert_eq!(super::text(cx, "table.figure.sum", &[("value", "6")]), "加總 6");
        assert_eq!(super::text(cx, "show.layout.19", &[]), "只有標題");
        assert_eq!(super::text(cx, "show.effect.start.click", &[]), "按一下時");
        assert_eq!(super::text(cx, "mark.block.code", &[]), "程式碼區塊");
        assert_eq!(ely_gpui_component::i18n::text(cx, "find.replace_all", &[]), "全部替換");
    });
}
