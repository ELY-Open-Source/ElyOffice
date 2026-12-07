//! Outbox reasons are kept by kind, worded when shown (#200).

use super::{STEPS, account, open};
use crate::{Landing, OutboxId, Reason, Stage, Store};

const BODY: &str = r#"{"to":["bo@example.com"],"cc":[],"bcc":[],"subject":"Plan","words":"Lunch?",
    "markdown":false,"earlier":null,"in_reply_to":null,"references":[],"headers_only":false,"missing":0}"#;

#[test]
fn an_older_outbox_reason_stays_as_written() {
    let dir = tempfile::tempdir().unwrap();
    let old = open(dir.path(), &STEPS[..19]).unwrap();
    let ann = old.add_account(&account("ann@example.com")).unwrap();
    let insert =
        "INSERT INTO outbox (account, state, message_id, body, envelope, bytes, queued, error)
        VALUES (?1, 'queued', 'q@example.com', ?2, '[]', x'00', 0, 'cannot connect: refused')";
    old.conn
        .execute(insert, rusqlite::params![ann.0, BODY])
        .unwrap();
    drop(old);
    let store = Store::open(dir.path()).unwrap();
    let [kept] = store.outbox().unwrap().try_into().unwrap();
    assert_eq!(
        kept.error,
        Some(Reason::Earlier("cannot connect: refused".into()))
    );
}

#[test]
fn a_reason_is_kept_by_its_kind_and_step() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let ann = store.add_account(&account("ann@example.com")).unwrap();
    let insert = "INSERT INTO outbox (account, state, message_id, body, envelope, bytes, queued)
        VALUES (?1, 'sending', 'q@example.com', ?2, '[]', x'00', 0)";
    store
        .conn
        .execute(insert, rusqlite::params![ann.0, BODY])
        .unwrap();
    let id = OutboxId(store.conn.last_insert_rowid());
    let closed = Reason::Closed(Stage::WaitingToAccept);
    store.landed(id, Landing::Unsure(closed.clone())).unwrap();
    assert_eq!(store.queued(id).unwrap().error, Some(closed));
}
