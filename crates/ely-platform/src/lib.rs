pub mod accessibility;
mod app_id;
pub mod apps;
pub mod clipboard;
pub mod cpu;
pub mod diagnostics;
mod dirs;
pub mod env;
pub mod folder;
pub mod git;
pub mod graphics;
#[cfg(target_os = "linux")]
mod graphics_lost;
pub mod install;
pub mod instance;
pub mod interface_font;
pub mod locale;
pub mod lock;
pub mod logging;
pub mod login_start;
pub mod media;
pub mod memory;
pub mod print;
pub mod settings;
pub mod startup;
pub mod storage;
pub mod trust;
pub mod update;
pub mod user;

pub use app_id::AppId;
#[cfg(any(test, feature = "test-support"))]
pub use dirs::test_root;
pub use dirs::{data_dir, omarchy_current_dir, root};
pub use settings::private_file;
