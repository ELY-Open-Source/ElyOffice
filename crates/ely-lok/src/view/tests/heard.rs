//! Inputs wait for the batch holding their events (R27.103).

use super::*;

/// An input is reported once its events arrive.
#[test]
fn an_input_is_reported_once_the_batch_holding_its_events_arrives() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, _) = super::reveal::long_view(&cx, &install);
    cx.update(|app| {
        view.update(app, |view, cx| {
            let heard = view.heard.0;
            let landed = |view: &LokView, heard| {
                let read = Some((view.doc.rev, view.generation, heard));
                super::super::lane::Landed::Input(
                    view.sent,
                    false,
                    None,
                    (Ok(None), read, Ok(None)),
                )
            };
            let edited = |view: &LokView, heard| {
                let read = Some((view.doc.rev, view.generation + 1, heard));
                super::super::lane::Landed::Input(
                    view.sent,
                    false,
                    None,
                    (Ok(None), read, Ok(None)),
                )
            };
            // The answer comes before the batch with its caret.
            view.take_landed(vec![landed(view, heard + 2)], cx);
            assert!(
                !view.reported(view.sent),
                "its events are still on their way"
            );
            let batch = crate::Events {
                seq: heard + 2,
                generation: view.generation,
                ..crate::Events::default()
            };
            view.apply_batch(batch, None, cx);
            assert!(view.reported(view.sent), "the batch holding them arrived");
            let done = view.sent;
            // A jump that moved nothing caused no events.
            view.take_landed(vec![landed(view, view.heard.0)], cx);
            assert!(view.reported(view.sent), "nothing more to wait for");
            // A later input's wait leaves the earlier one reported.
            view.sent += 1;
            view.take_landed(vec![landed(view, view.heard.0 + 3)], cx);
            assert!(view.reported(done), "the earlier input stays reported");
            assert!(
                !view.reported(view.sent),
                "the later one waits for its own events"
            );
            // A later edit's tiles leave it reported.
            view.sent += 1;
            view.take_landed(vec![edited(view, view.heard.0 + 4)], cx);
            assert!(
                view.reported(done),
                "another input's tiles are not this one's"
            );
        })
    });
}
