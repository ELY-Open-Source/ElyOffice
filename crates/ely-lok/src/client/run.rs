//! Commands, and the read state numbered ones hold in.

use std::io;

use super::{Doc, Worker, is_nothing};
use crate::ipc::{Pack, Unpack, tag};

impl Worker {
    /// Runs a table command; the worker confirms it took (LOK-02).
    pub fn run(&mut self, doc: &Doc, id: &str, values: &[&str]) -> io::Result<()> {
        self.run_all(doc, &[(id, values)])
    }

    /// Commands from one read; nothing only when none changed.
    pub fn run_all(&mut self, doc: &Doc, commands: &[(&str, &[&str])]) -> io::Result<()> {
        let (mut addressed, mut on_page) = (false, false);
        for (id, values) in commands {
            let command = crate::commands::find(id)?;
            command.args_json(values)?;
            addressed |= command.addressed(values);
            on_page |= command.on_shown_page();
        }
        // Numbers hold only in the state they were read.
        if addressed {
            self.request(
                tag::EXPECT,
                &Pack::new().u64(self.doc_id(doc)?).u64(doc.rev).bytes(),
            )?;
        }
        if on_page {
            self.shown(
                doc,
                commands
                    .iter()
                    .any(|(id, _)| crate::commands::numbers_effects(id)),
            )?;
        }
        // Nothing to change stops none after it; selecting changes nothing.
        let (mut changed, mut nothing) = (false, None);
        for (at, (id, values)) in commands.iter().enumerate() {
            // Later, only the batch turned the page.
            if at > 0 && crate::commands::find(id)?.on_shown_page() {
                self.shown(doc, crate::commands::numbers_effects(id))
                    .map_err(|error| {
                        io::Error::other(format!(
                            "command {at} ({id}) follows one that turned the page: {error}"
                        ))
                    })?;
            }
            let pack = values.iter().fold(
                Pack::new()
                    .u64(self.doc_id(doc)?)
                    .str(id)
                    .u64(values.len() as u64),
                |pack, value| pack.str(value),
            );
            match self.request(tag::POST_UNO, &pack.bytes()) {
                Ok(_) => changed |= crate::commands::edits(id),
                Err(error) if is_nothing(&error) => nothing = Some(error),
                Err(error) => return Err(error),
            }
        }
        match nothing {
            Some(error) if !changed => Err(error),
            _ => Ok(()),
        }
    }

    /// Refuses unless the page `doc` was read on still shows.
    fn shown(&mut self, doc: &Doc, effects: bool) -> io::Result<()> {
        let (page, order) = doc
            .page
            .ok_or_else(|| io::Error::other("numbers on a page need a read that saw the page"))?;
        let pack = Pack::new().u64(self.doc_id(doc)?).u64(page);
        let pack = if effects {
            pack.u64(1).u64(order)
        } else {
            pack.u64(0)
        };
        self.request(tag::SHOWN, &pack.bytes()).map(drop)
    }

    /// `doc` as of now: commands by number use this read.
    pub fn now(&mut self, doc: &Doc) -> io::Result<Doc> {
        let payload = self.request(tag::PAGE, &Pack::new().u64(self.doc_id(doc)?).bytes())?;
        let mut unpack = Unpack::new(&payload);
        Ok(Doc {
            rev: unpack.u64()?,
            page: Some((unpack.u64()?, unpack.u64()?)),
            ..doc.clone()
        })
    }

    /// Dev probe: the worker's timed state waits so far.
    #[cfg(test)]
    pub(crate) fn timed_waits(&mut self) -> io::Result<u64> {
        let payload = self.request(tag::TIMED_WAITS, &[])?;
        Unpack::new(&payload).u64()
    }

    /// `doc`'s revision, tile generation, blindness and events recorded.
    #[cfg(feature = "view")]
    pub(crate) fn state(&mut self, doc: &Doc) -> io::Result<(u64, u64, bool, u64)> {
        let payload = self.request(tag::REVISION, &Pack::new().u64(self.doc_id(doc)?).bytes())?;
        let mut unpack = Unpack::new(&payload);
        Ok((
            unpack.u64()?,
            unpack.u64()?,
            unpack.u64()? != 0,
            unpack.u64()?,
        ))
    }
}
