//! Japanese mail body menu messages.

pub(super) const JA: &[(&str, &str)] = &[
    ("mail.body.copy", "コピー"),
    ("mail.body.copy_link", "リンクのアドレスをコピー"),
    ("mail.body.copy_picture", "画像をコピー"),
    ("mail.body.save_picture", "名前を付けて画像を保存…"),
    (
        "mail.body.blocked",
        "この画像をコピー・保存するには、先に上の画像を読み込んでください。",
    ),
    (
        "mail.body.uncopied",
        "画像をコピーできませんでした：{error}",
    ),
    ("mail.body.unsaved", "画像を保存できませんでした：{error}"),
    ("mail.body.picture_name", "画像"),
];
