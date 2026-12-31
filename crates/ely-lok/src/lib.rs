//! LOK shared access: worker process, IPC and client (PRD §7).

mod client;
pub mod commands;
mod endpoint;
mod events;
mod ffi;
mod handshake;
pub use handshake::Probe;
pub mod history;
#[cfg(any(test, feature = "test-support"))]
mod interface;
mod ipc;
mod priority;
mod reply;
pub use reply::logged;
pub mod links;
pub mod menu;
pub mod review;
pub mod sheet;
pub mod show;
mod table;
mod worker;

#[cfg(any(test, feature = "test-support"))]
pub use client::test_install;
pub use client::{
    A11y, Cell, Damaged, Doc, Events, Feed, Found, Function, MIXED, Mark, Mouse, Pdf, Rect,
    Request, Sheet, Sheets, TabAlign, TabStop, Tile, Waiter, Worker, install_dir, is_nothing,
    is_refused, is_stale, is_unchanged, no_idle_engine, templates,
};
#[cfg(any(test, feature = "test-support"))]
pub use interface::document_fonts;
pub use ipc::nothing;
#[cfg(feature = "view")]
pub use view::{
    CONTEXT, ChartOpened, Closed, Copy, Cut, Drawn, Dropped, FormulaOpened, Geom, Layout, Linked,
    LokError, LokView, Paste, PasteText, Reported, SCHEME, Slide, ViewPlace, ZOOM_STEPS, Zoomed,
    behind, bound_keys, init, layout, notch, paper, read_off, types,
};
#[cfg(feature = "view")]
mod view;

/// One tile edge in twips.
pub const TILE_TWIPS: i32 = 3840;
/// Twips per pixel at zoom 1.0 and DPI 1.0.
pub(crate) const TWIPS_PER_PIXEL: f32 = 15.0;
pub use endpoint::{Start, drain_log, take_app as worker_endpoint};
pub use handshake::{UNREGISTERED, Unregistered, exit_code};
pub use ipc::file_url_of as file_url;
pub use ipc::path_of_file_url as file_path;
pub use ipc::{NO_KEY, NOT_COPIED, STALE};
pub use worker::run as worker_run;
