//! Vietnamese ElyMail outbox and how sends end.

pub(super) const VI: &[(&str, &str)] = &[
    ("mail.boxes.outbox", "Hộp thư đi"),
    ("mail.outbox.pick", "Chọn một thư để xem tình trạng của nó"),
    ("mail.outbox.state", "Trạng thái"),
    ("mail.outbox.queued_at", "Vào hàng đợi"),
    ("mail.outbox.tried_at", "Lần thử gần nhất"),
    ("mail.outbox.message_id", "Message-ID"),
    ("mail.outbox.queued", "Đang chờ gửi"),
    ("mail.outbox.waiting", "Đang đợi máy chủ: {error}"),
    ("mail.outbox.sending", "Đang gửi"),
    (
        "mail.outbox.accepted",
        "Máy chủ đã nhận; bản sao đang được lưu vào Thư đã gửi",
    ),
    (
        "mail.outbox.unfiled",
        "Máy chủ đã nhận; bản sao chưa được lưu vào Thư đã gửi: {error}",
    ),
    (
        "mail.outbox.filing_later",
        "Máy chủ đã nhận; bản sao cho Thư đã gửi đang đợi máy chủ: {error}. Sẽ thử lại ở lần đồng bộ tới.",
    ),
    ("mail.outbox.failed", "Thất bại: {error}"),
    ("mail.outbox.unsure", "Không rõ kết quả: {error}"),
    (
        "mail.outbox.stopped",
        "Không rõ kết quả: ElyMail đã dừng trong khi gửi thư này",
    ),
    ("mail.outbox.cancelled", "Đã hủy"),
    (
        "mail.outbox.unsure_help",
        "Máy chủ có thể đã có thư này. ElyMail không tự gửi lại. Hãy kiểm tra Thư đã gửi hoặc hỏi một người nhận, rồi gỡ thư ở đây hoặc gửi lại.",
    ),
    (
        "mail.outbox.accepted_help",
        "Đã nhận nghĩa là máy chủ đã nhận thư, không có nghĩa là thư đã được chuyển đến hay đã được đọc.",
    ),
    ("mail.outbox.retry", "Thử lại"),
    ("mail.outbox.send", "Gửi"),
    ("mail.outbox.send_again", "Vẫn gửi lại"),
    ("mail.outbox.cancel", "Hủy gửi"),
    ("mail.outbox.edit", "Sửa"),
    ("mail.outbox.forget", "Gỡ"),
    ("mail.outbox.file_again", "Lưu lại bản sao"),
    ("mail.outbox.sent", "Máy chủ đã nhận thư"),
    (
        "mail.outbox.offline",
        "Chưa gửi: {error}. Thư đang chờ trong Hộp thư đi và sẽ được thử gửi lại vào lần đồng bộ tiếp theo hoặc khi chọn “Thử lại” tại đó. Có thể hủy gửi tại đó.",
    ),
    (
        "mail.outbox.failed_toast",
        "Chưa gửi: {error}. Thư vẫn ở trong Hộp thư đi.",
    ),
    (
        "mail.outbox.unsure_toast",
        "Máy chủ có thể đã có thư nhưng không xác nhận: {error}. Thư không được tự gửi lại; hãy xem Hộp thư đi.",
    ),
    (
        "mail.outbox.unfiled_toast",
        "Đã gửi, nhưng bản sao chưa được lưu vào Thư đã gửi: {error}. Chỉ bản sao được thử lại.",
    ),
    (
        "mail.outbox.unfiled_later",
        "Đã gửi, nhưng không kết nối được máy chủ để lưu bản sao vào Thư đã gửi: {error}. Bản sao sẽ được thử lại ở lần đồng bộ tới; thư không bị gửi lại.",
    ),
    (
        "mail.outbox.no_sent_folder",
        "tài khoản không có thư mục Thư đã gửi",
    ),
    ("mail.outbox.unread", "Không đọc được Hộp thư đi: {error}"),
    (
        "mail.outbox.unsaved",
        "Chưa cập nhật được Hộp thư đi: {error}",
    ),
    (
        "mail.outbox.unqueued",
        "Chưa đưa được thư vào Hộp thư đi: {error}",
    ),
    ("mail.outbox.copy", "Lưu một bản sao vào Thư đã gửi"),
    (
        "mail.outbox.copy_note",
        "Mặc định tắt ở đây: nhà cung cấp này tự lưu thư đã gửi.",
    ),
    (
        "mail.outbox.unsaved_choice",
        "Chưa lưu được lựa chọn về bản sao trong Thư đã gửi: {error}",
    ),
    ("mail.outbox.files_size", "Tệp đính kèm: {size}"),
    (
        "mail.outbox.too_large",
        "Tổng cộng khoảng {size}; máy chủ của {address} nhận tối đa {limit}",
    ),
    ("mail.outbox.quit.title", "Thoát khi còn thư chưa gửi?"),
    (
        "mail.outbox.quit.message",
        "{n} thư trong Hộp thư đi chưa xong. ElyMail không gửi chúng sau khi thoát; nó sẽ thử lại vào lần mở tới.",
    ),
    (
        "mail.outbox.quit.message.one",
        "1 thư trong Hộp thư đi chưa xong. ElyMail không gửi thư đó sau khi thoát; nó sẽ thử lại vào lần mở tới.",
    ),
    (
        "mail.outbox.quit.sending",
        "Có một thư đang được gửi ngay lúc này; thoát có thể khiến kết quả của nó không rõ.",
    ),
    ("mail.outbox.quit.go", "Thoát"),
];
