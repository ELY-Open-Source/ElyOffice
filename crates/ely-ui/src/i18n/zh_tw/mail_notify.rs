//! Traditional Chinese mail_notify messages.

pub(super) const ZH_TW: &[(&str, &str)] = &[
    ("mail.notify.title", "新郵件"),
    ("mail.notify.body.one", "來自 {senders}"),
    ("mail.notify.body", "{count} 封新郵件，來自 {senders}"),
    ("mail.notify.more", "{senders} 等"),
    ("mail.file.downloading", "正在下載這封郵件及其附件…"),
    ("mail.file.download_failed", "附件沒能下載：{error}"),
    ("mail.file.unread", "附件讀不出：{error}"),
    ("mail.file.unsaved", "附件沒能儲存：{error}"),
    ("mail.file.saved", "已儲存 {name}"),
    ("mail.file.unopened", "附件沒能開啟：{error}"),
    ("mail.file.unsafe", "這類檔案可以執行程式，這裡不直接開啟。請先另存，信任寄件者再自行開啟。"),
];
