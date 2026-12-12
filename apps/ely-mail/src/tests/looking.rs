//! Inbox looks tell of new mail between syncs (#223).

use std::time::Duration;

use ely_mail_engine::{Role, Security, Store};
use fake::{Step, expect, send};
use gpui::TestAppContext;

use super::{Keys, account, settle, window_with};
use crate::looking::LOOK;
use crate::mail::Mail;

fn logged_in(mut rest: Vec<Step>) -> Vec<Step> {
    let mut script = vec![
        send("* OK ready\n"),
        expect("{tag} LOGIN \"ann@example.com\" \"pw\""),
        send("{tag} OK done\n"),
        expect("{tag} CAPABILITY"),
        send("* CAPABILITY IMAP4rev1\n{tag} OK caps\n"),
    ];
    script.append(&mut rest);
    script
}

fn examined(exists: u32) -> Vec<Step> {
    vec![
        expect("{tag} EXAMINE \"INBOX\""),
        send(&format!(
            "* {exists} EXISTS\n* OK [UIDVALIDITY 7] v\n* OK [UIDNEXT {}] n\n{{tag}} OK in\n",
            exists + 1
        )),
    ]
}

/// A full sync whose connection stays for `rest`.
fn synced_then(rest: Vec<Step>) -> Vec<Step> {
    let mut script = logged_in(vec![
        expect("{tag} LIST \"\" *"),
        send("* LIST (\\HasNoChildren) \"/\" INBOX\n{tag} OK listed\n"),
    ]);
    script.extend(examined(0));
    script.extend(rest);
    script
}

/// The look that finds one new message.
fn one_new() -> Vec<Step> {
    // The fake sends `\n` as CRLF; the literal counts that.
    let text = "From: b@example.com\nSubject: Hi\n\nhello\n";
    let mut steps = examined(1);
    steps.extend([
        expect("{tag} UID FETCH 1:* (UID FLAGS)"),
        send("* 1 FETCH (UID 1 FLAGS ())\n{tag} OK flags\n"),
        Step::Prefix("{tag} UID SEARCH SINCE ".into()),
        send("* SEARCH 1\n{tag} OK found\n"),
        expect("{tag} UID FETCH 1 (UID BODYSTRUCTURE)"),
        send(
            "* 1 FETCH (UID 1 BODYSTRUCTURE (\"TEXT\" \"PLAIN\" NIL NIL NIL \"7BIT\" 5 1))\n\
             {tag} OK structure\n",
        ),
        expect("{tag} UID FETCH 1 (UID FLAGS BODY.PEEK[])"),
        send(&format!(
            "* 1 FETCH (UID 1 FLAGS () BODY[] {{{}}}\n{text})\n{{tag}} OK bodies\n",
            text.replace('\n', "\r\n").len()
        )),
    ]);
    steps
}

fn told(vcx: &mut gpui::VisualTestContext) -> Vec<String> {
    let shown = vcx.shown_system_notifications();
    shown.iter().map(|each| each.body.to_string()).collect()
}

/// A synced account on `scripts`, one per connection.
#[track_caller]
fn opened<'a>(
    cx: &'a mut TestAppContext,
    rt: &tokio::runtime::Runtime,
    scripts: Vec<Vec<Step>>,
) -> (
    tempfile::TempDir,
    gpui::Entity<Mail>,
    &'a mut gpui::VisualTestContext,
    ely_mail_engine::AccountId,
    impl Future<Output = ()> + use<>,
) {
    let certs = fake::certs();
    let (incoming, script) = rt.block_on(fake::serve_each(&certs, Security::Tls, scripts, None));
    let dir = tempfile::tempdir().unwrap();
    let mut ann = account("ann@example.com");
    ann.incoming.port = incoming.port;
    let mut store = Store::open(dir.path()).unwrap();
    let id = store.add_account(&ann).unwrap();
    store
        .set_folders(id, &[("INBOX", Some(Role::Inbox))])
        .unwrap();
    store.set_synced(id, 1_792_411_200).unwrap();
    drop(store);
    let keys = Keys::default();
    keys.kept
        .lock()
        .unwrap()
        .insert("account:ann@example.com".into(), "pw".into());
    cx.update(|cx| cx.set_app_identity("ElyOffice.ElyMail", "ElyMail"));
    let (mail, vcx) = window_with(cx, dir.path(), keys, Ok(certs.trusted.clone()));
    synced(vcx, &mail, id);
    let ended = async move {
        tokio::time::timeout(Duration::from_secs(60), script)
            .await
            .expect("the script ended")
            .unwrap()
            .unwrap();
    };
    (dir, mail, vcx, id, ended)
}

