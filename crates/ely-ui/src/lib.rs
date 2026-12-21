pub mod autoscroll;
pub mod commands;
pub mod draining;
mod dropping;
#[cfg(any(test, feature = "test-support"))]
mod ending;
mod frames;
pub mod i18n;
#[cfg(any(test, feature = "test-support"))]
pub mod laid;
#[cfg(any(test, feature = "test-support"))]
pub mod logs;
pub mod menu;
pub mod opener;
mod opening;
mod outward;
mod pick;
mod run;
mod screen;
pub mod settings;
mod shell;
mod stalls;
pub mod tasks;
mod theme;
pub mod tray;
pub mod updates;
pub mod watching;
pub mod wheel;
pub mod windows;

pub use dropping::open_dropped;
#[cfg(any(test, feature = "test-support"))]
pub use ending::at_thread_end;
#[cfg(any(test, feature = "test-support"))]
pub use opening::install_no_launch_files;
pub use opening::{Ask, Opened, ask_again, launch_files, mail_link, on_ask, on_open};
pub use outward::outward;
pub use run::{run, run_with_tray, window_options};
pub use screen::move_to_display;
pub use shell::{Root, Shell, blank, document_root, root, set_document_menus, tool_root};
pub use tasks::{LongTask, TaskState};
#[cfg(any(test, feature = "test-support"))]
pub use theme::install as install_theme;
#[cfg(any(test, feature = "test-support"))]
pub use theme::presets::palette as preset_palette;
pub use theme::scale_window;
