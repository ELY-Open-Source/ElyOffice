use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use gpui::TestAppContext;

use super::{Kept, follow_kept, test_worker};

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