#[track_caller]
fn synced(
    vcx: &mut gpui::VisualTestContext,
    mail: &gpui::Entity<Mail>,
    id: ely_mail_engine::AccountId,
) {
    settle(vcx, |app| {
        let syncing = &mail.read(app).syncs[&id];
        syncing.task.is_none() && syncing.failed.is_none() && syncing.synced.is_some()
    });
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap()
}

#[test]
fn a_look_on_the_synced_connection_tells_of_new_mail_and_a_failure_syncs() {
    let rt = runtime();
    let mut first = one_new();
    first.extend(examined(1));
    first.extend([expect("{tag} EXAMINE \"INBOX\""), send("{tag} NO busy\n")]);
    let scripts = vec![synced_then(first), synced_then(vec![])];
    let mut cx = TestAppContext::single();
    let (_dir, mail, vcx, id, ended) = opened(&mut cx, &rt, scripts);
    let look = |vcx: &mut gpui::VisualTestContext| {
        vcx.update(|_, app| mail.update(app, |mail, cx| mail.look(id, cx)));
        settle(vcx, |app| mail.read(app).syncs[&id].look.is_none());
    };
    // A zero cap: what the look brings goes again.
    settle(vcx, |app| mail.read(app).cap.gb == Some(Ok(None)));
    vcx.update(|_, app| mail.update(app, |mail, _| mail.cap.gb = Some(Ok(Some(0)))));

    // The timer looks, on the sync's own connection.
    vcx.executor().advance_clock(LOOK);
    settle(vcx, |_| true);
    settle(vcx, |app| mail.read(app).syncs[&id].look.is_none());
    let originals = |app: &gpui::App| {
        let store = mail.read(app).store.as_ref().unwrap().lock().unwrap();
        store.sizes().unwrap().originals
    };
    settle(vcx, |app| originals(app) == 0);
    assert_eq!(told(vcx), ["From b@example.com"], "told at once");
    vcx.update(|_, app| {
        let syncing = &mail.read(app).syncs[&id];
        assert!(syncing.held.is_some() && syncing.seen.is_some_and(|seen| seen.0.exists == 1));
    });
    // Unchanged: nothing fetched or told.
    look(vcx);
    assert_eq!(told(vcx).len(), 1, "nothing new");
    // Refused: the connection goes; one sync brings another.
    let before = vcx.update(|_, app| mail.read(app).syncs[&id].run);
    look(vcx);
    synced(vcx, &mail, id);
    vcx.update(|_, app| {
        let syncing = &mail.read(app).syncs[&id];
        assert_eq!(syncing.run, before + 1, "one sync");
        assert!(syncing.held.is_some(), "a new connection");
    });
    rt.block_on(ended);
}

