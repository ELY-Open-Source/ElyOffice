//! Traditional Chinese mail_drafts messages.

pub(super) const ZH_TW: &[(&str, &str)] = &[
    ("mail.boxes.drafts", "草稿"),
    ("mail.drafts.pick", "選一份草稿檢視"),
    ("mail.drafts.to", "收件者"),
    ("mail.drafts.cc", "副本"),
    ("mail.drafts.bcc", "密件副本"),
    ("mail.drafts.saved", "儲存於"),
    ("mail.drafts.continue", "繼續寫"),
    ("mail.drafts.delete", "刪除草稿…"),
    ("mail.drafts.kept", "這封郵件存在草稿裡"),
    ("mail.drafts.unkept", "草稿沒有儲存：{error}"),
    ("mail.drafts.undropped", "草稿沒有刪除：{error}"),
    ("mail.drafts.unread", "草稿讀不出：{error}"),
    ("mail.drafts.up", "同時把草稿存到伺服器的草稿匣"),
    ("mail.drafts.unsaved_choice", "草稿的設定沒有儲存：{error}"),
    ("mail.drafts.no_folder", "已存在本機。伺服器還沒有列出草稿匣。"),
    ("mail.drafts.server_failed", "已存在本機。伺服器上的副本沒有存下：{error}"),
    ("mail.drafts.server_stale", "伺服器的草稿匣裡可能仍留著舊的副本：{error}"),
];
