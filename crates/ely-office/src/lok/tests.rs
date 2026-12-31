use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use gpui::TestAppContext;

use super::{Kept, Lok, follow_kept, test_worker};
use crate::engine::{Engine as _, Load};

#[test]
fn a_saved_font_pick_reaches_the_running_engine() {
    ely_platform::test_root();
    let Some(install) = ely_lok::test_install() else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let cx = TestAppContext::single();
    let (worker, _stop) = test_worker(&install);
    cx.update(|app| {
        ely_gpui_component::init_for_tests(app);
        ely_ui::settings::install_defaults(app);
        ely_ui::install_theme(app);
        let now = Kept::of(ely_ui::settings::current(app));
        follow_kept(&worker, Arc::new(Mutex::new(now)), app);
    });
    for family in [Some("Liberation Mono"), None] {
        cx.update(|app| ely_ui::settings::fonts::set_pick("Ely Nobody", family, app));
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            cx.run_until_parked();
            let worker = worker.lock().expect("the worker lock");
            if worker.font_picks().get("Ely Nobody").map(String::as_str) == family {
                break;
            }
            drop(worker);
            assert!(Instant::now() < deadline, "{family:?} never reached it");
            cx.executor().advance_clock(Duration::from_millis(20));
        }
    }
}

#[test]
fn a_file_whose_font_bars_editing_is_a_risk() {
    ely_platform::test_root();
    let Some(install) = ely_lok::test_install() else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (worker, _stop) = test_worker(&install);
    let mut worker = worker.lock().expect("the worker lock");
    let office =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/office");
    for (name, risk) in [
        ("font-restricted.odt", Some(crate::Risk::Font)),
        ("font-restricted.docx", Some(crate::Risk::Font)),
        ("font-restricted.ods", Some(crate::Risk::Font)),
        ("font-restricted.odp", Some(crate::Risk::Font)),
        ("font-restricted.pptx", Some(crate::Risk::Font)),
        ("font-free.odt", None),
    ] {
        let loaded = Lok::load(&mut worker, Load::File(&office.join(name), "")).expect(name);
        assert_eq!(Lok::risk(&loaded), risk, "{name}");
        Lok::discard(&mut worker, loaded).expect("closes");
    }
}
