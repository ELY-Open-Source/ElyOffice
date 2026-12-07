//! Vietnamese ElyMail: what a server went quiet during.

pub(super) const VI: &[(&str, &str)] = &[
    (
        "mail.error.timeout_tls",
        "không có phản hồi khi bắt đầu kết nối bảo mật. Nếu đi qua proxy, có thể proxy không kết nối được máy chủ này: hãy thử đường khác, hoặc tắt proxy",
    ),
    ("mail.stage.connecting", "kết nối"),
    ("mail.stage.proxy", "kết nối qua proxy"),
    ("mail.stage.greeting_wait", "đợi lời chào"),
    ("mail.stage.tls", "bắt đầu kết nối an toàn"),
    (
        "mail.error.closed",
        "kết nối đã đóng khi {detail}, trước khi máy chủ phản hồi. Nếu đi qua proxy, proxy có thể chặn cổng của máy chủ này: thử tuyến khác hoặc tắt proxy",
    ),
    ("mail.stage.greeting", "chào máy chủ"),
    ("mail.stage.login", "đăng nhập"),
    ("mail.stage.logout", "đăng xuất"),
    ("mail.stage.mailboxes", "liệt kê hộp thư"),
    (
        "mail.stage.capabilities",
        "đọc các tính năng máy chủ hỗ trợ",
    ),
    ("mail.stage.identify", "báo tên ứng dụng cho máy chủ"),
    ("mail.stage.open", "mở hộp thư"),
    ("mail.stage.open_drafts", "mở thư mục thư nháp"),
    ("mail.stage.open_change", "mở hộp thư để thay đổi"),
    ("mail.stage.search_date", "tìm theo ngày"),
    ("mail.stage.find_moved", "tìm một thư đã bị chuyển"),
    ("mail.stage.flags", "đọc cờ"),
    ("mail.stage.headers", "tải phần đầu thư"),
    ("mail.stage.messages", "tải thư"),
    ("mail.stage.structures", "đọc cấu trúc thư"),
    ("mail.stage.text", "tải nội dung thư"),
    ("mail.stage.check", "kiểm tra thư"),
    ("mail.stage.change_flags", "thay đổi cờ"),
    ("mail.stage.move", "chuyển thư"),
    ("mail.stage.remove", "gỡ thư"),
    ("mail.stage.mark_draft", "đánh dấu thư nháp cũ"),
    ("mail.stage.remove_draft", "gỡ thư nháp cũ"),
    ("mail.stage.save_draft", "lưu thư nháp"),
    ("mail.stage.save_sent", "lưu bản sao đã gửi"),
    ("mail.stage.send", "gửi"),
    ("mail.stage.accept", "đợi máy chủ chấp nhận"),
    ("mail.stage.list", "liệt kê thư"),
    ("mail.stage.fetch_one", "tải thư"),
    ("mail.stage.delete_one", "xóa thư"),
    (
        "mail.error.trust",
        "Chưa lưu được cài đặt ảnh của người gửi: {error}",
    ),
    ("mail.error.connect", "không kết nối được ({detail})"),
    (
        "mail.error.tls_failed",
        "kết nối bảo mật thất bại ({detail})",
    ),
    (
        "mail.error.rejected",
        "máy chủ đã từ chối đăng nhập: {detail}",
    ),
    (
        "mail.error.outlook_held",
        "Outlook đã nhận đăng nhập nhưng không mở hộp thư ({detail}). Trên outlook.live.com, hãy mở Cài đặt → Thư → Chuyển tiếp và IMAP, rồi bật “Cho phép thiết bị và ứng dụng sử dụng IMAP”. Nếu đã bật, hãy mở account.live.com/activity, tìm lần đăng nhập này trong “Hoạt động gần đây”, chọn “Đây là tôi” rồi thử lại. Nếu vẫn thất bại, hãy hỏi bộ phận hỗ trợ của Microsoft",
    ),
    (
        "mail.error.outlook_smtp_disabled",
        "Microsoft đã tắt đăng nhập SMTP cho hộp thư này ({detail}). Tài khoản Outlook.com cá nhân không có công tắc để bật lại, nên ElyMail không thể gửi thư từ tài khoản đó",
    ),
    ("mail.error.server", "máy chủ đã từ chối: {detail}"),
    (
        "mail.error.protocol",
        "không đọc được phản hồi của máy chủ: {detail}",
    ),
    ("mail.error.timeout", "không có phản hồi khi {detail}"),
    (
        "mail.error.vault",
        "kho thông tin đăng nhập của hệ thống gặp lỗi: {detail}",
    ),
    (
        "mail.error.no_secret",
        "không có mật khẩu hoặc token đã lưu cho tài khoản này; hãy nhập lại trong Cài đặt tài khoản hoặc đăng nhập lại",
    ),
    (
        "mail.error.local",
        "không đọc hoặc ghi được thư lưu trên máy tính này: {detail}",
    ),
    ("mail.error.sign_in", "chưa đăng nhập xong: {detail}"),
    (
        "mail.error.sign_in_again",
        "phiên đăng nhập đã hết hạn; hãy đăng nhập lại: {detail}",
    ),
    (
        "mail.error.token.status",
        "dịch vụ đăng nhập trả về {status}, và không đọc được phản hồi",
    ),
    (
        "mail.error.token.unreachable",
        "không kết nối được với dịch vụ đăng nhập ({detail})",
    ),
    (
        "mail.error.token.unreadable",
        "không đọc được phản hồi của dịch vụ đăng nhập ({detail})",
    ),
    (
        "mail.error.token.stopped",
        "yêu cầu đăng nhập dừng đột ngột ({detail})",
    ),
    (
        "mail.error.token.id_token",
        "không đọc được thông tin danh tính từ dịch vụ đăng nhập",
    ),
    (
        "mail.error.proxy.not_text",
        "{from} không phải văn bản và không đọc được",
    ),
    (
        "mail.error.proxy.port",
        "cổng của {address} trong {from} nằm ngoài phạm vi",
    ),
    (
        "mail.error.proxy.unparsed",
        "không đọc được {address} trong {from}: {detail}",
    ),
    (
        "mail.error.proxy.escaped",
        "{address} trong {from} có tên hoặc mật khẩu dạng thoát; hãy bỏ dạng thoát",
    ),
    (
        "mail.error.proxy.no_proxy",
        "{from} đang bật, nhưng không ghi máy chủ hoặc cổng proxy",
    ),
    (
        "mail.error.proxy.unread",
        "không đọc được cài đặt proxy {from}: {detail}",
    ),
    (
        "mail.error.proxy.host",
        "{host} không phải tên máy hợp lệ, nên không rõ có bỏ qua proxy không: {detail}",
    ),
    (
        "mail.error.proxy.unsupported",
        "không hỗ trợ proxy {kind}; chỉ HTTP, HTTPS, SOCKS4, SOCKS4A, SOCKS5 và SOCKS5h",
    ),
    (
        "mail.error.proxy.no_address",
        "{host} không có địa chỉ nào mà proxy {kind} dùng được",
    ),
    (
        "mail.error.proxy.refused",
        "proxy từ chối máy chủ thư: {said}",
    ),
    (
        "mail.error.proxy.password",
        "proxy từ chối tên người dùng hoặc mật khẩu",
    ),
    (
        "mail.error.proxy.garbled",
        "không đọc được câu trả lời của proxy",
    ),
    (
        "mail.error.proxy.too_long",
        "tên máy chủ hoặc tên đăng nhập proxy vượt 255 byte; SOCKS không nhận",
    ),
    (
        "mail.error.too_large",
        "thư này {size}; máy chủ nhận tối đa {limit}",
    ),
    (
        "mail.error.no_8bit",
        "nội dung thư có byte mà máy chủ không nhận",
    ),
    (
        "mail.error.no_utf8",
        "địa chỉ hoặc tiêu đề có ký tự mà máy chủ không nhận",
    ),
    (
        "mail.error.no_xoauth2",
        "máy chủ không cung cấp cách đăng nhập của tài khoản này",
    ),
    (
        "mail.error.no_login",
        "không cách đăng nhập nào của máy chủ nhận tài khoản này",
    ),
    ("mail.error.unsupported", "máy chủ không hỗ trợ {name}"),
    (
        "mail.error.not_address",
        "không phải địa chỉ thư hợp lệ ({address})",
    ),
    (
        "mail.error.unavailable.microsoft",
        "bản dựng này không có đăng nhập Microsoft: dựng mà không có client ID",
    ),
    (
        "mail.error.account_gone",
        "tài khoản gửi đã bị gỡ khỏi ElyMail",
    ),
    (
        "mail.error.task_broke",
        "tác vụ gửi dừng đột ngột; thư có thể đã gửi hoặc chưa: {detail}",
    ),
    (
        "mail.error.internal",
        "lỗi nội bộ của ElyMail, không phải máy chủ; hãy báo cho nhà phát triển: {detail}",
    ),
    (
        "mail.error.earlier",
        "ghi chú cũ từ trước khi nâng cấp, chỉ còn nguyên văn: {detail}",
    ),
    ("mail.error.tls", "Không có kết nối bảo mật: {error}"),
    ("mail.error.store", "Kho thư chưa được mở: {error}"),
];
