use serde_json::json;

use super::{Store, VERSION};

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("ElyOffice").join("settings.json"));
    (dir, store)
}

#[test]
fn an_absent_file_is_empty_and_a_write_makes_it_versioned() {
    let (_dir, store) = store();
    assert!(store.read().unwrap().is_empty());
    store.set("appearance", json!("dark")).unwrap();
    let read = store.read().unwrap();
    assert_eq!(read["appearance"], "dark");
    assert_eq!(read["version"], VERSION);
}

#[test]
fn a_write_keeps_fields_another_app_wrote() {
    let (_dir, store) = store();
    std::fs::create_dir_all(store.path().parent().unwrap()).unwrap();
    std::fs::write(
        store.path(),
        r#"{"version":1,"later":{"kept":true},"language":"en"}"#,
    )
    .unwrap();
    store.set("language", json!("zh-CN")).unwrap();
    let read = store.read().unwrap();
    assert_eq!(read["language"], "zh-CN");
    assert_eq!(read["later"], json!({"kept": true}), "unknown fields stay");
}

#[test]
fn two_writers_at_once_lose_nothing() {
    let (_dir, store) = store();
    let writers: Vec<_> = (0..8)
        .map(|n| {
            let store = store.clone();
            std::thread::spawn(move || store.set(&format!("field{n}"), json!(n)).unwrap())
        })
        .collect();
    for writer in writers {
        writer.join().unwrap();
    }
    let read = store.read().unwrap();
    assert!((0..8).all(|n| read[&format!("field{n}")] == n), "{read:?}");
}

#[test]
fn a_newer_or_broken_file_is_refused_and_left_alone() {
    let (_dir, store) = store();
    std::fs::create_dir_all(store.path().parent().unwrap()).unwrap();
    for text in [r#"{"version":2}"#, r#"{"version":"1"}"#, "[1]", "{"] {
        std::fs::write(store.path(), text).unwrap();
        assert!(store.read().is_err(), "{text} is refused");
        assert!(
            store.set("language", json!("en")).is_err(),
            "{text} is not overwritten"
        );
        assert_eq!(std::fs::read_to_string(store.path()).unwrap(), text);
    }
}

#[test]
fn shared_fields_type_strictly_and_default_when_absent() {
    use super::{Appearance, Language, Motion, Shared};
    let fields = |text: &str| serde_json::from_str::<serde_json::Map<_, _>>(text).unwrap();
    assert_eq!(
        Shared::from_fields(&fields("{}")).unwrap(),
        Shared::default()
    );
    let read = Shared::from_fields(&fields(
        r#"{"appearance":"dark","language":"zh-CN","motion":"reduce","omarchy_sync":false,"author":" Ana ","check_updates":true,"always_scrollbars":true}"#,
    ))
    .unwrap();
    assert!(
        read.check_updates && !Shared::default().check_updates,
        "asked for, never by default"
    );
    assert!(
        read.always_scrollbars && !Shared::default().always_scrollbars,
        "chosen, fading by default"
    );
    assert_eq!(
        (
            read.appearance,
            read.language,
            read.motion,
            read.omarchy_sync,
            read.author.as_str()
        ),
        (
            Appearance::Dark,
            Language::Listed("zh-CN"),
            Motion::Reduced,
            false,
            "Ana"
        )
    );
    for bad in [
        r#"{"appearance":"blue"}"#,
        r#"{"omarchy_sync":"yes"}"#,
        r#"{"author":3}"#,
        r#"{"check_updates":1}"#,
        r#"{"always_scrollbars":"on"}"#,
    ] {
        assert!(Shared::from_fields(&fields(bad)).is_err(), "{bad}");
    }
}

