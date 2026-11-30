//! LOK-backed headless host shared by Doc, Table and Show.

use std::{
    io,
    path::{Path, PathBuf},
};

use ely_files::{Session, Write};
use ely_lok::{Doc, Worker};
use ely_platform::{AppId, instance};

use super::{Handler, Scratch, gui_holds, identity, same_path, save_error, write_blank};
use crate::{Engine as _, Kind, Lok, Risk, files, remote};

/// One LOK app's headless specification.
pub struct LokSpec {
    pub kind: Kind,
    pub blanks: &'static [(&'static str, &'static [u8])],
    pub run: fn(&mut Worker, &Doc, &Path, &[String]) -> Result<String, String>,
    pub export: fn(&mut Worker, &Doc, &Path, &Path) -> io::Result<()>,
}

/// One open LOK document inside the headless host.
struct OpenLok {
    path: PathBuf,
    identity: PathBuf,
    doc: Doc,
    session: Session,
    work: Scratch,
    risk: Option<Risk>,
}

/// Manages one isolated LOK worker and its open documents.
pub struct LokHost {
    spec: LokSpec,
    profile: PathBuf,
    worker: Option<Worker>,
    docs: Vec<OpenLok>,
}

impl LokHost {
    /// Creates a headless LOK host using `app`'s headless profile.
    pub fn for_app(spec: LokSpec) -> io::Result<Self> {
        let profile = instance::headless_dir(spec.kind.app)?.join("lok-profile");
        Ok(Self::with_profile(spec, profile))
    }

    /// Creates a headless LOK host with an explicit `profile`.
    pub fn with_profile(spec: LokSpec, profile: PathBuf) -> Self {
        Self { spec, profile, worker: None, docs: Vec::new() }
    }

    /// Spawns the LOK worker on first use.
    fn worker(&mut self) -> io::Result<&mut Worker> {
        if self.worker.is_none() {
            let install = ely_lok::install_dir()?;
            let worker = Worker::spawn(&install, &self.profile)?;
            self.worker = Some(worker);
        }
        self.worker.as_mut().ok_or_else(|| io::Error::other("headless worker did not start"))
    }

    /// Index of the open document matching `path`.
    fn find(&self, path: &Path) -> Option<usize> {
        let id = identity(path).ok();
        self.docs.iter().position(|entry| {
            entry.path == path || id.as_deref() == Some(entry.identity.as_path()) || same_path(&entry.path, path)
        })
    }

    fn missing(&self, path: &Path) -> String {
        format!("{} is not open in {} headless", path.display(), self.spec.kind.app.name())
    }
}

impl Handler for LokHost {
    fn docs(&self) -> Vec<String> {
        self.docs.iter().map(|entry| entry.path.display().to_string()).collect()
    }

    fn open(&mut self, path: &Path) -> Result<String, String> {
        let app = self.spec.kind.app;
        if let Some(index) = self.find(path) {
            return Ok(remote::path_json(&self.docs[index].path.display().to_string()));
        }
        if gui_holds(app, path).map_err(|error| error.to_string())? {
            return Err(format!("{} is already open in {}; close it first or omit --headless", path.display(), app.name()));
        }
        files::check_package(path).map_err(|error| error.to_string())?;
        let macros = files::macro_risk(&self.spec.kind, path).map_err(|error| error.to_string())?;
        let sections = files::section_risk(&self.spec.kind, path).map_err(|error| error.to_string())?;
        let id = identity(path).map_err(|error| error.to_string())?;
        let session = Session::load(path.to_path_buf()).map_err(|error| error.to_string())?;
        let work = Scratch::new().map_err(|error| error.to_string())?;
        let url = ely_lok::file_url(path);
        let worker = self.worker().map_err(|error| error.to_string())?;
        let doc = worker.load(&url).map_err(|error| error.to_string())?;
        let pictured = if app == AppId::Doc && !doc.is_sheet() && !doc.is_deck() {
            let listed = worker.values(&doc, ely_lok::links::LIST).map_err(|error| error.to_string())?;
            !ely_lok::links::pictured(&listed).map_err(|error| error.to_string())?.is_empty()
        } else {
            false
        };
        let risk = macros
            .then_some(Risk::Macros)
            .or(sections)
            .or_else(|| pictured.then_some(Risk::Links));
        self.docs.push(OpenLok { path: path.to_path_buf(), identity: id, doc, session, work, risk });
        log::info!("{}: headless opened a document ({} open)", app.slug(), self.docs.len());
        Ok(remote::path_json(&path.display().to_string()))
    }

