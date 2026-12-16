//! Japanese office messages.

pub(super) const JA: &[(&str, &str)] = &[
    (
        "office.move.busy",
        "このタブは直前の操作を処理中です。少し待ってからもう一度お試しください。",
    ),
    ("office.tab.new_window", "新しいウィンドウで開く"),
    (
        "office.move.loading",
        "このタブはまだ読み込み中です。開いてから移動してください。",
    ),
    (
        "office.move.saving",
        "このタブは保存中です。保存が終わってから移動してください。",
    ),
    (
        "office.move.dialog",
        "このタブは質問への回答を待っています。答えてから移動してください。",
    ),
    (
        "office.move.failed",
        "新しいウィンドウが開かなかったため、タブはここに残ります: {error}",
    ),
    ("office.cancel", "キャンセル"),
    ("office.conflict.copy", "コピーを保存…"),
    ("office.conflict.detail", "残すバージョンを選んでください。"),
    ("office.conflict.keep", "自分の変更を残す"),
    ("office.conflict.reload", "ディスクから再読み込み"),
    (
        "office.conflict.title",
        "{name} はディスク上で変更されました",
    ),
    (
        "office.error.conflict",
        "{name} はディスク上で変更されたため、保存を中止しました",
    ),
    (
        "office.error.convert",
        "形式の変換では新しいファイルに書き出します。別の名前を選んでください",
    ),
    (
        "office.error.changed",
        "その間にドキュメントが変更されました。もう一度お試しください",
    ),
    ("office.print.failed", "印刷に失敗しました: {error}"),
    ("office.print.preview", "印刷プレビュー"),
    (
        "office.link.refused",
        "Ely はこの種類のリンクを開きません。",
    ),
    (
        "office.link.malformed",
        "このリンクのアドレスが正しくないため、Ely では開けません。",
    ),
    ("office.link.open.title", "「{name}」を開きますか？"),
    (
        "office.link.open.detail",
        "このファイルはシステムの既定アプリで開きます。信頼できるファイルだけを開いてください。",
    ),
    ("office.link.open.open", "開く"),
    (
        "office.link.missing",
        "「{name}」はこのコンピューターに見つかりません。移動されたか、ドキュメントと一緒に送られていない可能性があります。",
    ),
    (
        "office.link.program",
        "Ely はドキュメント内のリンクからプログラム、スクリプト、ショートカットを開きません。",
    ),
    (
        "office.link.elsewhere",
        "このリンクは別のコンピューターやネットワーク共有を指しています。Ely が開くのはこのコンピューター上のファイルだけです。",
    ),
    (
        "office.link.unreadable",
        "「{name}」を読み取れません。アクセス権またはファイル名を確認してください。",
    ),
    (
        "office.link.failed",
        "システムが「{name}」を開けませんでした。この種類のファイルを開くアプリが設定されていない可能性があります。",
    ),
    (
        "office.error.dialog",
        "エンジンが開いたダイアログを Ely が閉じました: {title}",
    ),
    (
        "office.error.dialog_said",
        "エンジンが開いたダイアログを Ely が閉じました: {title}。内容: {body}",
    ),
    (
        "office.recovery.failed",
        "復元用のコピーを書き込めませんでした: {error}",
    ),
    (
        "office.recovery.too_big",
        "{name} は復元用の容量 {limit} MB を超えるため、新しい復元ポイントを作りません。小さく保存するか、設定 › ストレージで容量を増やしてください。最後の復元ポイント: {at}。",
    ),
    (
        "office.recovery.off",
        "今回の実行では復元用のコピーを書き込みません: {error}",
    ),
    (
        "office.recovery.lost",
        "{name} を復元できませんでした: {error}",
    ),
    (
        "office.recovery.back",
        "{name}: {at} 時点の未保存の内容を復元しました。カーソルと元に戻す履歴は復元されません",
    ),
    (
        "office.recovery.index",
        "復元ポイントの一覧を書き込めないため、クラッシュすると失われる可能性があります: {error}",
    ),
    (
        "office.stopped",
        "ドキュメントエンジンが停止しました ({why})。最後の復元ポイント: {at}。",
    ),
    (
        "office.stopped.held",
        "閉じたドキュメントが使い続けていました",
    ),
    ("office.stopped.never", "まだありません"),
    ("office.stopped.reopen", "ドキュメントを開き直す"),
    ("office.stopped.title", "ドキュメントエンジンが停止しました"),
    (
        "office.risk.title",
        "{name} を上書き保存すると内容が失われることがあります",
    ),
    ("office.risk.copy", "コピーを保存…"),
    ("office.risk.show", "保存で失われるもの…"),
    (
        "office.risk.none",
        "{name} に上書き保存しても失われるものはありません。",
    ),
    (
        "office.stopped.lost",
        "開き直せなかったもの: {names}。未保存の変更に復元ポイントがありませんでした。",
    ),
    ("office.error.engine", "{error}"),
    ("office.find.replaced", "{n} 件を置換しました"),
    ("office.find.replaced.one", "1 件を置換しました"),
    ("office.find.replaced_none", "置換対象が見つかりません"),
    (
        "office.error.format",
        "名前を付けて保存で書き出せるのは .{formats} です",
    ),
    ("office.error.open", "{name} を開けませんでした: {error}"),
    (
        "office.error.not_package",
        "本物の .{ext} ファイルではありません。中身はプレーンテキストなど別の形式です",
    ),
    (
        "office.error.damaged",
        "ファイルが壊れています。送信者から新しいコピーを入手するか、作成したプログラムで保存し直してください",
    ),
    (
        "office.error.password_unkept",
        "このパスワードには Ely が保存時に扱えない文字列（「,Password=」など）が含まれています。パスワードを設定したプログラムで別のパスワードに変更してから、もう一度開いてください",
    ),
    (
        "office.error.panel",
        "ファイルパネルでエラーが発生しました: {error}",
    ),
    (
        "office.error.save",
        "{name} を保存できませんでした: {error}",
    ),
    (
        "office.save.folder",
        "フォルダー {folder} に書き込めません。「名前を付けて保存…」で別の場所に保存してください",
    ),
    (
        "office.save.root",
        "ドライブの最上位フォルダーに書き込めません。「名前を付けて保存…」で別の場所に保存してください",
    ),
    (
        "office.save.denied",
        "ファイルに書き込めません（読み取り専用か、別のプログラムで開かれている可能性があります）。「名前を付けて保存…」で別の場所に保存してください",
    ),
    (
        "office.save.full",
        "ディスクがいっぱいです。空き容量を作るか、「名前を付けて保存…」で別の場所に保存してください",
    ),
    (
        "office.save.other",
        "システムが書き込みを拒否しました。「名前を付けて保存…」で別の場所に保存してください",
    ),
    (
        "office.save.engine",
        "ドキュメントエンジンが書き出せませんでした。「名前を付けて保存…」で別の場所に保存してください",
    ),
    (
        "office.gone",
        "{name} は移動または削除されました。保存先を選んでください",
    ),
    ("office.error.taken", "{name} は別のタブで開いています"),
    ("office.loading", "{name} を開いています…"),
    ("office.locked.empty", "パスワードを入力してください。"),
    ("office.locked.label", "パスワード"),
    ("office.locked.open", "開く"),
    ("office.locked.title", "{name} はロックされています"),
    (
        "office.locked.wrong",
        "このパスワードでは開けませんでした。パスワード",
    ),
    (
        "office.risk",
        "{name} にはマクロが含まれています。Ely はマクロを実行しません。名前を付けて保存では {formats} のコピーを書き出します。",
    ),
    ("office.state.dirty", "編集済み"),
    ("office.state.external", "ディスク上で変更済み"),
    ("office.state.failed", "保存に失敗"),
    ("office.state.risk", "リスクモード"),
    ("office.state.signed", "署名済み"),
    ("office.state.repaired", "修復されたコピー"),
    ("office.state.sections", "セクションあり"),
    ("office.state.sealed", "セクション未確認"),
    (
        "office.sealed",
        "{name} は暗号化されているため、Ely が保持できないスライドのセクションがあるかどうかを確認できません。名前を付けて保存では {formats} のコピーを書き出し、元のファイルはそのまま残ります。",
    ),
    (
        "office.sections",
        "{name} には Ely が保持できないスライドのセクションがあります。名前を付けて保存ではセクションのない {formats} のコピーを書き出し、元のファイルのセクションはそのまま残ります。",
    ),
    (
        "office.links.saved",
        "{name} は他のファイルにリンクしています。{name} を保存したときの内容を表示しています。",
    ),
    (
        "office.links.missing",
        "{name} は他のファイルにリンクしています。{name} を保存したときの内容を表示しています。見つかりません: {sources}",
    ),
    (
        "office.links.failed",
        "{name} の一部のリンクを更新できませんでした: {sources}",
    ),
    (
        "office.links.changed",
        "前回の更新後にリンク先のファイルが変更されました: {sources}",
    ),
    ("office.links.update", "リンクを更新"),
    ("office.state.unlinked", "リンクを保持しません"),
    (
        "office.unlinked",
        "{name} には Ely が画像としてしか保持できないリンク オブジェクトがあります。名前を付けて保存では、それらを画像にした {formats} のコピーを書き出します。元のファイルのリンクはそのままです。",
    ),
    (
        "office.state.unkept",
        "リンクされたセクションを保持しません",
    ),
    ("office.state.unchecked", "ファイル未確認"),
    (
        "office.unkept",
        "{name} には表のセルの端にリンクされたセクションがあり、Word ファイルではその文字列しか保持できません。名前を付けて保存では {formats} のコピーを書き出します。元のファイルのリンクはそのままです。",
    ),
    (
        "office.unchecked",
        "Ely は {name} のパッケージ構造を読み取れなかったため、保持できないマクロやスライドのセクションが含まれているか確認できません。名前を付けて保存では {formats} のコピーを書き出し、元のファイルはそのまま残ります。",
    ),
    (
        "office.links.unwatched",
        "Ely は {name} のリンク先ファイルを監視できないため、変更を知らせません: {why}",
    ),
    (
        "office.repaired",
        "{name} は壊れています。Ely は修復したコピーを開きました。名前を付けて保存で新しいファイルに書き出し、壊れた元のファイルはそのまま残ります。",
    ),
    (
        "office.signed",
        "{name} には署名があります。編集すると署名が無効になるため、名前を付けて保存では署名のないコピーを書き出し、署名されたファイルはそのまま残ります。",
    ),
    ("office.state.saved", "保存済み"),
    ("office.state.saving", "保存しています…"),
    (
        "office.unsaved.detail",
        "保存せずに閉じると、変更は失われます。",
    ),
    ("office.unsaved.discard", "保存しない"),
    ("office.unsaved.save", "保存"),
    ("office.unsaved.title", "{name} への変更を保存しますか?"),
    ("office.untitled", "無題 {n}"),
    ("office.props.automatic", "自動"),
    ("office.props.mixed", "混在"),
    ("office.props.disabled_named", "{action}: {why}"),
    ("office.view.text", "ドキュメント"),
    ("office.view.sheet", "スプレッドシート"),
    ("office.view.deck", "プレゼンテーション"),
    ("office.chart.insert_title", "グラフの挿入"),
    ("office.chart.edit_title", "グラフの編集"),
    ("office.chart.kind", "種類"),
    ("office.chart.column", "縦棒"),
    ("office.chart.bar", "横棒"),
    ("office.chart.line", "折れ線"),
    ("office.chart.scatter", "散布図"),
    ("office.chart.pie", "円"),
    ("office.chart.other", "その他"),
    ("office.chart.heading", "タイトル"),
    ("office.chart.legend", "凡例"),
    ("office.chart.x", "X 軸のタイトル"),
    ("office.chart.y", "Y 軸のタイトル"),
    ("office.chart.go", "挿入"),
    ("office.chart.apply", "適用"),
    ("office.undo", "元に戻す"),
    ("office.redo", "やり直し"),
    ("office.why.undo", "元に戻す操作はありません"),
    ("office.why.redo", "やり直す操作はありません"),
    ("office.zoom.in", "拡大"),
    ("office.zoom.out", "縮小"),
    ("office.zoom.actual", "実際のサイズ"),
    ("office.zoom.fit", "スライドに合わせる"),
    (
        "office.error.utf32",
        "パッケージに UTF-32 の XML が含まれていて、読み取りません",
    ),
    (
        "office.error.zip_method",
        "パッケージ内の {name} は読み取らない zip 圧縮方式 {method} を使っています",
    ),
    ("office.start.home", "ホーム"),
    ("office.start.new", "新規"),
    ("office.start.open", "開く…"),
    ("office.start.failed.dismiss", "閉じる"),
    ("office.start.recent", "最近のファイル"),
    ("office.start.recent.none", "まだ何も開いていません"),
    ("office.start.recent.clear", "履歴を消去"),
    ("office.start.recent.remove", "履歴から削除"),
    ("office.start.more_templates", "その他のテンプレート…"),
    ("office.error.recent", "最近のファイル: {error}"),
    (
        "office.error.recent_gone",
        "{name} を開けなかったため履歴から削除しました: {error}",
    ),
];
