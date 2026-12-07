//! Vietnamese ElyMail writing: the compose window and the sender's identity.

pub(super) const VI: &[(&str, &str)] = &[
    ("mail.write.title", "Thư mới"),
    ("mail.write.from", "Từ"),
    ("mail.write.plain", "Văn bản thuần"),
    ("mail.write.markdown", "Markdown"),
    ("mail.write.wrote", "Vào {date}, {sender} đã viết:"),
    ("mail.write.wrote_undated", "{sender} đã viết:"),
    (
        "mail.write.forwarded",
        "---------- Thư được chuyển tiếp ----------",
    ),
    ("mail.write.lead.from", "Từ: {value}"),
    ("mail.write.lead.date", "Ngày: {value}"),
    ("mail.write.lead.subject", "Chủ đề: {value}"),
    ("mail.write.lead.to", "Đến: {value}"),
    ("mail.write.lead.cc", "Cc: {value}"),
    (
        "mail.write.missing",
        "{n} tệp đính kèm chưa được tải xuống, nên chúng không được chuyển tiếp",
    ),
    (
        "mail.write.headers_only",
        "Chỉ có phần đầu của thư này được lưu, nên nội dung của nó không được trích dẫn",
    ),
    (
        "mail.write.sent_later",
        "Đã ở trong Hộp thư đi. Các thay đổi sau đó không có trong thư; chúng vẫn còn ở đây",
    ),
    ("mail.write.wait", "Hãy đợi đến khi thư vào Hộp thư đi"),
    ("mail.write.unnamed", "Tệp chưa có tên"),
    ("mail.write.reading", "Đang đọc {n} tệp; Gửi sẽ đợi chúng"),
    (
        "mail.write.no_account",
        "Hãy thêm một tài khoản trước khi viết thư",
    ),
    ("mail.write.link", "Liên kết thư này không mở được: {error}"),
    ("mail.write.unread", "Không bắt đầu được thư: {error}"),
    ("mail.write.unopened", "Cửa sổ thư không mở được: {error}"),
    (
        "mail.write.attach_failed",
        "Một tệp chưa được đính kèm: {error}",
    ),
    ("mail.write.discard.title", "Xóa thư nháp này?"),
    (
        "mail.write.discard.message",
        "Những gì bạn viết sẽ mất, ở đây và trong thư mục Thư nháp trên máy chủ.",
    ),
    ("mail.write.discard.go", "Xóa"),
    ("mail.identity.name", "Tên người gửi"),
    ("mail.identity.save", "Lưu tên và chữ ký"),
    ("mail.identity.saved", "Đã lưu tên và chữ ký"),
    (
        "mail.identity.unsaved",
        "Chưa lưu được tên và chữ ký: {error}",
    ),
    (
        "mail.identity.unread",
        "Không đọc được tên và chữ ký: {error}",
    ),
];