    fn new_file(&mut self, path: &Path) -> Result<String, String> {
        write_blank(path, self.spec.blanks)?;
        self.open(path)
    }

    fn save(&mut self, path: &Path) -> Result<String, String> {
        let Some(index) = self.find(path) else {
            return Err(self.missing(path));
        };
        let app = self.spec.kind.app;
        if self.docs[index].risk.is_some() {
            return Err(format!("{} must be saved under another name in {}", path.display(), app.name()));
        }
        let format = files::kept_format(&self.spec.kind, &self.docs[index].path).map_err(|error| error.to_string())?;
        let (doc, work_path, stamp) = (
            self.docs[index].doc.clone(),
            self.docs[index].work.path().to_path_buf(),
            self.docs[index].session.stamp(),
        );
        let worker = self.worker().map_err(|error| error.to_string())?;
        if Lok::unsound(worker, &doc, format).map_err(|error| error.to_string())?.is_some() {
            return Err(format!("{} must be saved under another name in {}", path.display(), app.name()));
        }
        let bytes = files::kernel_bytes::<Lok>(worker, &doc, &work_path, format, false)
            .map_err(|error| error.to_string())?;
        let entry = &mut self.docs[index];
        let write = Write::save(stamp, &mut entry.session).map_err(|error| save_error(&entry.path, error))?;
        write.run(&bytes).land(&mut entry.session).map_err(|error| save_error(&entry.path, error))?;
        log::info!("{}: headless saved a document", app.slug());
        Ok(remote::path_json(&entry.path.display().to_string()))
    }

    fn export(&mut self, path: &Path, target: &Path) -> Result<String, String> {
        let Some(index) = self.find(path) else {
            return Err(self.missing(path));
        };
        let app = self.spec.kind.app;
        if self.find(target).is_some() || gui_holds(app, target).map_err(|error| error.to_string())? {
            return Err(format!("{}: cannot export over an open file; close it first", target.display()));
        }
        let (doc, work_path, export) = (
            self.docs[index].doc.clone(),
            self.docs[index].work.path().to_path_buf(),
            self.spec.export,
        );
        let worker = self.worker().map_err(|error| error.to_string())?;
        export(worker, &doc, &work_path, target).map_err(|error| error.to_string())?;
        Ok(remote::path_json(&target.display().to_string()))
    }

    fn close(&mut self, path: &Path) -> Result<String, String> {
        let Some(index) = self.find(path) else {
            return Err(self.missing(path));
        };
        let entry = self.docs.remove(index);
        if let Some(worker) = self.worker.as_mut() {
            worker.close_doc(entry.doc).map_err(|error| error.to_string())?;
        }
        log::info!("{}: headless closed a document ({} open)", self.spec.kind.app.slug(), self.docs.len());
        Ok(String::new())
    }

    fn command(&mut self, words: &[String]) -> Result<String, String> {
        let Some(file) = words.get(1) else {
            return Err("unknown command".into());
        };
        let path = Path::new(file);
        let Some(index) = self.find(path) else {
            return Err(self.missing(path));
        };
        let (doc, work_path, run) = (
            self.docs[index].doc.clone(),
            self.docs[index].work.path().to_path_buf(),
            self.spec.run,
        );
        let worker = self.worker().map_err(|error| error.to_string())?;
        run(worker, &doc, &work_path, words)
    }

    fn shutdown(&mut self) {
        let docs = std::mem::take(&mut self.docs);
        if let Some(mut worker) = self.worker.take() {
            for entry in docs {
                let _ = worker.close_doc(entry.doc);
            }
            if let Err(error) = worker.shutdown() {
                log::warn!("{}: headless worker shutdown failed: {error}", self.spec.kind.app.slug());
            }
        }
    }
}
