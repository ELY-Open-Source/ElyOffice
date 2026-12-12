//! Recent list persistence, missing-file cleanup and start panel UI.

use std::{
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use ely_gpui_component::primitives::IconName;
use gpui::{
    App, AppContext as _, Context, Entity, FocusHandle, IntoElement, ParentElement as _, Render,
    Styled as _, TestAppContext, VisualTestContext, Window, div,
};

use crate::{Core, Engine, Host, Kind, Load, Recent as _, StartAction, Starting as _, View};

pub(crate) struct Dummy;

impl Engine for Dummy {
    type Worker = ();
    type Doc = ();
    type View = ();
    type Loaded = ();
    type Import = ();

    fn load(_: &mut (), _: Load<()>) -> io::Result<()> {
        unreachable!("no load in dummy tests")
    }

    fn open(
        _: &Arc<Mutex<()>>,
        _: (),
        _: &mut Window,
        _: &mut App,
    ) -> io::Result<((), Entity<()>)> {
        unreachable!("no open in dummy tests")
    }

    fn discard(_: &mut (), _: ()) -> io::Result<()> {
        Ok(())
    }

    fn history(_: &mut (), _: &()) -> io::Result<String> {
        Ok(String::new())
    }

    fn write(_: &mut (), _: &(), _: &Path, _: &str, _: bool) -> io::Result<()> {
        unreachable!("no write in dummy tests")
    }

    fn close(_: &mut (), _: ()) -> io::Result<()> {
        Ok(())
    }

    fn retire(_: &Entity<()>, _: &mut App) -> ely_gpui_component::primitives::Retired {
        Default::default()
    }

    fn settled(_: &()) -> bool {
        true
    }

    fn edited(_: &()) -> u64 {
        0
    }

    fn edit_pending(_: &()) -> bool {
        false
    }

    fn focus(_: &()) -> FocusHandle {
        unreachable!("no view focus in dummy tests")
    }

    fn saved(_: &Entity<()>, _: &str, _: &mut App) {}

    fn restart(_: ely_platform::AppId, _: &mut ()) -> io::Result<()> {
        Ok(())
    }

    fn watch<H: Host<Engine = Self>>(
        _: &Entity<()>,
        _: &mut Context<H>,
        _: impl Fn(&mut H, &Entity<()>, bool, &mut Context<H>) + 'static,
        _: impl Fn(&mut H, &str, &mut Context<H>) + 'static,
    ) -> Vec<gpui::Subscription> {
        Vec::new()
    }
}

pub(crate) struct Stub {
    pub(crate) core: Core<Self>,
    pub(crate) created: usize,
    pub(crate) opened: Vec<PathBuf>,
}

impl Host for Stub {
    type Extra = ();
    type Engine = Dummy;
    const KIND: Kind = Kind {
        app: ely_platform::AppId::Doc,
        kept: &["docx"],
        save_as: &["docx"],
        macros: None,
    };

    fn core(&self) -> &Core<Self> {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core<Self> {
        &mut self.core
    }

    fn observed(&mut self, _: u64, _: &Entity<View<Self>>, _: &mut Context<Self>) {}

    fn open_recent_path(&mut self, path: PathBuf, _: &mut Context<Self>) {
        self.opened.push(path);
    }
}

impl Render for Stub {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.weak_entity();
        let actions = vec![StartAction {
            id: "stub-new-blank".into(),
            // Long, as French names are.
            label: "Nouveau à partir d’un fichier modèle".into(),
            detail: "Une lettre avec l’adresse, la date et la formule de politesse".into(),
            icon: IconName::FilePlus,
            primary: true,
            run: Box::new(move |_, cx| {
                this.update(cx, |stub, cx| {
                    stub.created += 1;
                    cx.notify();
                })
                .ok();
            }),
        }];
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.home_button(cx))
            .child(div().flex_1().min_h_0().child(self.start_body(
                "stub-empty",
                IconName::FileText,
                actions,
                cx,
            )))
    }
}

fn settle(cx: &TestAppContext, done: impl Fn(&App) -> bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        cx.executor().run_until_parked();
        if cx.update(|app| done(app)) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("recent state never settled");
}

