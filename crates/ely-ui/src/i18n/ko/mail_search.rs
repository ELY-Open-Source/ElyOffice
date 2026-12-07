//! Korean mail search messages.

pub(super) const KO: &[(&str, &str)] = &[
    ("mail.search", "메일 검색"),
    ("mail.search.in", "검색 범위"),
    ("mail.search.all", "모든 곳"),
    ("mail.search.from", "보낸 사람"),
    ("mail.search.to", "받는 사람"),
    ("mail.search.subject", "제목"),
    ("mail.search.body", "본문"),
    ("mail.search.files", "첨부 파일 이름"),
    ("mail.search.any_time", "모든 날짜"),
    (
        "mail.search.local",
        "모든 계정에서 이 컴퓨터에 보관된 메일을 검색했습니다.",
    ),
    (
        "mail.search.headers",
        "모든 계정에서 이 컴퓨터에 보관된 메일을 검색했습니다. {count}개는 헤더만 있어 본문을 검색하지 않았습니다.",
    ),
    ("mail.search.none", "일치하는 메시지 없음"),
];
