// Release builds open no console on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analysis;
mod annotate;
mod bars;
mod book;
mod cell_font;
mod cells;
mod data;
mod dialog;
mod figures;
mod format;
mod formulas;
mod grid;
mod keys;
mod macros;
mod menu;
mod output;
mod page;
mod protect;
mod remote;
mod rules;
mod score;
mod sheets;
mod table_style;
mod tables;
mod template;
mod text;
mod view;
mod window;

use ely_platform::AppId;

/// What `ely_ui::run` gets to take the engine.
pub(crate) const LAUNCH: fn(AppId, &[std::path::PathBuf]) = text::take_engine;

fn main() {
    if let Some(code) = ely_office::resident::command_line(AppId::Table) {
        std::process::exit(code);
    }
    if let Some(code) = remote::command_line() {
        std::process::exit(code);
    }
    ely_ui::run(AppId::Table, LAUNCH, book::open, Some(window::more));
}

#[cfg(test)]
mod tests;
