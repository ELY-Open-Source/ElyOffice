// Release builds open no console on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analysis;
mod annotate;
mod bars;
mod book;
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
mod template;
mod text;
mod view;
mod window;

use ely_platform::AppId;

fn main() {
    if let Some(code) = ely_office::resident::command_line(AppId::Table) {
        std::process::exit(code);
    }
    if let Some(code) = remote::command_line() {
        std::process::exit(code);
    }
    ely_ui::run(
        AppId::Table,
        ely_office::take_engine,
        book::open,
        Some(window::more),
    );
}

#[cfg(test)]
mod tests;
