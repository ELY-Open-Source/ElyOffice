//! IMAP inboxes are looked at between full syncs (#223).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ely_mail_engine::{AccountId, Arrivals, Error, Imap, Protocol, logged, sync};
use gpui::Context;
use tokio::task::{AbortHandle, Id};

use crate::mail::Mail;

/// How often each IMAP account's inbox is looked at.
pub const LOOK: Duration = Duration::from_secs(30);

/// A look brings back its connection and what it saw.
type Looked = Result<Option<(Imap, sync::Seen, Option<Arrivals>)>, String>;

impl Mail {
    /// Looks at every inbox each `LOOK` until the window goes.
    pub fn look_on_a_timer(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(LOOK).await;
                if this.update(cx, |mail, cx| mail.look_all(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn look_all(&mut self, cx: &mut Context<Self>) {
        if self.paused {
            return;
        }
        let ids: Vec<_> = self
            .accounts()
            .iter()
            .filter(|(_, account)| account.protocol == Protocol::Imap)
            .map(|(id, _)| *id)
            .collect();
        for id in ids {
            self.look(id, cx);
        }
    }

    /// On the last sync's connection: never signs in (#223).
    pub fn look(&mut self, id: AccountId, cx: &mut Context<Self>) {
        let Ok(store) = self.store.clone() else {
            // The full sync says why.
            return;
        };
        let Some(syncing) = self.syncs.get_mut(&id) else {
            return;
        };
        if self.paused || syncing.look.is_some() || syncing.task.is_some() {
            return;
        }
        let Some(mut imap) = syncing.held.take() else {
            return;
        };
        let seen = syncing.seen;
        let work = async move {
            // Arrivals count from the first full sync's baseline.
            if sync::lock(&store)?.synced(id)?.at.is_none() {
                imap.logout().await?;
                return Ok(None);
            }
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|err| Error::Store(format!("the clock: {err}")))?
                .as_secs() as i64;
            let (seen, report) = sync::look(&mut imap, &store, id, seen, now).await?;
            // Last, with no await after: an abort cannot split it.
            let arrivals = match report {
                Some(_) => Some(sync::lock(&store)?.handle_arrivals(id)?),
                None => None,
            };
            Ok::<_, Error>(Some((imap, seen, arrivals)))
        };
        let task = self.runtime.spawn(work);
        let look = task.abort_handle();
        let which = look.id();
        syncing.look = Some(look);
        cx.spawn(async move |this, cx| {
            let done = match task.await {
                Err(err) if err.is_cancelled() => return,
                Err(err) => Err(format!("a look broke: {err}")),
                Ok(looked) => looked.map_err(|err| logged(&err)),
            };
            this.update(cx, |mail, cx| mail.looked(id, which, done, cx))
                .ok();
        })
        .detach();
    }

    fn looked(&mut self, id: AccountId, which: Id, done: Looked, cx: &mut Context<Self>) {
        let Some(syncing) = self.syncs.get_mut(&id) else {
            return log::info!("mail: a look ended for a removed account");
        };
        let current = syncing.look.as_ref().map(AbortHandle::id) == Some(which);
        if current {
            syncing.look = None;
        }
        let (arrivals, failed) = match done {
            Ok(Some((imap, seen, arrivals))) if current => {
                syncing.seen = Some(seen);
                syncing.held = Some(imap);
                syncing.look_failed = false;
                (arrivals, false)
            }
            // Its mail is handled in the store: still told.
            Ok(Some((_, _, arrivals))) => {
                log::info!("mail: account {} look ended after it was stopped", id.0);
                (arrivals, false)
            }
            Ok(None) => {
                log::info!("mail: account {} not looked at before a full sync", id.0);
                (None, false)
            }
            Err(error) => {
                log::warn!("mail: account {} inbox look failed: {error}", id.0);
                (None, current)
            }
        };
        if let Some(arrivals) = arrivals {
            if !arrivals.refused.is_empty() {
                self.failed("mail.rules.refused", &arrivals.refused.join("; "), cx);
            }
            self.announce(id, arrivals.arrived, cx);
            // §18.1: what came down fits the current cap.
            if let Some(cap) = self.cap_bytes() {
                self.trim_to(cap, cx);
            }
            if arrivals.ruled > 0
                && let Some(syncing) = self.syncs.get_mut(&id)
            {
                syncing.push = true;
            }
            self.read_synced(id, cx);
        }
        if !current {
            return;
        }
        let Some(syncing) = self.syncs.get_mut(&id) else {
            return;
        };
        let again = std::mem::take(&mut syncing.again);
        let push = std::mem::take(&mut syncing.push);
        // Twice running: no sync each tick; the timer's brings one.
        let resync = failed && !syncing.look_failed;
        syncing.look_failed |= failed;
        if failed && !resync {
            log::warn!(
                "mail: account {} look failed again: waits for the full sync",
                id.0
            );
        }
        if resync || again {
            // A failed look's connection is gone; the sync brings one.
            log::info!("mail: account {} syncs after its look", id.0);
            self.sync(id, cx);
        } else if push {
            self.push(id, cx);
        }
    }
}
