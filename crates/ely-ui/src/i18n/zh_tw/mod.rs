//! Traditional Chinese for every app.

mod analysis;
mod base;
mod calc;
mod data;
mod doc;
mod mail;
mod mail_body;
mod mail_contacts;
mod mail_drafts;
mod mail_migrate;
mod mail_notify;
mod mail_organize;
mod mail_outbox;
mod mail_rules;
mod mail_search;
mod mail_stages;
mod mail_storage;
mod mail_write;
mod mark;
mod mark_menus;
mod motion;
mod office;
mod output;
mod pdf;
mod pdf_steps;
mod play;
mod refs;
mod secure;
mod settings;
mod show;
mod table;
mod tools;
mod tree;
mod tree_ops;
mod tree_places;

pub(super) const ZH_TW: [&[(&str, &str)]; 35] = [
    base::ZH_TW,
    office::ZH_TW,
    doc::ZH_TW,
    refs::ZH_TW,
    mail::ZH_TW,
    mail_write::ZH_TW,
    mail_drafts::ZH_TW,
    mail_outbox::ZH_TW,
    mail_organize::ZH_TW,
    mail_contacts::ZH_TW,
    mail_migrate::ZH_TW,
    mail_notify::ZH_TW,
    mail_storage::ZH_TW,
    mail_rules::ZH_TW,
    mail_body::ZH_TW,
    mail_search::ZH_TW,
    mail_stages::ZH_TW,
    tools::ZH_TW,
    table::ZH_TW,
    calc::ZH_TW,
    data::ZH_TW,
    analysis::ZH_TW,
    output::ZH_TW,
    show::ZH_TW,
    motion::ZH_TW,
    play::ZH_TW,
    pdf::ZH_TW,
    pdf_steps::ZH_TW,
    secure::ZH_TW,
    tree::ZH_TW,
    tree_ops::ZH_TW,
    tree_places::ZH_TW,
    mark::ZH_TW,
    mark_menus::ZH_TW,
    settings::ZH_TW,
];