#[test]
fn the_language_is_system_or_a_listed_tag() {
    use super::{LANGUAGES, Language, Shared};
    let read = |word: &str| {
        Shared::from_fields(&serde_json::from_str(&format!(r#"{{"language":"{word}"}}"#)).unwrap())
            .map(|shared| shared.language)
    };
    assert_eq!(read("system").unwrap(), Language::System);
    assert_eq!(Language::System.word(), "system");
    for (tag, _) in LANGUAGES {
        assert_eq!(read(tag).unwrap(), Language::Listed(tag));
        assert_eq!(Language::Listed(tag).word(), tag);
    }
    for bad in ["en", "zh", "zh-cn", "x-unlisted", ""] {
        assert!(read(bad).is_err(), "{bad}");
    }
    assert!(Shared::from_fields(&serde_json::from_str(r#"{"language":1}"#).unwrap()).is_err());
}

#[test]
fn interface_text_takes_a_family_and_a_size_within_bounds() {
    use super::{Shared, UI_TEXT_SIZES};
    let fields = |text: &str| serde_json::from_str::<serde_json::Map<_, _>>(text).unwrap();
    let default = Shared::default();
    assert_eq!(
        (default.ui_font.as_str(), default.ui_text_size),
        ("", UI_TEXT_SIZES.2)
    );
    let read = Shared::from_fields(&fields(
        r#"{"ui_font":" Noto Sans CJK SC ","ui_text_size":16}"#,
    ))
    .unwrap();
    assert_eq!(
        (read.ui_font.as_str(), read.ui_text_size),
        ("Noto Sans CJK SC", 16)
    );
    assert_eq!(
        Shared::from_fields(&fields(r#"{"ui_text_size":12}"#))
            .unwrap()
            .ui_text_size,
        12
    );
    for bad in [
        r#"{"ui_font":1}"#,
        r#"{"ui_text_size":11}"#,
        r#"{"ui_text_size":17}"#,
        r#"{"ui_text_size":13.5}"#,
        r#"{"ui_text_size":"13"}"#,
    ] {
        assert!(Shared::from_fields(&fields(bad)).is_err(), "{bad}");
    }
}

#[test]
fn the_document_zoom_is_automatic_or_a_listed_percent() {
    use super::{DOC_ZOOMS, DocZoom, Shared};
    let fields = |text: &str| serde_json::from_str::<serde_json::Map<_, _>>(text).unwrap();
    assert_eq!(Shared::default().doc_zoom, DocZoom::Auto);
    assert_eq!(
        Shared::from_fields(&fields(r#"{"doc_zoom":"auto"}"#))
            .unwrap()
            .doc_zoom,
        DocZoom::Auto
    );
    for percent in DOC_ZOOMS {
        let read = Shared::from_fields(&fields(&format!(r#"{{"doc_zoom":{percent}}}"#))).unwrap();
        assert_eq!(read.doc_zoom, DocZoom::Percent(percent));
        assert_eq!(DocZoom::Percent(percent).value(), json!(percent));
    }
    assert_eq!(DocZoom::Auto.value(), json!("auto"));
    for bad in [
        r#"{"doc_zoom":110}"#,
        r#"{"doc_zoom":"fit"}"#,
        r#"{"doc_zoom":true}"#,
        r#"{"doc_zoom":1.5}"#,
    ] {
        assert!(Shared::from_fields(&fields(bad)).is_err(), "{bad}");
    }
}

#[test]
fn two_sided_printing_is_the_printers_unless_chosen() {
    use super::{Shared, Sides, word};
    let fields = |text: &str| serde_json::from_str::<serde_json::Map<_, _>>(text).unwrap();
    assert_eq!(Shared::default().two_sided, Sides::Printer);
    for (sides, stored) in Sides::ALL {
        let read = Shared::from_fields(&fields(&format!(r#"{{"two_sided":"{stored}"}}"#))).unwrap();
        assert_eq!(read.two_sided, sides);
        assert_eq!(word(&Sides::ALL, &sides), stored);
    }
    assert_eq!(
        Sides::ALL.map(|(_, stored)| stored),
        ["printer", "one", "long", "short"]
    );
    for bad in [
        r#"{"two_sided":"both"}"#,
        r#"{"two_sided":true}"#,
        r#"{"two_sided":2}"#,
    ] {
        assert!(Shared::from_fields(&fields(bad)).is_err(), "{bad}");
    }
}

#[test]
fn a_write_overtaken_while_waiting_leaves_the_file() {
    let (_dir, store) = store();
    store.set("author", json!("Ana")).unwrap();
    let held =
        crate::lock::FileLock::take(&store.path().parent().unwrap().join(super::LOCK)).unwrap();
    // Current when the write starts; overtaken only while it waits.
    let current = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let waiting = {
        let (store, current) = (store.clone(), current.clone());
        std::thread::spawn(move || {
            store
                .set_if("author", json!("Bob"), || {
                    current.load(std::sync::atomic::Ordering::SeqCst)
                })
                .unwrap()
        })
    };
    // The write now waits for the file lock.
    std::thread::sleep(std::time::Duration::from_millis(200));
    current.store(false, std::sync::atomic::Ordering::SeqCst);
    drop(held);
    assert!(!waiting.join().unwrap(), "the overtaken write is skipped");
    assert_eq!(store.read().unwrap()["author"], "Ana");
}

#[test]
fn new_paper_follows_the_region_unless_chosen() {
    use super::{Paper, Shared, word};
    let fields = |text: &str| serde_json::from_str::<serde_json::Map<_, _>>(text).unwrap();
    assert_eq!(Shared::default().paper, Paper::Region);
    for (paper, stored) in Paper::ALL {
        assert_eq!(
            Shared::from_fields(&fields(&format!(r#"{{"paper":"{stored}"}}"#)))
                .unwrap()
                .paper,
            paper
        );
        assert_eq!(word(&Paper::ALL, &paper), stored);
    }
    for bad in [r#"{"paper":"A4"}"#, r#"{"paper":"a3"}"#, r#"{"paper":4}"#] {
        assert!(Shared::from_fields(&fields(bad)).is_err(), "{bad}");
    }
}

#[test]
fn the_region_picks_the_paper() {
    use super::Paper;
    use crate::locale::region_of;
    let picks = |tag: &str| Paper::Region.letter(region_of(tag).as_deref());
    assert!(picks("en-US"));
    assert!(picks("en-US@calendar=japanese"), "a keyword keeps the US");
    assert!(!picks("en-u-ca-gregory"), "a calendar is no region");
    assert!(!picks("de-DE"));
    assert!(!picks("en"), "no region, A4");
    assert!(!picks("x-us"), "private use names no region");
    assert!(Paper::Letter.letter(Some("DE")));
    assert!(!Paper::A4.letter(Some("US")));
}

#[test]
fn a_write_replaces_a_file_another_reader_holds_open() {
    let (_dir, store) = store();
    store.set("appearance", json!("light")).unwrap();
    // Readers, indexers and scanners share delete.
    let _reading = std::fs::File::open(store.path()).unwrap();
    store.set("appearance", json!("dark")).unwrap();
    assert_eq!(store.read().unwrap()["appearance"], "dark");
}

#[cfg(windows)]
#[test]
fn a_file_held_without_shared_delete_fails_the_write_visibly() {
    use std::os::windows::fs::OpenOptionsExt;
    let (_dir, store) = store();
    store.set("appearance", json!("light")).unwrap();
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(1 | 2)
        .open(store.path())
        .unwrap();
    let error = store.set("appearance", json!("dark")).unwrap_err();
    assert_eq!(
        error.kind(),
        std::io::ErrorKind::PermissionDenied,
        "{error}"
    );
    drop(held);
    assert_eq!(store.read().unwrap()["appearance"], "light");
    let left: Vec<_> = std::fs::read_dir(store.path().parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(left.len(), 2, "no temporary file stays: {left:?}");
}

#[cfg(unix)]
#[test]
fn a_written_file_stays_private_to_its_user() {
    use std::os::unix::fs::PermissionsExt;
    let (_dir, store) = store();
    store.set("appearance", json!("dark")).unwrap();
    let mode = std::fs::metadata(store.path())
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600, "{mode:o}");
}
