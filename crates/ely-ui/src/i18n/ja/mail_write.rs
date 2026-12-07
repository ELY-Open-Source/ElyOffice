//! Japanese ElyMail writing: the compose window and the sender's identity.

pub(super) const JA: &[(&str, &str)] = &[
    ("mail.write.title", "新規メッセージ"),
    ("mail.write.from", "差出人"),
    ("mail.write.plain", "プレーンテキスト"),
    ("mail.write.markdown", "Markdown"),
    ("mail.write.wrote", "{date}、{sender} さんは書きました:"),
    ("mail.write.wrote_undated", "{sender} さんは書きました:"),
    (
        "mail.write.forwarded",
        "---------- 転送メッセージ ----------",
    ),
    ("mail.write.lead.from", "差出人: {value}"),
    ("mail.write.lead.date", "日付: {value}"),
    ("mail.write.lead.subject", "件名: {value}"),
    ("mail.write.lead.to", "宛先: {value}"),
    ("mail.write.lead.cc", "Cc: {value}"),
    (
        "mail.write.missing",
        "添付ファイル {n} 件はダウンロードされていないため、転送されません",
    ),
    (
        "mail.write.headers_only",
        "このメッセージはヘッダーしか保存されていないため、本文は引用されません",
    ),
    (
        "mail.write.sent_later",
        "送信トレイに入りました。その後の変更は含まれておらず、ここに残っています",
    ),
    (
        "mail.write.wait",
        "メッセージが送信トレイに入るまでお待ちください",
    ),
    ("mail.write.unnamed", "名前のないファイル"),
    (
        "mail.write.reading",
        "{n} 個のファイルを読み込んでいます。送信はその完了を待ちます",
    ),
    (
        "mail.write.no_account",
        "メールを書く前にアカウントを追加してください",
    ),
    ("mail.write.link", "このメールリンクは開けません: {error}"),
    (
        "mail.write.unread",
        "メッセージを作成できませんでした: {error}",
    ),
    (
        "mail.write.unopened",
        "メッセージのウィンドウを開けませんでした: {error}",
    ),
    (
        "mail.write.attach_failed",
        "ファイルを添付できませんでした: {error}",
    ),
    ("mail.write.discard.title", "この下書きを削除しますか?"),
    (
        "mail.write.discard.message",
        "書いた内容は、ここでもサーバーの下書きでも削除されます。",
    ),
    ("mail.write.discard.go", "削除"),
    ("mail.identity.name", "差出人名"),
    ("mail.identity.save", "名前と署名を保存"),
    ("mail.identity.saved", "名前と署名を保存しました"),
    (
        "mail.identity.unsaved",
        "名前と署名を保存できませんでした: {error}",
    ),
    (
        "mail.identity.unread",
        "名前と署名を読み取れませんでした: {error}",
    ),
];
