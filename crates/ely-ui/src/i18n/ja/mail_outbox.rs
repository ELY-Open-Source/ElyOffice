//! Japanese ElyMail outbox and how sends end.

pub(super) const JA: &[(&str, &str)] = &[
    ("mail.boxes.outbox", "送信トレイ"),
    (
        "mail.outbox.pick",
        "状況を確認するメッセージを選んでください",
    ),
    ("mail.outbox.state", "状態"),
    ("mail.outbox.queued_at", "送信待ちにした日時"),
    ("mail.outbox.tried_at", "最後に試した日時"),
    ("mail.outbox.message_id", "Message-ID"),
    ("mail.outbox.queued", "送信待ち"),
    ("mail.outbox.waiting", "サーバーを待っています: {error}"),
    ("mail.outbox.sending", "送信中"),
    (
        "mail.outbox.accepted",
        "サーバーが受け付けました。コピーを送信済みに保存しています",
    ),
    (
        "mail.outbox.unfiled",
        "サーバーが受け付けましたが、コピーを送信済みに保存できませんでした: {error}",
    ),
    (
        "mail.outbox.filing_later",
        "サーバーが受け付けましたが、送信済みのコピーはサーバーを待っています: {error}。次回の同期でもう一度試します。",
    ),
    ("mail.outbox.failed", "失敗しました: {error}"),
    ("mail.outbox.unsure", "結果は不明です: {error}"),
    (
        "mail.outbox.stopped",
        "結果は不明です: 送信中に ElyMail が停止しました",
    ),
    ("mail.outbox.cancelled", "キャンセル済み"),
    (
        "mail.outbox.unsure_help",
        "サーバーにはこのメッセージが届いている可能性があります。ElyMail が自動で再送することはありません。送信済みを確認するか受信者に問い合わせてから、ここで削除するか、もう一度送信してください。",
    ),
    (
        "mail.outbox.accepted_help",
        "受け付け済みとは、サーバーが受け取ったという意味で、配信されたり読まれたりしたという意味ではありません。",
    ),
    ("mail.outbox.retry", "再試行"),
    ("mail.outbox.send", "送信"),
    ("mail.outbox.send_again", "それでも再送信"),
    ("mail.outbox.cancel", "送信をキャンセル"),
    ("mail.outbox.edit", "編集"),
    ("mail.outbox.forget", "削除"),
    ("mail.outbox.file_again", "コピーをもう一度保存"),
    ("mail.outbox.sent", "サーバーがメッセージを受け付けました"),
    (
        "mail.outbox.offline",
        "まだ送信されていません：{error}。メッセージは送信トレイで待機し、次回の同期時または送信トレイで「再試行」を選択したときに再試行されます。送信トレイからキャンセルできます。",
    ),
    (
        "mail.outbox.failed_toast",
        "送信されませんでした: {error}。メッセージは送信トレイに残っています。",
    ),
    (
        "mail.outbox.unsure_toast",
        "サーバーにメッセージが届いた可能性がありますが、確認されませんでした: {error}。自動では再送しません。送信トレイを確認してください。",
    ),
    (
        "mail.outbox.unfiled_toast",
        "送信しましたが、コピーを送信済みに保存できませんでした: {error}。コピーの保存だけをもう一度試します。",
    ),
    (
        "mail.outbox.unfiled_later",
        "送信しましたが、送信済みのコピーを保存するサーバーに接続できませんでした: {error}。コピーは次回の同期でもう一度試し、メッセージは再送しません。",
    ),
    (
        "mail.outbox.no_sent_folder",
        "このアカウントには送信済みフォルダーがありません",
    ),
    (
        "mail.outbox.unread",
        "送信トレイを読み取れませんでした: {error}",
    ),
    (
        "mail.outbox.unsaved",
        "送信トレイを更新できませんでした: {error}",
    ),
    (
        "mail.outbox.unqueued",
        "メッセージを送信トレイに入れられませんでした: {error}",
    ),
    ("mail.outbox.copy", "送信済みにコピーを保存"),
    (
        "mail.outbox.copy_note",
        "このプロバイダーは送信したメールを自分で保存するため、ここでは既定でオフです。",
    ),
    (
        "mail.outbox.unsaved_choice",
        "送信済みのコピーの設定を保存できませんでした: {error}",
    ),
    ("mail.outbox.files_size", "添付ファイル: {size}"),
    (
        "mail.outbox.too_large",
        "合計で約 {size} です。{address} のサーバーが受け付けるのは最大 {limit} です",
    ),
    (
        "mail.outbox.quit.title",
        "未送信のメールがあります。終了しますか?",
    ),
    (
        "mail.outbox.quit.message",
        "送信トレイのメッセージ {n} 件がまだ完了していません。ElyMail は終了後には送信せず、次に起動したときにもう一度試します。",
    ),
    (
        "mail.outbox.quit.message.one",
        "送信トレイのメッセージ 1 件がまだ完了していません。ElyMail は終了後には送信せず、次に起動したときにもう一度試します。",
    ),
    (
        "mail.outbox.quit.sending",
        "1 件は送信中です。終了すると結果が不明になる可能性があります。",
    ),
    ("mail.outbox.quit.go", "終了"),
];