#[test]
fn a_sync_waits_for_the_look_and_pausing_or_removing_stops_it() {
    let rt = runtime();
    // Slow to open: a sync asked meanwhile waits for it.
    let slow = synced_then(vec![
        expect("{tag} EXAMINE \"INBOX\""),
        Step::Wait(Duration::from_secs(1)),
        send("* 0 EXISTS\n* OK [UIDVALIDITY 7] v\n* OK [UIDNEXT 1] n\n{tag} OK in\n"),
    ]);
    // Each hung look tells the test it reached the server.
    let (reached, heard) = std::sync::mpsc::channel();
    let hung = || {
        let reached = reached.clone();
        let told = move || reached.send(()).expect("the test listens");
        synced_then(vec![
            expect("{tag} EXAMINE \"INBOX\""),
            Step::Run(Box::new(told)),
            Step::Hang,
        ])
    };
    // The fake serves one connection at a time, in order.
    let scripts = vec![slow, hung(), hung()];
    let mut cx = TestAppContext::single();
    let (_dir, mail, vcx, id, ended) = opened(&mut cx, &rt, scripts);
    let before = vcx.update(|_, app| mail.read(app).syncs[&id].run);
    vcx.update(|_, app| {
        mail.update(app, |mail, cx| {
            mail.look(id, cx);
            mail.sync(id, cx);
            let syncing = &mail.syncs[&id];
            assert!(syncing.task.is_none() && syncing.again, "held back");
        })
    });
    settle(vcx, |app| mail.read(app).syncs[&id].run > before);
    synced(vcx, &mail, id);
    vcx.update(|_, app| assert!(!mail.read(app).syncs[&id].again, "ran once"));

    // Paused mid-look: it stops; nothing waits behind it.
    vcx.update(|_, app| {
        mail.update(app, |mail, cx| {
            mail.look(id, cx);
            mail.push(id, cx);
            assert!(mail.syncs[&id].push, "the push waits");
        })
    });
    heard
        .recv_timeout(Duration::from_secs(60))
        .expect("mid-look");
    let stopped = vcx.update(|_, app| {
        mail.update(app, |mail, cx| {
            let look = mail.syncs[&id].look.clone().expect("a look");
            mail.set_paused(true, cx);
            let syncing = &mail.syncs[&id];
            assert!(syncing.look.is_none() && syncing.held.is_none());
            assert!(!syncing.again && !syncing.push, "nothing waits");
            look
        })
    });
    settle(vcx, |_| stopped.is_finished());

    // Removed mid-look: it stops too.
    vcx.update(|_, app| mail.update(app, |mail, cx| mail.set_paused(false, cx)));
    synced(vcx, &mail, id);
    vcx.update(|_, app| mail.update(app, |mail, cx| mail.look(id, cx)));
    heard
        .recv_timeout(Duration::from_secs(60))
        .expect("mid-look");
    let stopped = vcx.update(|_, app| {
        mail.update(app, |mail, _| {
            let look = mail.syncs[&id].look.clone().expect("a look");
            mail.stop_sync(id);
            look
        })
    });
    settle(vcx, |_| stopped.is_finished());
    rt.block_on(ended);
}

#[test]
fn mail_a_stopped_look_already_handled_is_still_told() {
    let rt = runtime();
    let (reached, heard) = std::sync::mpsc::channel();
    let mut first = one_new();
    first.push(Step::Run(Box::new(move || {
        reached.send(()).expect("the test listens")
    })));
    let mut cx = TestAppContext::single();
    let (_dir, mail, vcx, id, ended) = opened(&mut cx, &rt, vec![synced_then(first)]);
    let look = vcx.update(|_, app| {
        mail.update(app, |mail, cx| {
            mail.look(id, cx);
            mail.syncs[&id].look.clone().expect("a look")
        })
    });
    heard
        .recv_timeout(Duration::from_secs(60))
        .expect("all sent");
    // Done on the runtime; the window has not heard yet.
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while !look.is_finished() && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(look.is_finished(), "the look ended");
    vcx.update(|_, app| mail.update(app, |mail, cx| mail.set_paused(true, cx)));
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while told(vcx).is_empty() && std::time::Instant::now() < deadline {
        vcx.run_until_parked();
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(told(vcx), ["From b@example.com"], "told though stopped");
    vcx.update(|_, app| assert!(mail.read(app).syncs[&id].held.is_none(), "not kept"));
    rt.block_on(ended);
}
