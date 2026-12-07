//! ElyMail: why a step failed, and during what.

pub(super) const EN: &[(&str, &str)] = &[
    (
        "mail.error.timeout_tls",
        "no answer while starting a secure connection. Through a proxy, the proxy may not reach this server: try another route, or turn the proxy off",
    ),
    ("mail.stage.connecting", "connecting"),
    ("mail.stage.proxy", "connecting through the proxy"),
    ("mail.stage.greeting_wait", "waiting for the greeting"),
    ("mail.stage.tls", "starting a secure connection"),
    (
        "mail.error.closed",
        "connection closed while {detail}, before the server answered. Through a proxy, the proxy may block this server’s port: try another route or turn the proxy off",
    ),
    ("mail.stage.greeting", "greeting the server"),
    ("mail.stage.login", "logging in"),
    ("mail.stage.logout", "logging out"),
    ("mail.stage.mailboxes", "listing mailboxes"),
    (
        "mail.stage.capabilities",
        "reading what the server supports",
    ),
    (
        "mail.stage.identify",
        "telling the server which app this is",
    ),
    ("mail.stage.open", "opening the mailbox"),
    ("mail.stage.open_drafts", "opening the drafts folder"),
    ("mail.stage.open_change", "opening the mailbox to change it"),
    ("mail.stage.search_date", "searching by date"),
    ("mail.stage.find_moved", "finding a moved message"),
    ("mail.stage.flags", "reading flags"),
    ("mail.stage.headers", "fetching headers"),
    ("mail.stage.messages", "fetching messages"),
    ("mail.stage.structures", "reading message structure"),
    ("mail.stage.text", "fetching message text"),
    ("mail.stage.check", "checking messages"),
    ("mail.stage.change_flags", "changing flags"),
    ("mail.stage.move", "moving messages"),
    ("mail.stage.remove", "removing messages"),
    ("mail.stage.mark_draft", "marking the old draft"),
    ("mail.stage.remove_draft", "removing the old draft"),
    ("mail.stage.save_draft", "saving the draft"),
    ("mail.stage.save_sent", "saving the sent copy"),
    ("mail.stage.send", "sending"),
    ("mail.stage.accept", "waiting for the server to accept"),
    ("mail.stage.list", "listing messages"),
    ("mail.stage.fetch_one", "fetching the message"),
    ("mail.stage.delete_one", "deleting the message"),
    (
        "mail.error.trust",
        "The sender's picture setting was not saved: {error}",
    ),
    ("mail.error.connect", "cannot connect ({detail})"),
    (
        "mail.error.tls_failed",
        "the secure connection failed ({detail})",
    ),
    (
        "mail.error.rejected",
        "the server refused the sign-in: {detail}",
    ),
    (
        "mail.error.outlook_held",
        "Outlook took the sign-in but would not open the mailbox ({detail}). On outlook.live.com, open Settings, Mail, Forwarding and IMAP, and turn on Let devices and apps use IMAP. If it is on, open account.live.com/activity, find this sign-in under Recent activity, choose This was me, then try again. If it still fails, ask Microsoft support",
    ),
    (
        "mail.error.outlook_smtp_disabled",
        "Microsoft has turned off SMTP sign-in for this mailbox ({detail}). A personal Outlook.com account has no switch to turn it back on, so ElyMail cannot send from it",
    ),
    ("mail.error.server", "the server refused: {detail}"),
    (
        "mail.error.protocol",
        "the server's reply cannot be read: {detail}",
    ),
    ("mail.error.timeout", "no answer while {detail}"),
    (
        "mail.error.vault",
        "the system's credential store failed: {detail}",
    ),
    (
        "mail.error.no_secret",
        "no saved password or token for this account; enter it again in Account settings, or sign in again",
    ),
    (
        "mail.error.local",
        "the mail kept on this computer could not be read or written: {detail}",
    ),
    ("mail.error.sign_in", "sign-in did not finish: {detail}"),
    (
        "mail.error.sign_in_again",
        "the sign-in expired; sign in again: {detail}",
    ),
    (
        "mail.error.token.status",
        "the sign-in service returned {status}, and the reply could not be read",
    ),
    (
        "mail.error.token.unreachable",
        "cannot reach the sign-in service ({detail})",
    ),
    (
        "mail.error.token.unreadable",
        "the sign-in service's reply could not be read ({detail})",
    ),
    (
        "mail.error.token.stopped",
        "the sign-in request stopped unexpectedly ({detail})",
    ),
    (
        "mail.error.token.id_token",
        "the identity from the sign-in service could not be read",
    ),
    (
        "mail.error.proxy.not_text",
        "{from} is not text and cannot be read",
    ),
    (
        "mail.error.proxy.port",
        "the port of {address} in {from} is out of range",
    ),
    (
        "mail.error.proxy.unparsed",
        "{address} in {from} could not be read: {detail}",
    ),
    (
        "mail.error.proxy.escaped",
        "{address} in {from} has an escaped user or password; use one without escapes",
    ),
    (
        "mail.error.proxy.no_proxy",
        "{from} is on, but it names no proxy host or port",
    ),
    (
        "mail.error.proxy.unread",
        "the proxy setting {from} could not be read: {detail}",
    ),
    (
        "mail.error.proxy.host",
        "{host} is not a valid host name, so whether it skips the proxy is unknown: {detail}",
    ),
    (
        "mail.error.proxy.unsupported",
        "{kind} proxies are not supported; only HTTP, HTTPS, SOCKS4, SOCKS4A, SOCKS5 and SOCKS5h",
    ),
    (
        "mail.error.proxy.no_address",
        "{host} has no address this {kind} proxy can use",
    ),
    (
        "mail.error.proxy.refused",
        "the proxy refused the mail server: {said}",
    ),
    (
        "mail.error.proxy.password",
        "the proxy refused the user name or password",
    ),
    (
        "mail.error.proxy.garbled",
        "the proxy's reply could not be read",
    ),
    (
        "mail.error.proxy.too_long",
        "the server or proxy login name is over 255 bytes, which SOCKS will not take",
    ),
    (
        "mail.error.too_large",
        "the message is {size}; the server takes at most {limit}",
    ),
    (
        "mail.error.no_8bit",
        "the message body has bytes the server will not accept",
    ),
    (
        "mail.error.no_utf8",
        "an address or header has characters the server will not accept",
    ),
    (
        "mail.error.no_xoauth2",
        "the server does not offer this account's sign-in",
    ),
    (
        "mail.error.no_login",
        "none of the server's sign-in methods accept this account",
    ),
    (
        "mail.error.unsupported",
        "the server does not support {name}",
    ),
    (
        "mail.error.not_address",
        "not a valid mail address ({address})",
    ),
    (
        "mail.error.unavailable.microsoft",
        "Microsoft sign-in is not in this build: built without a client ID",
    ),
    (
        "mail.error.account_gone",
        "the sending account has been removed from ElyMail",
    ),
    (
        "mail.error.task_broke",
        "the send task stopped unexpectedly; the message may or may not have gone out: {detail}",
    ),
    (
        "mail.error.internal",
        "an ElyMail error, not the server's; please report it: {detail}",
    ),
    (
        "mail.error.earlier",
        "an older record, kept only in its original wording: {detail}",
    ),
    (
        "mail.error.tls",
        "Secure connections are not available: {error}",
    ),
    ("mail.error.store", "The mail store is not open: {error}"),
];

