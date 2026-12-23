//! The preview's settings, and its way to the printer.

use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use ely_platform::{
    print::{Abilities, pages::Subset},
    settings::Sides,
};
use gpui::{
    App, Context, Entity, IntoElement, Modifiers, ParentElement as _, Render, Styled as _,
    TestAppContext, VisualTestContext, Window, div, px, size,
};

use super::{Panel, draw::set as change, panel::Way, show};
use crate::{
    Dialog,
    dialogs::Dialogs as _,
    shared::tests::{Pane, panes},
};

/// The host's dialog alone, drawn in a window.
struct Whole(Entity<Pane>);

impl Render for Whole {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dialog = self.0.update(cx, |pane, cx| pane.core_dialog(cx));
        div().size_full().children(dialog)
    }
}

fn settle(cx: &mut VisualTestContext, done: impl Fn(&App) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        if cx.update(|_, app| done(app)) {
            return;
        }
        assert!(Instant::now() < deadline, "the preview never settled");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// A two-page preview in its window, its printer answered.
fn shown(
    dir: &Path,
    cx: &mut TestAppContext,
) -> (Entity<Pane>, Entity<Panel>, PathBuf, VisualTestContext) {
    let [pane, _] = panes(dir, cx);
    cx.update(ely_ui::settings::install_defaults);
    let window = cx.add_window(|_, _| Whole(pane.clone()));
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    let sizes = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/pdf/sizes.pdf");
    let pdf = dir.join("print.pdf");
    std::fs::copy(sizes, &pdf).expect("the print copy");
    pane.update(&mut cx, |_, cx| show(pdf.clone(), cx));
    settle(
        &mut cx,
        |app| matches!(&pane.read(app).core.dialog, Some(Dialog::Print { panel }) if panel.read(app).ready(app)),
    );
    let panel = pane.read_with(&cx, |pane, _| match &pane.core.dialog {
        Some(Dialog::Print { panel }) => panel.clone(),
        _ => unreachable!("just shown"),
    });
    (pane, panel, pdf, cx)
}

fn click(cx: &mut VisualTestContext, name: &'static str) {
    let at = cx.debug_bounds(name).expect("the button").center();
    cx.simulate_click(at, Modifiers::none());
}

#[test]
fn the_settings_decide_what_prints() {
    let dir = tempfile::tempdir().expect("a folder");
    let cx = &mut TestAppContext::single();
    let (_, panel, _, mut cx) = shown(dir.path(), cx);
    let cx = &mut cx;
    let able = |two_sided, both, copies| {
        Some(Ok(Abilities {
            two_sided,
            both,
            copies,
        }))
    };
    let order =
        |cx: &mut VisualTestContext, way| panel.read_with(cx, |panel, app| panel.order(way, app));
    panel.update(cx, |panel, cx| {
        panel.able = able(true, false, 5);
        panel.copies = 9;
        panel.set_sides(Sides::Long);
        cx.notify();
    });
    let set = order(cx, Way::Straight).expect("ready");
    assert_eq!(
        (set.pages, set.sides, set.copies),
        (vec![0, 1], Sides::Long, 5)
    );
    assert!(panel.read_with(cx, |panel, _| panel.both()), "one sheet");
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("print-sheet-1").is_some(),
        "both pages show"
    );
    // Five copies of one sheet; a job sent holds them.
    let sheets = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
        cx.debug_bounds("print-count 2 5").is_some()
    };
    assert!(sheets(cx), "every copy's sheets count");
    panel.update(cx, |panel, cx| panel.hold(true, cx));
    cx.update(|_, app| change(&panel, app, |panel| panel.subset = Subset::Even));
    assert_eq!(panel.read_with(cx, |panel, _| panel.subset), Subset::All);
    assert!(order(cx, Way::Straight).is_none(), "one job at a time");
    panel.update(cx, |panel, cx| panel.hold(false, cx));
    // Odd pages print on one side whatever the setting.
    panel.update(cx, |panel, cx| {
        panel.subset = Subset::Odd;
        cx.notify();
    });
    let set = order(cx, Way::Straight).expect("ready");
    assert_eq!((set.pages, set.sides), (vec![0], Sides::One));
    let set = order(cx, Way::Dialog).expect("ready");
    assert_eq!(set.pages, [0, 1], "the dialog's own pages come first");
    cx.run_until_parked();
    assert!(cx.debug_bounds("print-sheet-0").is_some());
    assert!(cx.debug_bounds("print-sheet-1").is_none(), "page two left");
    // Page two is not odd: nothing to print.
    panel.update(cx, |panel, cx| {
        panel.ranged = true;
        cx.notify();
    });
    cx.run_until_parked();
    assert!(order(cx, Way::Straight).is_none(), "no range typed yet");
    let field = cx.update(|window, cx| panel.update(cx, |panel, cx| panel.field(window, cx)));
    field.update(cx, |field, cx| field.set_text("2", cx));
    assert!(order(cx, Way::Straight).is_none(), "page two is even");
    panel.update(cx, |panel, _| panel.subset = Subset::All);
    let set = order(cx, Way::Straight).expect("ready");
    assert_eq!((set.pages, set.sides), (vec![1], Sides::Long), "it is back");
    // A short window scrolls the settings, not the buttons.
    panel.update(cx, |panel, cx| {
        panel.said = Some("Printing failed".into());
        cx.notify();
    });
    cx.simulate_resize(size(px(700.0), px(420.0)));
    cx.run_until_parked();
    let at = |cx: &mut VisualTestContext, name| cx.debug_bounds(name).expect("drawn");
    let (said, cancel) = (at(cx, "print.said"), at(cx, "print.cancel"));
    assert!(said.top() > px(0.0) && said.bottom() < cancel.top());
    assert!(cancel.bottom() < px(420.0), "{cancel:?}");
    // An answer without its printer readies nothing.
    let was = panel.update(cx, |panel, _| panel.printer.take());
    assert!(!panel.read_with(cx, |panel, app| panel.ready(app)));
    panel.update(cx, |panel, _| panel.printer = was);
    // Nor one from before the printers are read again.
    panel.update(cx, |panel, _| panel.listing = true);
    assert!(!panel.read_with(cx, |panel, app| panel.ready(app)));
    panel.update(cx, |panel, _| panel.listing = false);
    // A one-sided printer prints one side.
    panel.update(cx, |panel, _| panel.able = able(false, false, 1));
    let set = order(cx, Way::Straight).expect("ready");
    assert_eq!((set.sides, set.copies), (Sides::One, 1));
    // The printer's own setting may be both sides.
    panel.update(cx, |panel, _| {
        panel.set_sides(Sides::Printer);
        panel.able = able(true, true, 1);
        assert!(panel.both() && panel.sides() == Sides::Printer);
    });
}