#[gpui::test]
fn recent_list_records_shares_forgets_and_clears(cx: &mut TestAppContext) {
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        ely_ui::i18n::install_as("en-US", cx);
    });
    let dir = tempfile::tempdir().expect("a temp dir");
    let a = dir.path().join("alpha.docx");
    let b = dir.path().join("beta.docx");
    std::fs::write(&a, b"a").expect("writes a");
    std::fs::write(&b, b"b").expect("writes b");
    let recent_file = dir.path().join("recent.json");

    let first = cx.new(|cx| Stub {
        core: Core::new(Arc::new(Mutex::new(())), None, dir.path().to_path_buf(), cx),
        created: 0,
        opened: Vec::new(),
    });
    let second = cx.new(|cx| Stub {
        core: Core::joined(cx).expect("joined"),
        created: 0,
        opened: Vec::new(),
    });

    first.update(cx, |stub, cx| {
        stub.start_recent_at(recent_file.clone(), cx);
        stub.remember_recent(&a, cx);
        stub.remember_recent(&b, cx);
    });
    let real_a = dunce::canonicalize(&a).expect("real a");
    let real_b = dunce::canonicalize(&b).expect("real b");
    settle(cx, |app| {
        second.read(app).recent_files() == vec![real_b.clone(), real_a.clone()]
    });

    second.update(cx, |stub, cx| stub.forget_recent(&real_b, |_, _, _| {}, cx));
    settle(cx, |app| {
        first.read(app).recent_files() == vec![real_a.clone()]
    });

    let missing = io::Error::new(io::ErrorKind::NotFound, "gone");
    first.update(cx, |stub, cx| stub.failed_path(&real_a, &missing, cx));
    settle(cx, |app| first.read(app).recent_files().is_empty());

    first.update(cx, |stub, cx| stub.remember_recent(&a, cx));
    settle(cx, |app| {
        first.read(app).recent_files() == vec![real_a.clone()]
    });
    first.update(cx, |stub, cx| {
        stub.clear_recent(cx);
        stub.remember_recent(&b, cx);
    });
    // Quitting at once still writes both, in order.
    cx.update(ely_ui::draining::quit);
    assert_eq!(cx.quit_requests(), 0, "the quit waits for the writes");
    cx.executor().run_until_parked();
    assert_eq!(cx.quit_requests(), 1, "then it quits");
    assert_eq!(
        ely_files::recent::recent(&recent_file).expect("reads"),
        vec![real_b]
    );
}

#[gpui::test]
fn start_panel_creates_and_clears_from_clicks(cx: &mut TestAppContext) {
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        ely_ui::i18n::install_as("en-US", cx);
    });
    let dir = tempfile::tempdir().expect("a temp dir");
    let file = dir.path().join("notes.docx");
    std::fs::write(&file, b"notes").expect("writes notes");
    let recent_file = dir.path().join("recent.json");

    let window = cx.add_window(|_, cx| {
        let mut stub = Stub {
            core: Core::new(Arc::new(Mutex::new(())), None, dir.path().to_path_buf(), cx),
            created: 0,
            opened: Vec::new(),
        };
        stub.start_recent_at(recent_file.clone(), cx);
        stub.remember_recent(&file, cx);
        stub
    });
    let stub = window.root(cx).expect("root");
    settle(cx, |app| !stub.read(app).recent_files().is_empty());

    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(gpui::size(gpui::px(960.0), gpui::px(640.0)));
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();

    assert!(
        vcx.debug_bounds("office-start-panel").is_some(),
        "start panel draws"
    );
    assert!(
        vcx.debug_bounds("office-recent-list").is_some(),
        "recent list draws"
    );
    let blank = vcx.debug_bounds("stub-new-blank").expect("blank card");
    assert_eq!(blank.size.width, gpui::px(164.0), "cards keep their width");
    let name = vcx.debug_bounds("stub-new-blank-label").expect("its name");
    assert!(
        name.size.height > gpui::px(30.0),
        "a long name wraps onto lines: {name:?}"
    );
    assert!(
        name.right() <= blank.right(),
        "and stays inside the card: {name:?} {blank:?}"
    );
    vcx.simulate_click(blank.center(), gpui::Modifiers::none());
    vcx.run_until_parked();
    assert_eq!(stub.read_with(&vcx, |stub, _| stub.created), 1);

    let clear = vcx
        .debug_bounds("office-clear-recent")
        .expect("clear button");
    vcx.simulate_click(clear.center(), gpui::Modifiers::none());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        vcx.run_until_parked();
        if stub.read_with(&vcx, |stub, _| stub.recent_files().is_empty()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(stub.read_with(&vcx, |stub, _| stub.recent_files().is_empty()));
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("office-recent-list").is_none(),
        "the list goes"
    );
    assert!(
        vcx.debug_bounds("office-start-open").is_some(),
        "the empty state offers Open"
    );
}

#[cfg(unix)]
#[gpui::test]
fn a_linked_text_keeps_the_name_it_was_opened_by(cx: &mut TestAppContext) {
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        ely_ui::i18n::install_as("en-US", cx);
    });
    let dir = tempfile::tempdir().expect("a temp dir");
    std::fs::write(dir.path().join("rows.dat"), b"a,b").expect("writes");
    let link = dir.path().join("rows.csv");
    std::os::unix::fs::symlink(dir.path().join("rows.dat"), &link).expect("links");
    let stub = cx.new(|cx| Stub {
        core: Core::new(Arc::new(Mutex::new(())), None, dir.path().to_path_buf(), cx),
        created: 0,
        opened: Vec::new(),
    });
    stub.update(cx, |stub, cx| {
        stub.start_recent_at(dir.path().join("recent.json"), cx);
        stub.remember_recent(&link, cx);
    });
    let named = dunce::canonicalize(dir.path())
        .expect("the folder")
        .join("rows.csv");
    settle(cx, |app| {
        stub.read(app).recent_files() == vec![named.clone()]
    });
}
