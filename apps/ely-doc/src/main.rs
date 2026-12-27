// Release builds open no console on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod chrome;
mod colours;
mod compare;
mod deletions;
mod docs;
mod files;
mod format;
mod insert;
mod latex;
mod markdown;
mod menu;
mod merge;
mod minibar;
mod navigate;
mod numbering;
mod objects;
mod output;
mod props;
mod refs;
mod remote;
mod review;
mod stand_ins;
mod status;
mod symbols;
mod tint;
mod window;

use ely_platform::AppId;

fn main() {
    if let Some(code) = ely_office::resident::command_line(AppId::Doc) {
        std::process::exit(code);
    }
    if let Some(code) = remote::command_line() {
        std::process::exit(code);
    }
    ely_ui::run(
        AppId::Doc,
        ely_office::take_engine,
        docs::open,
        Some(window::more),
    );
}

#[cfg(test)]
mod tests;
