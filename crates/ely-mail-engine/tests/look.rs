//! The inbox look between full syncs (#223).

use std::sync::Mutex;

use ely_mail_engine::{AccountId, Error, Imap, Key, Opened, Role, Secret, Store, sync};
use fake::{Step, account, certs, expect, login, send, serve};

/// 2026-10-19 12:00 UTC.
const NOW: i64 = 1_792_411_200;

fn body(uid: u32, text: &str) -> Vec<Step> {
    let crlf = text.replace('\n', "\r\n");
    vec![
        expect(&format!("{{tag}} UID FETCH {uid} (UID BODYSTRUCTURE)")),
        send(&format!(
            "* {uid} FETCH (UID {uid} BODYSTRUCTURE (\"TEXT\" \"PLAIN\" NIL NIL NIL \"7BIT\" 7 1))\n\
             {{tag}} OK structure\n"
        )),
        expect(&format!("{{tag}} UID FETCH {uid} (UID FLAGS BODY.PEEK[])")),
        send(&format!(
            "* {uid} FETCH (UID {uid} FLAGS () BODY[] {{{}}}\n{text})\n{{tag}} OK bodies\n",
            crlf.len()
        )),
    ]
}

fn examined(exists: u32, uidnext: u32) -> Vec<Step> {
    vec![
        expect("{tag} EXAMINE \"INBOX\""),
        send(&format!(
            "* {exists} EXISTS\n* OK [UIDVALIDITY 7] v\n* OK [UIDNEXT {uidnext}] n\n{{tag}} OK in\n"
        )),
    ]
}

fn greeted() -> Vec<Step> {
    vec![
        send("* OK ready\n"),
        expect("{tag} LOGIN \"ann@example.com\" \"pw\""),
        send("{tag} OK done\n"),
        expect("{tag} CAPABILITY"),
        send("* CAPABILITY IMAP4rev1\n{tag} OK caps\n"),
    ]
}

fn opened() -> (tempfile::TempDir, Mutex<Store>, AccountId) {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    let id = store.add_account(&account("ann@example.com")).unwrap();
    store
        .set_folders(
            id,
            &[("INBOX", Some(Role::Inbox)), ("Sent", Some(Role::Sent))],
        )
        .unwrap();
    (dir, Mutex::new(store), id)
}

#[tokio::test]
async fn a_changed_inbox_syncs_alone_and_an_unchanged_one_sends_nothing() {
    let (_dir, store, id) = opened();
    let mut script = greeted();
    // Unseen: the inbox syncs; Sent is never opened.
    script.extend(examined(1, 2));
    script.push(expect("{tag} UID FETCH 1:* (UID FLAGS)"));
    script.push(send("* 1 FETCH (UID 1 FLAGS ())\n{tag} OK flags\n"));
    script.push(Step::Prefix("{tag} UID SEARCH SINCE ".into()));
    script.push(send("* SEARCH 1\n{tag} OK found\n"));
    script.extend(body(1, "Subject: One\n\none\n"));
    // As seen: no FETCH follows.
    script.extend(examined(1, 2));
    // One more came.
    script.extend(examined(2, 3));
    script.push(expect("{tag} UID FETCH 1:* (UID FLAGS)"));
    script.push(send(
        "* 1 FETCH (UID 1 FLAGS ())\n* 2 FETCH (UID 2 FLAGS ())\n{tag} OK flags\n",
    ));
    script.push(Step::Prefix("{tag} UID SEARCH SINCE ".into()));
    script.push(send("* SEARCH 1 2\n{tag} OK found\n"));
    script.extend(body(2, "Subject: Two\n\ntwo\n"));
    script.push(expect("{tag} LOGOUT"));
    script.push(send("* BYE\n{tag} OK bye\n"));
    let certs = certs();
    let (server, task) = serve(&certs, ely_mail_engine::Security::Tls, script).await;
    let login = login(Secret::Password("pw".into()));
    let mut imap = Imap::connect(&server, &login, &certs.trusted)
        .await
        .unwrap();

    let (seen, report) = sync::look(&mut imap, &store, id, None, NOW).await.unwrap();
    let first = (
        Opened {
            uidvalidity: 7,
            exists: 1,
            uidnext: Some(2),
        },
        None,
    );
    assert_eq!(seen, first);
    assert_eq!(
        report.map(|report| (report.folders, report.bodies)),
        Some((1, 1))
    );
    let (again, report) = sync::look(&mut imap, &store, id, Some(seen), NOW)
        .await
        .unwrap();
    assert_eq!((again, report), (first, None), "unchanged: nothing fetched");
    let (next, report) = sync::look(&mut imap, &store, id, Some(again), NOW)
        .await
        .unwrap();
    assert_eq!(next.0.uidnext, Some(3));
    assert_eq!(
        report.map(|report| report.bodies),
        Some(1),
        "only the new one"
    );
    imap.logout().await.unwrap();
    task.await.unwrap().unwrap();

    let store = store.lock().unwrap();
    let inbox = store.folders(id).unwrap()[0].id;
    for uid in [1, 2] {
        let key = Key::Imap {
            uidvalidity: 7,
            uid,
        };
        assert!(store.find(inbox, &key).unwrap().is_some(), "message {uid}");
    }
}

