//! Korean mail outbox messages.

pub(super) const KO: &[(&str, &str)] = &[
    ("mail.boxes.outbox", "보낼 편지함"),
    ("mail.outbox.pick", "상태를 볼 메시지를 고르십시오"),
    ("mail.outbox.state", "상태"),
    ("mail.outbox.queued_at", "대기열에 넣은 시각"),
    ("mail.outbox.tried_at", "마지막 시도"),
    ("mail.outbox.message_id", "Message-ID"),
    ("mail.outbox.queued", "대기 중"),
    ("mail.outbox.waiting", "서버를 기다리는 중: {error}"),
    ("mail.outbox.sending", "보내는 중"),
    (
        "mail.outbox.accepted",
        "서버가 받았습니다. 보낸 편지함에 사본을 저장하는 중입니다",
    ),
    (
        "mail.outbox.unfiled",
        "서버가 받았지만 보낸 편지함에 사본을 저장하지 못했습니다: {error}",
    ),
    (
        "mail.outbox.filing_later",
        "서버가 받았지만 보낸 편지함 사본은 서버를 기다립니다: {error}. 다음 동기화 때 다시 시도합니다.",
    ),
    ("mail.outbox.failed", "실패: {error}"),
    ("mail.outbox.unsure", "결과 알 수 없음: {error}"),
    (
        "mail.outbox.stopped",
        "결과 알 수 없음: 보내는 중에 ElyMail이 멈췄습니다",
    ),
    ("mail.outbox.cancelled", "취소됨"),
    (
        "mail.outbox.unsure_help",
        "서버에 이 메시지가 있을 수 있습니다. ElyMail은 저절로 다시 보내지 않습니다. 보낸 편지함을 확인하거나 받는 사람에게 물어본 뒤, 여기서 제거하거나 다시 보내십시오.",
    ),
    (
        "mail.outbox.accepted_help",
        "받았다는 것은 서버가 메시지를 받았다는 뜻이지, 전달되었거나 읽혔다는 뜻이 아닙니다.",
    ),
    ("mail.outbox.retry", "다시 시도"),
    ("mail.outbox.send", "보내기"),
    ("mail.outbox.send_again", "그래도 다시 보내기"),
    ("mail.outbox.cancel", "보내기 취소"),
    ("mail.outbox.edit", "편집"),
    ("mail.outbox.forget", "제거"),
    ("mail.outbox.file_again", "사본 다시 저장"),
    ("mail.outbox.sent", "서버가 메시지를 받았습니다"),
    (
        "mail.outbox.offline",
        "아직 전송되지 않음: {error}. 메시지는 보낼 편지함에서 대기하며 다음 동기화 시 또는 보낼 편지함에서 “다시 시도”를 선택할 때 다시 시도됩니다. 보낼 편지함에서 취소할 수 있습니다.",
    ),
    (
        "mail.outbox.failed_toast",
        "보내지 못했습니다: {error}. 메시지는 보낼 편지함에 남습니다.",
    ),
    (
        "mail.outbox.unsure_toast",
        "서버에 메시지가 있을 수 있지만 확인해 주지 않았습니다: {error}. 저절로 다시 보내지 않으니 보낼 편지함을 보십시오.",
    ),
    (
        "mail.outbox.unfiled_toast",
        "보냈지만 보낸 편지함에 사본을 저장하지 못했습니다: {error}. 사본만 다시 시도합니다.",
    ),
    (
        "mail.outbox.unfiled_later",
        "보냈지만 보낸 편지함 사본을 위한 서버에 연결하지 못했습니다: {error}. 다음 동기화 때 사본을 다시 시도하며, 메시지를 다시 보내지는 않습니다.",
    ),
    (
        "mail.outbox.no_sent_folder",
        "계정에 보낸 편지함 폴더가 없습니다",
    ),
    (
        "mail.outbox.unread",
        "보낼 편지함을 읽을 수 없습니다: {error}",
    ),
    (
        "mail.outbox.unsaved",
        "보낼 편지함을 업데이트하지 못했습니다: {error}",
    ),
    (
        "mail.outbox.unqueued",
        "메시지를 보낼 편지함에 넣지 못했습니다: {error}",
    ),
    ("mail.outbox.copy", "보낸 편지함에 사본 저장"),
    (
        "mail.outbox.copy_note",
        "여기서는 기본으로 꺼져 있습니다. 이 제공업체는 보낸 메일을 스스로 보관합니다.",
    ),
    (
        "mail.outbox.unsaved_choice",
        "보낸 편지함 사본 설정을 저장하지 못했습니다: {error}",
    ),
    ("mail.outbox.files_size", "첨부 파일: {size}"),
    (
        "mail.outbox.too_large",
        "전체 약 {size}입니다. {address}의 서버는 최대 {limit}까지 받습니다",
    ),
    (
        "mail.outbox.quit.title",
        "보내지 않은 메일을 두고 종료하시겠습니까?",
    ),
    (
        "mail.outbox.quit.message",
        "보낼 편지함의 메시지 {n}개가 아직 끝나지 않았습니다. ElyMail은 종료한 뒤에는 보내지 않으며, 다음에 열 때 다시 시도합니다.",
    ),
    (
        "mail.outbox.quit.message.one",
        "보낼 편지함의 메시지 1개가 아직 끝나지 않았습니다. ElyMail은 종료한 뒤에는 보내지 않으며, 다음에 열 때 다시 시도합니다.",
    ),
    (
        "mail.outbox.quit.sending",
        "지금 하나를 보내는 중입니다. 종료하면 그 결과를 알 수 없게 될 수 있습니다.",
    ),
    ("mail.outbox.quit.go", "종료"),
];
