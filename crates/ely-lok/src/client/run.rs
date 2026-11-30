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
        let (mut addressed, mut on_part) = (false, false);
        for (id, values) in commands {
            let command = crate::commands::find(id)?;
            command.args_json(values)?;
            addressed |= command.addressed(values);
            on_part |= command.on_shown_part(values);
        }
        // Numbers hold only in the state they were read.
        if addressed {
            let pack = Pack::new().u64(self.doc_id(doc)?).u64(doc.rev);
            let pack = match (on_part, doc.part) {
                (true, Some(part)) => pack.u64(1).u64(part),
                (true, None) => return Err(io::Error::other("numbers on a part need a read that saw the part")),
                (false, _) => pack.u64(0),
            };
            self.request(tag::EXPECT, &pack.bytes())?;
        }
        // Nothing to change stops none after it; selecting changes nothing.
        let (mut changed, mut nothing) = (false, None);
        for (id, values) in commands {
            let pack = values.iter().fold(
                Pack::new().u64(self.doc_id(doc)?).str(id).u64(values.len() as u64),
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

    /// `doc` as of now: commands by number use this read.
    pub fn now(&mut self, doc: &Doc) -> io::Result<Doc> {
        let [rev, _, _, part] = self.revision(doc)?;
        Ok(Doc { rev, part: Some(part), ..doc.clone() })
    }

    /// `doc`'s revision, tile generation, and whether the kernel is blind.
    pub(crate) fn state(&mut self, doc: &Doc) -> io::Result<(u64, u64, bool)> {
        let [rev, generation, blind, _] = self.revision(doc)?;
        Ok((rev, generation, blind != 0))
    }

    /// Revision, tile generation, blindness and the shown part.
    fn revision(&mut self, doc: &Doc) -> io::Result<[u64; 4]> {
        let payload = self.request(tag::REVISION, &Pack::new().u64(self.doc_id(doc)?).bytes())?;
        let mut unpack = Unpack::new(&payload);
        Ok([unpack.u64()?, unpack.u64()?, unpack.u64()?, unpack.u64()?])
    }
}
