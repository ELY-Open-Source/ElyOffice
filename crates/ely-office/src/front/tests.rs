use std::sync::{Arc, Mutex};

use gpui::{AppContext as _, Context, Entity, TestAppContext};

use crate::{Core, Tab, recent::tests::Stub};

fn stub(cx: &mut TestAppContext, dir: &std::path::Path) -> Entity<Stub> {
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        ely_ui::i18n::install_as("en-US", cx);
    });
    cx.new(|cx| Stub {
        core: Core::new(Arc::new(Mutex::new(())), None, dir.to_path_buf(), cx),
        created: 0,
        opened: Vec::new(),
    })
}

/// Lands load `id` as `loaded` does.
fn land(stub: &mut Stub, id: u64, cx: &mut Context<Stub>) {
    let front = stub.core.takes_front(id);
    stub.core.tabs.push(Tab {
        id,
        view: cx.new(|_| ()),
        doc: (),
        session: ely_files::Session::new_file(),
        registry: None,
        name: "tab".into(),
        modified: false,
        risk: None,
        links: Default::default(),
        parts: Vec::new(),
        work: std::path::PathBuf::new(),
        exporting: false,
        pausing: 0,
        reopen: false,
        extra: (),
        watching: Vec::new(),
        busy: Default::default(),
    });
    if front {
        stub.core.landed_front(id);
    }
}

#[gpui::test]
fn a_copy_reserved_first_lands_behind_the_file_asked_later(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let stub = stub(cx, dir.path());
    stub.update(cx, |stub, cx| {
        // File 2 was asked during copy 1's restore.
        stub.core.asked_front(2);
        stub.core.asked_recovered(1);
        land(stub, 1, cx);
        assert_eq!(stub.core.active, None);
        land(stub, 2, cx);
        assert_eq!(stub.core.active, Some(2));
    });
}

#[gpui::test]
fn another_tab_closing_keeps_the_file_asked_pending(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let stub = stub(cx, dir.path());
    stub.update(cx, |stub, cx| {
        stub.core.asked_front(0);
        stub.core.asked_recovered(1);
        stub.core.asked_recovered(2);
        land(stub, 1, cx);
        land(stub, 2, cx);
        stub.core.tabs.retain(|tab| tab.id != 2);
        stub.core.closed_front(2);
        assert_eq!(stub.core.active, None);
        assert_eq!(stub.core.front, Some(0));
    });
}

#[gpui::test]
fn the_file_asked_leaving_brings_a_hidden_copy_forward(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let stub = stub(cx, dir.path());
    stub.update(cx, |stub, cx| {
        stub.core.asked_front(0);
        stub.core.asked_recovered(1);
        land(stub, 1, cx);
        assert!(stub.core.failed_front(0));
        assert_eq!(stub.core.active, Some(1));
        // Closed or dropped while loading, the same.
        stub.core.set_active(None);
        stub.core.asked_front(2);
        stub.core.closed_front(2);
        assert_eq!(stub.core.active, Some(1));
    });
}

#[gpui::test]
fn of_two_copies_the_first_takes_the_front(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let stub = stub(cx, dir.path());
    stub.update(cx, |stub, cx| {
        stub.core.asked_recovered(1);
        stub.core.asked_recovered(2);
        land(stub, 2, cx);
        assert_eq!(stub.core.active, None);
        land(stub, 1, cx);
        assert_eq!(stub.core.active, Some(1));
    });
}

#[gpui::test]
fn a_copy_asked_first_yields_to_a_file_opened_while_it_loads(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let stub = stub(cx, dir.path());
    stub.update(cx, |stub, cx| {
        stub.core.asked_recovered(1);
        assert_eq!(stub.core.front, Some(1));
        stub.core.asked_front(2);
        land(stub, 1, cx);
        assert_eq!(stub.core.active, None);
        land(stub, 2, cx);
        assert_eq!(stub.core.active, Some(2));
    });
}