#[test]
fn a_print_that_cannot_begin_stays_and_one_that_does_closes() {
    let dir = tempfile::tempdir().expect("a folder");
    let cx = &mut TestAppContext::single();
    let (pane, panel, pdf, mut cx) = shown(dir.path(), cx);
    let cx = &mut cx;
    // The printer went between its answer and the click.
    let (was, _) = panel.update(cx, |panel, cx| {
        let was = panel.printer.replace("no such printer".into());
        cx.notify();
        (was, ())
    });
    cx.run_until_parked();
    click(cx, "print.print");
    settle(cx, |app| {
        let panel = panel.read(app);
        panel.said.is_some() && panel.ready(app)
    });
    panel.read_with(cx, |panel, _| {
        assert_eq!(panel.printer, was, "an installed printer again");
    });
    assert!(pdf.exists(), "the copy waits for the next try");
    let job = dir.path().join("job.pdf");
    // The file printer writes the job; no dialog asks.
    unsafe { std::env::set_var("ELY_PRINT_TO", &job) };
    panel.update(cx, |panel, cx| {
        panel.subset = Subset::Even;
        cx.notify();
    });
    drop(panel);
    cx.run_until_parked();
    click(cx, "print.print");
    settle(cx, |app| {
        pane.read(app).core.dialog.is_none()
            && !pdf.exists()
            && !pdf.with_extension("pages").exists()
    });
    let written = std::fs::read(&job).expect("the job");
    assert!(written.starts_with(b"%PDF"), "printed");
}

#[test]
fn a_cancelled_preview_leaves_no_copy() {
    let dir = tempfile::tempdir().expect("a folder");
    let cx = &mut TestAppContext::single();
    let (pane, panel, pdf, mut cx) = shown(dir.path(), cx);
    let pictures = pdf.with_extension("pages");
    assert!(pdf.exists() && pictures.exists());
    let fate = panel.read_with(&cx, |panel, _| panel.fate());
    drop(panel);
    click(&mut cx, "print.cancel");
    settle(&mut cx, |app| {
        pane.read(app).core.dialog.is_none() && !pdf.exists() && !pictures.exists()
    });
    assert!(
        fate.left() && !fate.begin(),
        "a job still preparing never begins"
    );
}

#[test]
fn pages_on_other_paper_ask_the_printer_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let cx = &mut TestAppContext::single();
    let (_, panel, _, mut cx) = shown(dir.path(), cx);
    let cx = &mut cx;
    // Page two becomes A5; both pages still need Letter.
    panel.update(cx, |panel, _| panel.sizes[1] = (420.0, 595.0));
    let pick = |cx: &mut VisualTestContext, subset| {
        cx.update(|_, app| change(&panel, app, |panel| panel.subset = subset));
        panel.read_with(cx, |panel, app| panel.ready(app))
    };
    assert!(pick(cx, Subset::Odd), "the same paper keeps its answer");
    assert!(!pick(cx, Subset::Even), "A5 is asked about first");
    settle(cx, |app| panel.read(app).ready(app));
    assert!(pick(cx, Subset::Even), "asked once");
}
