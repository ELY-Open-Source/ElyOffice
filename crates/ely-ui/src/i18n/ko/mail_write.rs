//! Korean mail write messages.

pub(super) const KO: &[(&str, &str)] = &[
    ("mail.write.title", "새 메시지"),
    ("mail.write.from", "보낸 사람"),
    ("mail.write.plain", "일반 텍스트"),
    ("mail.write.markdown", "Markdown"),
    ("mail.write.wrote", "{date}에 {sender} 님이 작성:"),
    ("mail.write.wrote_undated", "{sender} 님이 작성:"),
    (
        "mail.write.forwarded",
        "---------- 전달된 메시지 ----------",
    ),
    ("mail.write.lead.from", "보낸 사람: {value}"),
    ("mail.write.lead.date", "날짜: {value}"),
    ("mail.write.lead.subject", "제목: {value}"),
    ("mail.write.lead.to", "받는 사람: {value}"),
    ("mail.write.lead.cc", "참조: {value}"),
    (
        "mail.write.missing",
        "첨부 파일 {n}개를 다운로드하지 않아 전달하지 않습니다",
    ),
    (
        "mail.write.headers_only",
        "이 메시지는 헤더만 보관되어 있어 본문을 인용하지 않습니다",
    ),
    (
        "mail.write.sent_later",
        "보낼 편지함에 있습니다. 그 뒤에 바꾼 내용은 들어 있지 않으며 여기에 그대로 있습니다",
    ),
    (
        "mail.write.wait",
        "메시지가 보낼 편지함에 들어갈 때까지 기다리십시오",
    ),
    ("mail.write.unnamed", "이름 없는 파일"),
    (
        "mail.write.reading",
        "파일 {n}개를 읽는 중입니다. 보내기는 이를 기다립니다",
    ),
    ("mail.write.no_account", "쓰기 전에 계정을 추가하십시오"),
    ("mail.write.link", "이 메일 링크를 열 수 없습니다: {error}"),
    ("mail.write.unread", "메시지를 시작하지 못했습니다: {error}"),
    (
        "mail.write.unopened",
        "메시지 창이 열리지 않았습니다: {error}",
    ),
    (
        "mail.write.attach_failed",
        "파일을 첨부하지 못했습니다: {error}",
    ),
    (
        "mail.write.discard.title",
        "이 임시 보관 메시지를 삭제하시겠습니까?",
    ),
    (
        "mail.write.discard.message",
        "쓴 내용이 여기서도 서버의 임시 보관함에서도 사라집니다.",
    ),
    ("mail.write.discard.go", "삭제"),
    ("mail.identity.name", "보낸 사람 이름"),
    ("mail.identity.save", "이름과 서명 저장"),
    ("mail.identity.saved", "이름과 서명을 저장했습니다"),
    (
        "mail.identity.unsaved",
        "이름과 서명을 저장하지 못했습니다: {error}",
    ),
    (
        "mail.identity.unread",
        "이름과 서명을 읽을 수 없습니다: {error}",
    ),
];
