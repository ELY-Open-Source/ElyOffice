//! Traditional Chinese mail_contacts messages.

pub(super) const ZH_TW: &[(&str, &str)] = &[
    ("mail.boxes.contacts", "聯絡人"),
    ("mail.contacts.name", "姓名"),
    ("mail.contacts.address", "郵件地址"),
    ("mail.contacts.add", "新增聯絡人"),
    ("mail.contacts.remove", "刪除聯絡人"),
    ("mail.contacts.import", "匯入 vCard…"),
    ("mail.contacts.export", "匯出 vCard…"),
    ("mail.contacts.empty", "還沒有聯絡人。寫過信的人會加在這裡。"),
    ("mail.contacts.unread", "聯絡人讀不出：{error}"),
    ("mail.contacts.unsaved", "聯絡人沒能儲存：{error}"),
    ("mail.contacts.imported", "已匯入：新增 {added} 個，改名 {renamed} 個，已有 {unchanged} 個；{skipped} 張卡片沒有地址"),
    ("mail.contacts.unimported", "vCard 檔案沒能匯入：{error}"),
    ("mail.contacts.unexported", "聯絡人沒能匯出：{error}"),
];
