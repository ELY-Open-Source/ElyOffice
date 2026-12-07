//! ElyMail's message files and mbox files.

pub(super) const EN: &[(&str, &str)] = &[
    ("mail.boxes.imported", "{name} (on this computer)"),
    ("mail.eml.save", "Save as EML…"),
    ("mail.eml.title", "Message File"),
    ("mail.eml.unread", "The message file could not be read"),
    (
        "mail.eml.unopened",
        "The message file did not open: {error}",
    ),
    ("mail.eml.unsaved", "The message was not saved: {error}"),
    ("mail.eml.saved", "Saved to {path}"),
    (
        "mail.eml.incomplete",
        "This message is not all here yet. It is downloading; save it again when it is done.",
    ),
    (
        "mail.eml.pictures",
        "{n} web pictures are not loaded from a message file.",
    ),
    ("mail.mbox.import", "Import MBOX…"),
    ("mail.mbox.importing", "Importing “{name}”…"),
    (
        "mail.mbox.imported",
        "Imported {n} messages into “{name}” on this computer",
    ),
    (
        "mail.mbox.imported.one",
        "Imported 1 message into “{name}” on this computer",
    ),
    (
        "mail.mbox.unimported",
        "The mbox file was not imported: {error}",
    ),
    ("mail.mbox.export", "Export as MBOX…"),
    (
        "mail.mbox.unexported",
        "The folder was not exported: {error}",
    ),
    (
        "mail.mbox.partial",
        "{n} messages were left out: only headers here, files not downloaded, or raw binary parts mbox would change.",
    ),
    (
        "mail.mbox.partial.one",
        "1 message was left out: only headers here, files not downloaded, or raw binary parts mbox would change.",
    ),
    ("mail.mbox.remove", "Remove Imported Folder…"),
    ("mail.mbox.remove_title", "Remove “{name}”?"),
    (
        "mail.mbox.remove_message",
        "Its messages are deleted from this computer. No server holds them.",
    ),
    ("mail.mbox.remove_go", "Remove"),
    ("mail.mbox.unremoved", "The folder was not removed: {error}"),
];

pub(super) const ZH_CN: &[(&str, &str)] = &[
    ("mail.boxes.imported", "{name}（本机）"),
    ("mail.eml.save", "另存为 EML…"),
    ("mail.eml.title", "邮件文件"),
    ("mail.eml.unread", "邮件文件读不出"),
    ("mail.eml.unopened", "邮件文件没能打开：{error}"),
    ("mail.eml.unsaved", "邮件没能保存：{error}"),
    ("mail.eml.saved", "已存到 {path}"),
    (
        "mail.eml.incomplete",
        "这封邮件还没全部下载，正在下载；下载完再另存。",
    ),
    ("mail.eml.pictures", "邮件文件里的 {n} 张网络图片不载入。"),
    ("mail.mbox.import", "导入 MBOX…"),
    ("mail.mbox.importing", "正在导入“{name}”…"),
    ("mail.mbox.imported", "已导入 {n} 封邮件到本机的“{name}”"),
    ("mail.mbox.imported.one", "已导入 1 封邮件到本机的“{name}”"),
    ("mail.mbox.unimported", "MBOX 文件没能导入：{error}"),
    ("mail.mbox.export", "导出为 MBOX…"),
    ("mail.mbox.unexported", "文件夹没能导出：{error}"),
    (
        "mail.mbox.partial",
        "{n} 封邮件未导出：只有邮件头、附件未下载，或含 mbox 换行会改坏的原始二进制内容。",
    ),
    (
        "mail.mbox.partial.one",
        "1 封邮件未导出：只有邮件头、附件未下载，或含 mbox 换行会改坏的原始二进制内容。",
    ),
    ("mail.mbox.remove", "删除导入的文件夹…"),
    ("mail.mbox.remove_title", "删除“{name}”？"),
    (
        "mail.mbox.remove_message",
        "其中的邮件从本机删去。服务器上没有它们。",
    ),
    ("mail.mbox.remove_go", "删除"),
    ("mail.mbox.unremoved", "文件夹没能删除：{error}"),
];
