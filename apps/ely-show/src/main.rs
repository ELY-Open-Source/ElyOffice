// Release builds open no console on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bar;
mod chart;
mod check;
mod deck;
mod design;
mod dialog;
mod extra;
mod format;
mod guides;
mod insert;
mod keep;
mod link;
mod list;
mod master;
mod media;
mod menu;
mod motion;
mod new;
mod notes;
mod object;
mod output;
mod preview;
mod remarks;
mod remote;
mod slides;
mod slideshow;
mod table;
mod text;
mod window;

use ely_platform::AppId;

fn main() {
    if let Some(code) = ely_office::resident::command_line(AppId::Show) {
        std::process::exit(code);
    }
    if let Some(code) = remote::command_line() {
        std::process::exit(code);
    }
    ely_ui::run(
        AppId::Show,
        ely_office::take_engine,
        deck::open,
        Some(window::more),
    );
}

#[cfg(test)]
mod tests;
