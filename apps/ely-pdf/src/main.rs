// Release builds open no console on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod annotate;
mod ask;
mod attach;
mod backdrop;
mod bars;
mod blank;
mod content;
mod document;
mod editing;
mod edits;
mod engine;
mod flip;
mod highlight;
mod history;
mod keys;
mod layout;
mod links;
mod marking;
mod marks;
mod notelist;
mod notes;
mod ocr;
mod organize;
mod output;
mod pages;
mod pointed;
mod props;
mod reading;
mod reason;
mod protect;
mod redact;
mod search;
mod select;
mod side;
mod sign;
mod toolbar;
mod view;
mod visible;
mod viewer;
mod writes;

use ely_platform::AppId;

fn main() {
    ely_ui::run(AppId::Pdf, |_, _| {}, viewer::open, Some(viewer::more));
}

#[cfg(test)]
mod tests;
