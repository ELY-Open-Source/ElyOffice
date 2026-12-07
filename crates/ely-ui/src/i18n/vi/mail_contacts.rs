//! Vietnamese contacts for ElyMail.

pub(super) const VI: &[(&str, &str)] = &[
    ("mail.boxes.contacts", "Danh bạ"),
    ("mail.contacts.name", "Tên"),
    ("mail.contacts.address", "Địa chỉ email"),
    ("mail.contacts.add", "Thêm liên hệ"),
    ("mail.contacts.remove", "Gỡ liên hệ"),
    ("mail.contacts.import", "Nhập vCard…"),
    ("mail.contacts.export", "Xuất vCard…"),
    (
        "mail.contacts.empty",
        "Chưa có liên hệ nào. Những người bạn gửi thư sẽ được thêm vào đây.",
    ),
    ("mail.contacts.unread", "Không đọc được danh bạ: {error}"),
    ("mail.contacts.unsaved", "Chưa lưu được liên hệ: {error}"),
    (
        "mail.contacts.imported",
        "Đã nhập: thêm {added}, đổi tên {renamed}, {unchanged} đã có sẵn; {skipped} thẻ không có địa chỉ",
    ),
    (
        "mail.contacts.unimported",
        "Chưa nhập được tệp vCard: {error}",
    ),
    (
        "mail.contacts.unexported",
        "Chưa xuất được danh bạ: {error}",
    ),
];
