//! Headless Markdown host for `ely-mark --headless`.

use std::path::{Path, PathBuf};

use ely_files::{Session, Write};
use ely_office::{
    headless::{Handler, Scratch, gui_holds, identity, same_path, save_error, write_blank},
    remote,
};
use ely_platform::AppId;

use super::{BLANKS, format_of, text_edits};
use crate::output::{self, Target};
use crate::text::Source;

struct OpenMark {
    path: PathBuf,
    identity: PathBuf,
    source: Source,
    text: String,
    session: Session,
    work: Scratch,
}

/// Manages open Markdown files without a window.
#[derive(Default)]
pub(super) struct MarkHost {
    docs: Vec<OpenMark>,
}

impl MarkHost {
    fn find(&self, path: &Path) -> Option<usize> {
        let id = identity(path).ok();
        self.docs.iter().position(|entry| {
            entry.path == path || id.as_deref() == Some(entry.identity.as_path()) || same_path(&entry.path, path)
        })
    }

    fn missing(path: &Path) -> String {
        format!("{} is not open in ElyMark headless", path.display())
    }
}

impl Handler for MarkHost {
    fn docs(&self) -> Vec<String> {
        self.docs.iter().map(|entry| entry.path.display().to_string()).collect()
    }

    fn open(&mut self, path: &Path) -> Result<String, String> {
        if let Some(index) = self.find(path) {
            return Ok(remote::path_json(&self.docs[index].path.display().to_string()));
        }
        if gui_holds(AppId::Mark, path).map_err(|error| error.to_string())? {
            return Err(format!("{} is already open in ElyMark; close it first or omit --headless", path.display()));
        }
        let bytes = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
        let source = Source::decode(bytes).map_err(|error| error.to_string())?;
        let text = source.text.clone();
        let id = identity(path).map_err(|error| error.to_string())?;
        let session = Session::load(path.to_path_buf()).map_err(|error| error.to_string())?;
        let work = Scratch::new().map_err(|error| error.to_string())?;
        self.docs.push(OpenMark { path: path.to_path_buf(), identity: id, source, text, session, work });
        log::info!("mark: headless opened a file ({} open)", self.docs.len());
        Ok(remote::path_json(&path.display().to_string()))
    }

    fn new_file(&mut self, path: &Path) -> Result<String, String> {
        write_blank(path, BLANKS)?;
        self.open(path)
    }

    fn save(&mut self, path: &Path) -> Result<String, String> {
        let Some(index) = self.find(path) else {
            return Err(Self::missing(path));
        };
        let entry = &mut self.docs[index];
        let bytes = entry.source.encode(&entry.text);
        let stamp = entry.session.stamp();
        let write = Write::save(stamp, &mut entry.session).map_err(|error| save_error(&entry.path, error))?;
        write.run(&bytes).land(&mut entry.session).map_err(|error| save_error(&entry.path, error))?;
        if let Ok(decoded) = Source::decode(bytes) {
            entry.source = decoded;
        }
        log::info!("mark: headless saved a file");
        Ok(remote::path_json(&entry.path.display().to_string()))
    }

    fn export(&mut self, path: &Path, target: &Path) -> Result<String, String> {
        let Some(index) = self.find(path) else {
            return Err(Self::missing(path));
        };
        if self.find(target).is_some() || gui_holds(AppId::Mark, target).map_err(|error| error.to_string())? {
            return Err(format!("{}: cannot export over an open file; close it first", target.display()));
        }
        let entry = &self.docs[index];
        let beside = entry.path.parent();
        let to = Target {
            path: target,
            session: Some(&entry.path),
            revision: entry.session.revision(),
            work: entry.work.path(),
        };
        output::write(format_of(target), &entry.text, beside, &to).map_err(|error| error.to_string())?;
        Ok(remote::path_json(&target.display().to_string()))
    }

    fn close(&mut self, path: &Path) -> Result<String, String> {
        let Some(index) = self.find(path) else {
            return Err(Self::missing(path));
        };
        self.docs.remove(index);
        log::info!("mark: headless closed a file ({} open)", self.docs.len());
        Ok(String::new())
    }

    fn command(&mut self, words: &[String]) -> Result<String, String> {
        let Some(file) = words.get(1) else {
            return Err("unknown command".into());
        };
        let path = Path::new(file);
        let Some(index) = self.find(path) else {
            return Err(Self::missing(path));
        };
        let entry = &mut self.docs[index];
        if words.len() == 2 && words[0] == "get" {
            return Ok(entry.text.clone());
        }
        let edits = text_edits(&entry.text, words)?;
        for (range, replacement) in edits.into_iter().rev() {
            entry.text.replace_range(range, &replacement);
        }
        Ok(String::new())
    }

    fn shutdown(&mut self) {
        self.docs.clear();
    }
}
