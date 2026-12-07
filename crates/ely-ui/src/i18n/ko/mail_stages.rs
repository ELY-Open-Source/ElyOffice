//! Korean mail stages messages.

pub(super) const KO: &[(&str, &str)] = &[
    (
        "mail.error.timeout_tls",
        "보안 연결을 시작하는 중에 응답이 없습니다. 프록시를 거치는 경우 프록시가 이 서버에 닿지 못할 수 있습니다. 다른 경로를 쓰거나 프록시를 끄십시오",
    ),
    ("mail.stage.connecting", "연결"),
    ("mail.stage.proxy", "프록시를 통한 연결"),
    ("mail.stage.greeting_wait", "인사말 대기"),
    ("mail.stage.tls", "보안 연결 시작"),
    (
        "mail.error.closed",
        "{detail} 중 서버가 응답하기 전에 연결이 닫혔습니다. 프록시를 거치는 경우 프록시가 이 서버의 포트를 차단할 수 있습니다. 다른 경로를 시도하거나 프록시를 끄세요",
    ),
    ("mail.stage.greeting", "서버와 인사"),
    ("mail.stage.login", "로그인"),
    ("mail.stage.logout", "로그아웃"),
    ("mail.stage.mailboxes", "사서함 목록 읽기"),
    ("mail.stage.capabilities", "서버 지원 기능 읽기"),
    ("mail.stage.identify", "서버에 앱 이름 알리기"),
    ("mail.stage.open", "사서함 열기"),
    ("mail.stage.open_drafts", "임시 보관함 폴더 열기"),
    ("mail.stage.open_change", "변경할 사서함 열기"),
    ("mail.stage.search_date", "날짜로 검색"),
    ("mail.stage.find_moved", "옮겨진 메시지 찾기"),
    ("mail.stage.flags", "플래그 읽기"),
    ("mail.stage.headers", "헤더 가져오기"),
    ("mail.stage.messages", "메시지 가져오기"),
    ("mail.stage.structures", "메시지 구조 읽기"),
    ("mail.stage.text", "메시지 본문 가져오기"),
    ("mail.stage.check", "메시지 확인"),
    ("mail.stage.change_flags", "플래그 변경"),
    ("mail.stage.move", "메시지 이동"),
    ("mail.stage.remove", "메시지 제거"),
    ("mail.stage.mark_draft", "이전 임시 보관 메시지 표시"),
    ("mail.stage.remove_draft", "이전 임시 보관 메시지 제거"),
    ("mail.stage.save_draft", "임시 보관 메시지 저장"),
    ("mail.stage.save_sent", "보낸 사본 저장"),
    ("mail.stage.send", "보내기"),
    ("mail.stage.accept", "서버의 수락 대기"),
    ("mail.stage.list", "메시지 목록 읽기"),
    ("mail.stage.fetch_one", "메시지 가져오기"),
    ("mail.stage.delete_one", "메시지 삭제"),
    (
        "mail.error.trust",
        "보낸 사람의 그림 설정을 저장하지 못했습니다: {error}",
    ),
    ("mail.error.connect", "연결할 수 없습니다({detail})"),
    (
        "mail.error.tls_failed",
        "보안 연결에 실패했습니다({detail})",
    ),
    (
        "mail.error.rejected",
        "서버가 로그인을 거부했습니다: {detail}",
    ),
    (
        "mail.error.outlook_held",
        "Outlook이 로그인은 받았지만 사서함을 열지 않았습니다({detail}). outlook.live.com에서 설정, 메일, 전달 및 IMAP을 열고 디바이스 및 앱이 IMAP을 사용하도록 허용을 켜십시오. 이미 켜져 있다면 account.live.com/activity를 열어 최근 활동에서 이 로그인을 찾아 본인이 맞음을 고른 뒤 다시 시도하십시오. 그래도 실패하면 Microsoft 지원에 문의하십시오",
    ),
    (
        "mail.error.outlook_smtp_disabled",
        "Microsoft가 이 사서함의 SMTP 로그인을 껐습니다({detail}). 개인 Outlook.com 계정에는 이를 다시 켜는 스위치가 없으므로 ElyMail은 이 계정에서 보낼 수 없습니다",
    ),
    ("mail.error.server", "서버가 거부했습니다: {detail}"),
    (
        "mail.error.protocol",
        "서버의 응답을 읽을 수 없습니다: {detail}",
    ),
    ("mail.error.timeout", "{detail} 중에 응답이 없습니다"),
    (
        "mail.error.vault",
        "시스템 자격 증명 저장소에 오류가 발생했습니다: {detail}",
    ),
    (
        "mail.error.no_secret",
        "이 계정의 비밀번호나 토큰이 자격 증명 저장소에 없어, 계정 설정에서 다시 입력하거나 다시 로그인해야 함",
    ),
    (
        "mail.error.local",
        "이 컴퓨터에 저장된 메일을 읽거나 쓸 수 없습니다: {detail}",
    ),
    (
        "mail.error.sign_in",
        "로그인이 완료되지 않았습니다: {detail}",
    ),
    (
        "mail.error.sign_in_again",
        "로그인이 만료되었습니다. 다시 로그인하세요: {detail}",
    ),
    (
        "mail.error.token.status",
        "로그인 서비스가 {status}를 반환했고, 응답을 읽을 수 없음",
    ),
    (
        "mail.error.token.unreachable",
        "로그인 서비스에 연결할 수 없음 ({detail})",
    ),
    (
        "mail.error.token.unreadable",
        "로그인 서비스의 응답을 읽을 수 없음 ({detail})",
    ),
    (
        "mail.error.token.stopped",
        "로그인 요청이 예기치 않게 중단됨 ({detail})",
    ),
    (
        "mail.error.token.id_token",
        "로그인 서비스가 준 신원 정보를 읽을 수 없음",
    ),
    (
        "mail.error.proxy.not_text",
        "프록시 설정 {from}의 값이 텍스트가 아니어서 읽을 수 없음",
    ),
    (
        "mail.error.proxy.port",
        "{from}의 {address} 포트가 범위를 벗어남",
    ),
    (
        "mail.error.proxy.unparsed",
        "{from}의 {address}를 해석할 수 없음: {detail}",
    ),
    (
        "mail.error.proxy.escaped",
        "{from}의 {address}에 이스케이프된 이름·암호가 있어 사용불가",
    ),
    (
        "mail.error.proxy.no_proxy",
        "켜진 시스템 프록시 {from}에 호스트나 포트가 없음",
    ),
    (
        "mail.error.proxy.unread",
        "시스템 프록시 {from}을 읽을 수 없음: {detail}",
    ),
    (
        "mail.error.proxy.host",
        "{host}는 잘못된 호스트명이라 프록시 우회를 모름: {detail}",
    ),
    (
        "mail.error.proxy.unsupported",
        "{kind}는 미지원이며 HTTP/HTTPS/SOCKS4/4A/5/5h만 가능",
    ),
    (
        "mail.error.proxy.no_address",
        "{host}에는 이 {kind} 프록시가 쓸 주소가 없음",
    ),
    (
        "mail.error.proxy.refused",
        "프록시가 메일 서버 연결을 거부함: {said}",
    ),
    (
        "mail.error.proxy.password",
        "프록시가 사용자 이름이나 암호를 거부함",
    ),
    ("mail.error.proxy.garbled", "프록시의 응답을 읽을 수 없음"),
    (
        "mail.error.proxy.too_long",
        "서버명이나 프록시 로그인명이 255바이트 초과라 SOCKS가 거부",
    ),
    (
        "mail.error.too_large",
        "메시지는 {size}이고, 서버는 최대 {limit}까지 받음",
    ),
    (
        "mail.error.no_8bit",
        "본문에 서버가 받지 않는 바이트가 있음",
    ),
    (
        "mail.error.no_utf8",
        "주소나 헤더에 서버가 받지 않는 문자가 있음",
    ),
    (
        "mail.error.no_xoauth2",
        "서버가 이 계정의 로그인 방식을 제공하지 않음",
    ),
    (
        "mail.error.no_login",
        "서버의 로그인 방식으로는 이 계정에 로그인할 수 없음",
    ),
    ("mail.error.unsupported", "서버가 {name}을 지원하지 않음"),
    (
        "mail.error.not_address",
        "유효한 메일 주소가 아님 ({address})",
    ),
    (
        "mail.error.unavailable.microsoft",
        "이 빌드에는 Microsoft 로그인이 없음: 클라이언트 ID 없이 빌드됨",
    ),
    (
        "mail.error.account_gone",
        "보내던 계정이 ElyMail에서 제거됨",
    ),
    (
        "mail.error.task_broke",
        "보내기 작업이 예기치 않게 중단되어, 메시지가 보내졌을 수도 있고 아닐 수도 있음: {detail}",
    ),
    (
        "mail.error.internal",
        "ElyMail 내부 오류이고 서버의 문제가 아니니, 개발자에게 알려 달라: {detail}",
    ),
    (
        "mail.error.earlier",
        "업그레이드 전에 남은 기록이며, 당시 원문만 있음: {detail}",
    ),
    ("mail.error.tls", "보안 연결을 쓸 수 없습니다: {error}"),
    (
        "mail.error.store",
        "메일 저장소가 열려 있지 않습니다: {error}",
    ),
];