#[tokio::test]
async fn without_uidnext_a_new_last_uid_tells_a_swap() {
    let (_dir, store, id) = opened();
    let mut script = greeted();
    let examined = |last: u32| {
        vec![
            expect("{tag} EXAMINE \"INBOX\""),
            send("* 1 EXISTS\n* OK [UIDVALIDITY 7] v\n{tag} OK in\n"),
            expect("{tag} UID SEARCH *"),
            send(&format!("* SEARCH {last}\n{{tag}} OK found\n")),
        ]
    };
    let synced = |uid: u32, text: &str| {
        let mut steps = vec![
            expect("{tag} UID FETCH 1:* (UID FLAGS)"),
            send(&format!(
                "* 1 FETCH (UID {uid} FLAGS ())\n{{tag}} OK flags\n"
            )),
            Step::Prefix("{tag} UID SEARCH SINCE ".into()),
            send(&format!("* SEARCH {uid}\n{{tag}} OK found\n")),
        ];
        steps.extend(body(uid, text));
        steps
    };
    script.extend(examined(1));
    script.extend(synced(1, "Subject: One\n\none\n"));
    // Same count, same last: nothing fetched.
    script.extend(examined(1));
    // One gone, one come: the last UID moved.
    script.extend(examined(2));
    script.extend(synced(2, "Subject: Two\n\ntwo\n"));
    script.push(expect("{tag} LOGOUT"));
    script.push(send("* BYE\n{tag} OK bye\n"));
    let certs = certs();
    let (server, task) = serve(&certs, ely_mail_engine::Security::Tls, script).await;
    let login = login(Secret::Password("pw".into()));
    let mut imap = Imap::connect(&server, &login, &certs.trusted)
        .await
        .unwrap();
    let held = Opened {
        uidvalidity: 7,
        exists: 1,
        uidnext: None,
    };

    let (seen, _) = sync::look(&mut imap, &store, id, None, NOW).await.unwrap();
    assert_eq!(seen, (held, Some(1)));
    let (seen, report) = sync::look(&mut imap, &store, id, Some(seen), NOW)
        .await
        .unwrap();
    assert_eq!((seen, report), ((held, Some(1)), None), "unchanged");
    let (seen, report) = sync::look(&mut imap, &store, id, Some(seen), NOW)
        .await
        .unwrap();
    assert_eq!(seen, (held, Some(2)));
    assert_eq!(report.map(|report| report.bodies), Some(1), "the swap");
    imap.logout().await.unwrap();
    task.await.unwrap().unwrap();

    let store = store.lock().unwrap();
    let inbox = store.folders(id).unwrap()[0].id;
    let key = |uid| Key::Imap {
        uidvalidity: 7,
        uid,
    };
    assert!(store.find(inbox, &key(2)).unwrap().is_some(), "the new one");
    assert!(
        store.find(inbox, &key(1)).unwrap().is_none(),
        "the gone one"
    );
}

#[tokio::test]
async fn an_account_without_an_inbox_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let id = store.add_account(&account("ann@example.com")).unwrap();
    let store = Mutex::new(store);
    let certs = certs();
    let script = vec![
        send("* OK ready\n"),
        expect("{tag} LOGIN \"ann@example.com\" \"pw\""),
        send("{tag} OK done\n"),
        expect("{tag} CAPABILITY"),
        send("* CAPABILITY IMAP4rev1\n{tag} OK caps\n"),
        expect("{tag} LOGOUT"),
        send("* BYE\n{tag} OK bye\n"),
    ];
    let (server, task) = serve(&certs, ely_mail_engine::Security::Tls, script).await;
    let login = login(Secret::Password("pw".into()));
    let mut imap = Imap::connect(&server, &login, &certs.trusted)
        .await
        .unwrap();
    let looked = sync::look(&mut imap, &store, id, None, NOW).await;
    assert!(matches!(looked, Err(Error::Store(_))), "{looked:?}");
    imap.logout().await.unwrap();
    task.await.unwrap().unwrap();
}
