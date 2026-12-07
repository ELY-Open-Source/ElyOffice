//! Japanese ElyMail: what a server went quiet during.

pub(super) const JA: &[(&str, &str)] = &[
    (
        "mail.error.timeout_tls",
        "安全な接続の開始中に応答がありません。プロキシを経由している場合、プロキシがこのサーバーに届いていない可能性があります。別の経路を試すか、プロキシをオフにしてください",
    ),
    ("mail.stage.connecting", "接続"),
    ("mail.stage.proxy", "プロキシ経由の接続"),
    ("mail.stage.greeting_wait", "あいさつの待機"),
    ("mail.stage.tls", "安全な接続の確立"),
    (
        "mail.error.closed",
        "{detail}中、サーバーが応答する前に接続が閉じられました。プロキシ経由の場合、プロキシがこのサーバーのポートを遮断している可能性があります。別の経路を試すか、プロキシをオフにしてください",
    ),
    ("mail.stage.greeting", "サーバーとのあいさつ"),
    ("mail.stage.login", "ログイン"),
    ("mail.stage.logout", "ログアウト"),
    ("mail.stage.mailboxes", "メールボックスの一覧取得"),
    ("mail.stage.capabilities", "サーバーの対応機能の読み取り"),
    ("mail.stage.identify", "サーバーへのアプリ名の通知"),
    ("mail.stage.open", "メールボックスのオープン"),
    ("mail.stage.open_drafts", "下書きフォルダーのオープン"),
    (
        "mail.stage.open_change",
        "変更のためのメールボックスのオープン",
    ),
    ("mail.stage.search_date", "日付による検索"),
    ("mail.stage.find_moved", "移動したメッセージの検索"),
    ("mail.stage.flags", "フラグの読み取り"),
    ("mail.stage.headers", "ヘッダーの取得"),
    ("mail.stage.messages", "メッセージの取得"),
    ("mail.stage.structures", "メッセージ構造の読み取り"),
    ("mail.stage.text", "本文の取得"),
    ("mail.stage.check", "メッセージの確認"),
    ("mail.stage.change_flags", "フラグの変更"),
    ("mail.stage.move", "メッセージの移動"),
    ("mail.stage.remove", "メッセージの削除"),
    ("mail.stage.mark_draft", "古い下書きへの印付け"),
    ("mail.stage.remove_draft", "古い下書きの削除"),
    ("mail.stage.save_draft", "下書きの保存"),
    ("mail.stage.save_sent", "送信済みコピーの保存"),
    ("mail.stage.send", "送信"),
    ("mail.stage.accept", "サーバーの受け付けの待機"),
    ("mail.stage.list", "メッセージの一覧取得"),
    ("mail.stage.fetch_one", "メッセージの取得"),
    ("mail.stage.delete_one", "メッセージの削除"),
    (
        "mail.error.trust",
        "差出人の画像の設定を保存できませんでした: {error}",
    ),
    ("mail.error.connect", "接続できません ({detail})"),
    (
        "mail.error.tls_failed",
        "安全な接続に失敗しました ({detail})",
    ),
    (
        "mail.error.rejected",
        "サーバーがサインインを拒否しました: {detail}",
    ),
    (
        "mail.error.outlook_held",
        "Outlook はサインインを受け付けましたが、メールボックスを開きませんでした ({detail})。outlook.live.com で「設定」、「メール」、「転送と IMAP」を開き、「デバイスとアプリで IMAP を使用する」をオンにしてください。すでにオンの場合は account.live.com/activity を開き、「最近のアクティビティ」でこのサインインを探して「自分のアクティビティです」を選び、もう一度お試しください。それでも失敗する場合は Microsoft のサポートにお問い合わせください",
    ),
    (
        "mail.error.outlook_smtp_disabled",
        "Microsoft はこのメールボックスの SMTP サインインをオフにしています ({detail})。個人用の Outlook.com アカウントにはオンに戻す設定がないため、ElyMail からは送信できません",
    ),
    ("mail.error.server", "サーバーが拒否しました: {detail}"),
    (
        "mail.error.protocol",
        "サーバーの応答を読み取れません: {detail}",
    ),
    ("mail.error.timeout", "{detail}中に応答がありません"),
    (
        "mail.error.vault",
        "システムの資格情報ストアでエラーが発生しました: {detail}",
    ),
    (
        "mail.error.no_secret",
        "このアカウントのパスワードまたはトークンが資格情報ストアになく、アカウントの設定で再入力するかもう一度サインインする必要がある",
    ),
    (
        "mail.error.local",
        "このコンピューターに保存されたメールを読み書きできませんでした: {detail}",
    ),
    (
        "mail.error.sign_in",
        "サインインが完了しませんでした: {detail}",
    ),
    (
        "mail.error.sign_in_again",
        "サインインの有効期限が切れました。もう一度サインインしてください: {detail}",
    ),
    (
        "mail.error.token.status",
        "サインイン サービスが {status} を返し、応答を読み取れない",
    ),
    (
        "mail.error.token.unreachable",
        "サインイン サービスに接続できない（{detail}）",
    ),
    (
        "mail.error.token.unreadable",
        "サインイン サービスの応答を読み取れない（{detail}）",
    ),
    (
        "mail.error.token.stopped",
        "サインインの要求が予期せず中断した（{detail}）",
    ),
    (
        "mail.error.token.id_token",
        "サインイン サービスが返した身元情報を読み取れない",
    ),
    (
        "mail.error.proxy.not_text",
        "プロキシ設定 {from} はテキストではないので読めない",
    ),
    (
        "mail.error.proxy.port",
        "{from} の {address} のポートが範囲外",
    ),
    (
        "mail.error.proxy.unparsed",
        "{from} の {address} を解釈できない: {detail}",
    ),
    (
        "mail.error.proxy.escaped",
        "{from}の{address}はエスケープされた名前かパスワードで使えない",
    ),
    (
        "mail.error.proxy.no_proxy",
        "システムプロキシ {from} は有効だが、ホストもポートも書いていない",
    ),
    (
        "mail.error.proxy.unread",
        "システムプロキシ {from} を読めない: {detail}",
    ),
    (
        "mail.error.proxy.host",
        "{host}は無効なホスト名で、プロキシ回避は不明: {detail}",
    ),
    (
        "mail.error.proxy.unsupported",
        "{kind}は未対応で、HTTP/HTTPS/SOCKS4/4A/5/5hのみ",
    ),
    (
        "mail.error.proxy.no_address",
        "{host}にはこの{kind}プロキシが使えるアドレスがない",
    ),
    (
        "mail.error.proxy.refused",
        "プロキシがメールサーバーへの接続を拒否した: {said}",
    ),
    (
        "mail.error.proxy.password",
        "プロキシがユーザー名またはパスワードを拒否した",
    ),
    ("mail.error.proxy.garbled", "プロキシの応答を読み取れない"),
    (
        "mail.error.proxy.too_long",
        "サーバー名か代理ログイン名が255バイト超でSOCKSは受け取らない",
    ),
    (
        "mail.error.too_large",
        "メッセージは {size} で、サーバーが受け付けるのは最大 {limit}",
    ),
    (
        "mail.error.no_8bit",
        "本文にサーバーが受け取らないバイトがある",
    ),
    (
        "mail.error.no_utf8",
        "アドレスかヘッダーにサーバーが受け取らない文字がある",
    ),
    (
        "mail.error.no_xoauth2",
        "サーバーはこのアカウントのログイン方法を提供していない",
    ),
    (
        "mail.error.no_login",
        "サーバーのどのログイン方法でもこのアカウントでは入れない",
    ),
    (
        "mail.error.unsupported",
        "サーバーは {name} に対応していない",
    ),
    (
        "mail.error.not_address",
        "有効なメールアドレスではない（{address}）",
    ),
    (
        "mail.error.unavailable.microsoft",
        "このビルドには Microsoft のサインインがない: クライアント ID なしでビルドされている",
    ),
    (
        "mail.error.account_gone",
        "送信していたアカウントは ElyMail から削除されている",
    ),
    (
        "mail.error.task_broke",
        "送信処理が予期せず中断し、届いたかもしれないし届いていないかもしれない: {detail}",
    ),
    (
        "mail.error.internal",
        "ElyMail 内部のエラーで、サーバーの問題ではなく、開発者に報告してほしい: {detail}",
    ),
    (
        "mail.error.earlier",
        "アップグレード前の記録で、原文のまま: {detail}",
    ),
    ("mail.error.tls", "安全な接続を使用できません: {error}"),
    (
        "mail.error.store",
        "メールの保存領域が開いていません: {error}",
    ),
];
