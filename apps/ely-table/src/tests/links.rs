//! Clicked links and closed kernel dialogs reach the user.

use std::path::Path;

use ely_gpui_component::primitives::Severity;

use super::*;

#[test]
fn links_jump_ask_or_refuse_and_dialogs_say_why() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    // More toasts than shown: the oldest leave by the theme.
    cx.update(ely_gpui_component::init_for_tests);
    // The window's toasts live on its root.
    let root = window
        .update(&mut cx, |_, window, cx| {
            let root = ely_ui::document_root(
                ely_platform::AppId::Table,
                book.clone().into(),
                &ely_ui::commands::FILE,
                Vec::new(),
                window,
                cx,
            );
            book.update(cx, |book, _| book.core.root = root.downgrade());
            root
        })
        .expect("the window");
    // A copy: the kernel locks what it opens.
    let path = dir.path().join("links.xlsx");
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/table/links.xlsx");
    std::fs::copy(fixture, &path).expect("copies");
    update(&mut cx, &book, |book, cx| book.open_file(path.clone(), cx));
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.sheets.list.len() == 2)
    });
    let view = cx.update(|app| book.read(app).active_tab().expect("the tab").view.clone());
    let toasted = |app: &gpui::App, want: &str| {
        root.read(app)
            .toasts(app)
            .iter()
            .any(|(text, severity)| *severity == Some(Severity::Danger) && text.as_ref() == want)
    };
    view.update(&mut cx, |_, cx| {
        cx.emit(ely_lok::Linked("#'历史严重违法失信'.B2".into()))
    });
    settle(&cx, |app| {
        let tab = book.read(app).active_tab().expect("the tab");
        tab.extra.sheets.current == 1 && tab.view.read(app).cell().address == "B2"
    });
    let script = "vnd.sun.star.script:Standard.Module1.Main?language=Basic";
    view.update(&mut cx, |_, cx| cx.emit(ely_lok::Linked(script.into())));
    settle(&cx, |app| {
        toasted(app, &ely_office::text(app, "office.link.refused", &[]))
    });
    // #234: a file beside the document opens once confirmed.
    update(&mut cx, &book, |book, _| book.core.opener = record);
    std::fs::create_dir(dir.path().join("附件")).expect("the folder");
    let clip = dir.path().join("附件/clip.mp4");
    std::fs::write(&clip, b"not really").expect("writes");
    let real = std::fs::canonicalize(&clip).expect("there");
    let asked = |app: &gpui::App| {
        let dialog = book.read(app).core.dialog.as_ref();
        dialog.and_then(|dialog| dialog.outside().cloned())
    };
    let shown = cx.add_window(|_, _| Shown(book.clone()));
    let mut shown = gpui::VisualTestContext::from_window(shown.into(), &cx);
    let mut press = |cx: &mut TestAppContext, which: &'static str| {
        shown.update(|window, _| window.refresh());
        shown.run_until_parked();
        let bounds = shown.debug_bounds(which).expect("the button is drawn");
        shown.simulate_click(bounds.center(), gpui::Modifiers::none());
        shown.run_until_parked();
        cx.run_until_parked();
    };
    let click = |cx: &mut TestAppContext| {
        let link = ely_lok::file_url(&clip);
        view.update(cx, |_, cx| cx.emit(ely_lok::Linked(link)));
        settle(cx, |app| asked(app).is_some());
    };
    click(&mut cx);
    press(&mut cx, "office-outside-cancel");
    assert!(cx.update(|app| asked(app)).is_none(), "Cancel closes it");
    assert!(opened().is_empty(), "Cancel opens nothing");
    click(&mut cx);
    assert!(opened().is_empty(), "nothing opens before the answer");
    press(&mut cx, "office-outside-open");
    settle(&cx, |_| !opened().is_empty());
    let first = opened();
    assert_eq!(first.len(), 1);
    assert_eq!(std::fs::canonicalize(&first[0]).expect("there"), real);
    // Pointed elsewhere after the question: nothing opens.
    let other = dir.path().join("附件/other.mp4");
    std::fs::write(&other, b"not this").expect("writes");
    let alias = dir.path().join("附件/alias.mp4");
    if symlink(&clip, &alias) {
        let link = ely_lok::file_url(&alias);
        view.update(&mut cx, |_, cx| cx.emit(ely_lok::Linked(link)));
        settle(&cx, |app| asked(app).is_some());
        std::fs::remove_file(&alias).expect("removes");
        assert!(symlink(&other, &alias), "links again");
        press(&mut cx, "office-outside-open");
        let changed =
            cx.update(|app| ely_office::text(app, "office.link.failed", &[("name", "clip.mp4")]));
        settle(&cx, |app| toasted(app, &changed));
        assert_eq!(opened().len(), 1, "a retargeted link never opens");
    } else {
        eprintln!("SKIP: no symbolic links here");
    }
    // Gone between the question and the answer: nothing opens.
    click(&mut cx);
    std::fs::remove_file(&clip).expect("removes");
    press(&mut cx, "office-outside-open");
    let gone =
        cx.update(|app| ely_office::text(app, "office.link.missing", &[("name", "clip.mp4")]));
    settle(&cx, |app| toasted(app, &gone));
    assert_eq!(opened().len(), 1, "a vanished file never opens");
    // The system refuses: the toast names this file.
    let third = dir.path().join("附件/third.mp4");
    std::fs::write(&third, b"not really").expect("writes");
    update(&mut cx, &book, |book, _| book.core.opener = refuse);
    let link = ely_lok::file_url(&third);
    view.update(&mut cx, |_, cx| cx.emit(ely_lok::Linked(link)));
    settle(&cx, |app| asked(app).is_some());
    press(&mut cx, "office-outside-open");
    let failed =
        cx.update(|app| ely_office::text(app, "office.link.failed", &[("name", "third.mp4")]));
    settle(&cx, |app| toasted(app, &failed));
    let shut = [
        (
            "file://server/share/clip.mp4",
            "office.link.elsewhere",
            None,
        ),
        (
            "file:///C:/no/such/视频.mp4",
            "office.link.missing",
            Some("视频.mp4"),
        ),
        ("file:///C:/setup.exe", "office.link.program", None),
    ];
    for (link, key, name) in shut {
        // Off Windows a drive path is missing or a share.
        if cfg!(not(windows)) && link.contains("C:") {
            continue;
        }
        view.update(&mut cx, |_, cx| cx.emit(ely_lok::Linked(link.into())));
        let said = cx.update(|app| {
            let name = name.map(|name| ("name", name));
            ely_office::text(app, key, name.as_slice())
        });
        settle(&cx, |app| toasted(app, &said));
        assert!(cx.update(|app| asked(app)).is_none(), "{link} asks nothing");
    }
    assert_eq!(opened().len(), 1, "nothing else opened");
    let closed = ely_lok::Closed {
        title: "Information".into(),
        body: "Invalid range".into(),
    };
    view.update(&mut cx, |_, cx| cx.emit(closed));
    settle(&cx, |app| {
        let said = ely_office::text(
            app,
            "office.error.dialog_said",
            &[("title", "Information"), ("body", "Invalid range")],
        );
        toasted(app, &said)
    });
}

/// The files the test's opener was handed.
static OPENED: std::sync::Mutex<Vec<std::path::PathBuf>> = std::sync::Mutex::new(Vec::new());

fn record(path: &Path) -> std::io::Result<()> {
    OPENED.lock().expect("the record").push(path.to_path_buf());
    Ok(())
}

/// A symbolic link at `alias`; false where links are barred.
fn symlink(target: &Path, alias: &Path) -> bool {
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, alias);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(target, alias);
    made.is_ok()
}

fn refuse(_: &Path) -> std::io::Result<()> {
    Err(std::io::Error::other("no app for it"))
}

fn opened() -> Vec<std::path::PathBuf> {
    OPENED.lock().expect("the record").clone()
}

/// The book's shell dialog, drawn alone.
struct Shown(Entity<Book>);

impl gpui::Render for Shown {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement as _, Styled as _};
        let dialog = self.0.update(cx, |book, cx| book.core_dialog(cx));
        gpui::div().size_full().children(dialog)
    }
}
