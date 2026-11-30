//! Traditional Chinese mail_rules messages.

pub(super) const ZH_TW: &[(&str, &str)] = &[
    ("mail.rules.field", "檢視"),
    ("mail.rules.from", "寄件者"),
    ("mail.rules.to", "收件者或副本"),
    ("mail.rules.subject", "主題"),
    ("mail.rules.words", "要找的文字"),
    ("mail.rules.action", "然後"),
    ("mail.rules.flag", "加標記"),
    ("mail.rules.archive", "封存"),
    ("mail.rules.move", "移到 {name}"),
    ("mail.rules.add", "新增規則"),
    ("mail.rules.remove", "刪除規則"),
    ("mail.rules.said", "{field}含「{words}」的新郵件：{action}"),
    ("mail.rules.unsaved", "規則沒能儲存：{error}"),
    ("mail.rules.unread", "規則讀不出：{error}"),
    ("mail.rules.refused", "有規則沒能執行：{error}"),
];
