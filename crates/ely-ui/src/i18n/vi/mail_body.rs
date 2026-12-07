//! Vietnamese mail body menu messages.

pub(super) const VI: &[(&str, &str)] = &[
    ("mail.body.copy", "Sao chép"),
    ("mail.body.copy_link", "Sao chép địa chỉ liên kết"),
    ("mail.body.copy_picture", "Sao chép hình ảnh"),
    ("mail.body.save_picture", "Lưu hình ảnh thành…"),
    (
        "mail.body.blocked",
        "Hãy tải các hình ảnh ở trên trước để sao chép hoặc lưu hình này.",
    ),
    (
        "mail.body.uncopied",
        "Không sao chép được hình ảnh: {error}",
    ),
    ("mail.body.unsaved", "Không lưu được hình ảnh: {error}"),
    ("mail.body.picture_name", "hình ảnh"),
];