pub(super) const ZH_CN: &[(&str, &str)] = &[
    (
        "mail.error.timeout_tls",
        "建立安全连接时没有回应。若经代理上网，代理可能到不了这台服务器：换一条线路或关掉代理再试",
    ),
    ("mail.stage.connecting", "连接"),
    ("mail.stage.proxy", "经代理连接"),
    ("mail.stage.greeting_wait", "等待服务器问候"),
    ("mail.stage.tls", "建立安全连接"),
    (
        "mail.error.closed",
        "{detail}时尚未收到回应，连接已断开。若经代理上网，代理可能屏蔽了这台服务器的端口：换一条线路或关掉代理再试",
    ),
    ("mail.stage.greeting", "向服务器问候"),
    ("mail.stage.login", "登录"),
    ("mail.stage.logout", "退出登录"),
    ("mail.stage.mailboxes", "列出邮箱文件夹"),
    ("mail.stage.capabilities", "读取服务器支持的功能"),
    ("mail.stage.identify", "向服务器报上客户端名"),
    ("mail.stage.open", "打开邮箱文件夹"),
    ("mail.stage.open_drafts", "打开草稿箱"),
    ("mail.stage.open_change", "打开要修改的邮箱文件夹"),
    ("mail.stage.search_date", "按日期搜索"),
    ("mail.stage.find_moved", "查找移动后的邮件"),
    ("mail.stage.flags", "读取邮件标记"),
    ("mail.stage.headers", "取邮件头"),
    ("mail.stage.messages", "取邮件"),
    ("mail.stage.structures", "读取邮件结构"),
    ("mail.stage.text", "取邮件正文"),
    ("mail.stage.check", "核对邮件"),
    ("mail.stage.change_flags", "修改邮件标记"),
    ("mail.stage.move", "移动邮件"),
    ("mail.stage.remove", "删除邮件"),
    ("mail.stage.mark_draft", "标记旧草稿"),
    ("mail.stage.remove_draft", "删除旧草稿"),
    ("mail.stage.save_draft", "保存草稿"),
    ("mail.stage.save_sent", "保存已发送副本"),
    ("mail.stage.send", "发送"),
    ("mail.stage.accept", "等待服务器接收"),
    ("mail.stage.list", "列出邮件"),
    ("mail.stage.fetch_one", "取这封邮件"),
    ("mail.stage.delete_one", "删除这封邮件"),
    ("mail.error.trust", "发件人的图片设置未保存：{error}"),
    ("mail.error.connect", "连不上（{detail}）"),
    ("mail.error.tls_failed", "安全连接失败（{detail}）"),
    ("mail.error.rejected", "服务器拒绝登录：{detail}"),
    (
        "mail.error.outlook_held",
        "Outlook 接受了登录，却不肯打开邮箱（{detail}）。请在 outlook.live.com 打开设置 → 邮件 → 转发和 IMAP，开启“允许设备和应用使用 IMAP”。已开启的，打开 account.live.com/activity，在“最近的活动”里找到这次登录，选“这是我”，再试。仍不行，请联系 Microsoft 支持",
    ),
    (
        "mail.error.outlook_smtp_disabled",
        "Microsoft 关闭了这个邮箱的 SMTP 登录（{detail}）。个人 Outlook.com 账号没有开关可以重新打开，ElyMail 无法用它发信",
    ),
    ("mail.error.server", "服务器拒绝：{detail}"),
    ("mail.error.protocol", "读不懂服务器的回复：{detail}"),
    ("mail.error.timeout", "{detail}时没有回应"),
    ("mail.error.vault", "系统的凭据库出错：{detail}"),
    (
        "mail.error.no_secret",
        "凭据库里没有这个账号的密码或令牌，请在账号设置里重新输入或重新登录",
    ),
    ("mail.error.local", "本机的邮件库读写失败：{detail}"),
    ("mail.error.sign_in", "登录没有完成：{detail}"),
    (
        "mail.error.sign_in_again",
        "登录已失效，请重新登录：{detail}",
    ),
    (
        "mail.error.token.status",
        "登录服务返回了 {status}，回复读不懂",
    ),
    ("mail.error.token.unreachable", "连不上登录服务（{detail}）"),
    (
        "mail.error.token.unreadable",
        "登录服务的回复读不懂（{detail}）",
    ),
    ("mail.error.token.stopped", "登录请求意外中止（{detail}）"),
    ("mail.error.token.id_token", "登录服务给的身份信息读不懂"),
    (
        "mail.error.proxy.not_text",
        "代理设置 {from} 不是文本，读不了",
    ),
    (
        "mail.error.proxy.port",
        "{from} 里的 {address} 端口超出范围",
    ),
    (
        "mail.error.proxy.unparsed",
        "{from} 里的 {address} 解析不了：{detail}",
    ),
    (
        "mail.error.proxy.escaped",
        "{from} 的 {address} 含转义的用户名或密码，请改为不转义",
    ),
    (
        "mail.error.proxy.no_proxy",
        "系统代理 {from} 已开启，但没写主机或端口",
    ),
    (
        "mail.error.proxy.unread",
        "系统代理 {from} 读不出来：{detail}",
    ),
    (
        "mail.error.proxy.host",
        "无法判断 {host} 是否绕过代理，它不是有效主机名：{detail}",
    ),
    (
        "mail.error.proxy.unsupported",
        "不支持 {kind}，仅支持 HTTP/HTTPS/SOCKS4/4A/5/5h",
    ),
    (
        "mail.error.proxy.no_address",
        "{host} 没有这个 {kind} 代理能用的地址",
    ),
    ("mail.error.proxy.refused", "代理拒绝连到邮件服务器：{said}"),
    ("mail.error.proxy.password", "代理拒绝了用户名或密码"),
    ("mail.error.proxy.garbled", "代理的回答读不懂"),
    (
        "mail.error.proxy.too_long",
        "服务器名或代理登录名超过 255 字节，SOCKS 不收",
    ),
    (
        "mail.error.too_large",
        "整封信 {size}，服务器最多收 {limit}",
    ),
    ("mail.error.no_8bit", "正文含服务器不收的字节"),
    ("mail.error.no_utf8", "地址或信头含服务器不收的字符"),
    ("mail.error.no_xoauth2", "服务器没有提供这个账号的登录方式"),
    (
        "mail.error.no_login",
        "服务器的登录方式都不能用来登录这个账号",
    ),
    ("mail.error.unsupported", "服务器不支持 {name}"),
    ("mail.error.not_address", "不是有效的邮件地址（{address}）"),
    (
        "mail.error.unavailable.microsoft",
        "本构建没有 Microsoft 登录：构建时未带客户端 ID",
    ),
    ("mail.error.account_gone", "发信的账号已从 ElyMail 移除"),
    (
        "mail.error.task_broke",
        "发信任务意外中止，信可能已发出也可能没有：{detail}",
    ),
    (
        "mail.error.internal",
        "ElyMail 内部错误，不是服务器的问题，请报告给开发者：{detail}",
    ),
    (
        "mail.error.earlier",
        "升级前记下的旧原因，只有当时的原文：{detail}",
    ),
    ("mail.error.tls", "无法建立安全连接：{error}"),
    ("mail.error.store", "邮件存储没有打开：{error}"),
];
