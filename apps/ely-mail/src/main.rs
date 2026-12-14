// Release builds open no console on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod add_view;
mod adding;
mod again;
mod body_menu;
mod boxes;
mod capacity;
mod compose;
mod contacts;
mod controls;
mod draft_list;
mod drafts;
mod eml;
mod files;
mod flow;
mod identity;
mod kinds;
mod letter;
mod login;
mod looking;
mod mail;
mod markup;
mod menu;
mod migrate;
mod notices;
mod organize;
mod outbox;
mod outbox_list;
mod panes;
mod pictures;
mod reader;
mod reading;
mod remote;
mod removing;
mod rules;
mod seeking;
mod side;
mod stage;
mod status;
mod storage;
mod syncing;
mod view;
mod writing;

#[cfg(test)]
mod tests;

use ely_platform::AppId;

fn main() {
    ely_ui::run_with_tray(AppId::Mail, |_, _| {}, mail::open, mail::open_in_tray);
}
