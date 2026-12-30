//! Writer's built-in style names in the interface language (I-03).

use ely_gpui_component::i18n::I18n;
use gpui::{App, SharedString};

mod body;
mod parts;
pub(super) mod table;

pub(super) use table::TABLE;

/// Kernel, English, then each language's names.
pub(super) type Builtin = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

/// The character default: outside the pool, never suffixed.
const NO_CHARACTER_STYLE: Builtin = (
    "Standard",
    "No Character Style",
    "无字符样式",
    "Ningún estilo de carácter",
    "文字スタイルなし",
    "문자 스타일 없음",
    "Không có kiểu ký tự",
    "Aucun style de caractère",
    "Keine Zeichenvorlage",
);

/// A clashing user name carries this, as in LibreOffice.
const USER: &str = " (user)";

/// `name` less a user suffix, as LibreOffice drops it.
fn unmarked(name: &str) -> &str {
    match name.strip_suffix(USER) {
        Some(rest) if name.encode_utf16().count() > 8 => rest,
        _ => name,
    }
}

/// The list name of a state name, as LibreOffice's FillProgName.
pub(super) fn listed(styles: &[Builtin], name: &str) -> String {
    if let Some((kernel, ..)) = styles.iter().find(|(_, english, ..)| *english == name) {
        return kernel.to_string();
    }
    if styles
        .iter()
        .any(|row| row.0 == name && *row != NO_CHARACTER_STYLE)
    {
        return format!("{name}{USER}");
    }
    unmarked(name).to_string()
}

/// How a list name reads, as LibreOffice's FillUIName.
pub(super) fn shown(styles: &[Builtin], name: &str, cx: &App) -> SharedString {
    let locale = cx.global::<I18n>().locale().tag;
    if let Some((_, english, zh, es, ja, ko, vi, fr, de)) =
        styles.iter().find(|(kernel, ..)| *kernel == name)
    {
        return match locale {
            "zh-CN" => *zh,
            "es-ES" => *es,
            "ja-JP" => *ja,
            "ko-KR" => *ko,
            "vi-VN" => *vi,
            "fr-FR" => *fr,
            "de-DE" => *de,
            _ => *english,
        }
        .into();
    }
    if styles
        .iter()
        .any(|row| row.1 == name && *row != NO_CHARACTER_STYLE)
    {
        return format!("{name}{USER}").into();
    }
    unmarked(name).to_string().into()
}

// LibreOffice 26.2.6: SwStyleNameMapper, strings.hrc and its translations.
pub(super) static PARAGRAPH: [Builtin; 126] = joined(body::BODY, parts::PARTS);

/// `a` then `b`, as one table.
const fn joined<const A: usize, const B: usize, const N: usize>(
    a: [Builtin; A],
    b: [Builtin; B],
) -> [Builtin; N] {
    assert!(A + B == N);
    let mut all = [NO_CHARACTER_STYLE; N];
    let mut i = 0;
    while i < N {
        all[i] = if i < A { a[i] } else { b[i - A] };
        i += 1;
    }
    all
}

pub(super) const CHARACTER: [Builtin; 27] = [
    NO_CHARACTER_STYLE,
    (
        "Footnote Symbol",
        "Footnote Characters",
        "脚注符",
        "Caracteres de nota al pie",
        "脚注番号",
        "각주 기호",
        "Ký tự cước chú",
        "Caractères de note de bas de page",
        "Fußnotenzeichen",
    ),
    (
        "Page Number",
        "Page Number",
        "页码",
        "Número de página",
        "ページ番号",
        "페이지 번호",
        "Số thứ tự trang",
        "Numéro de page",
        "Seitennummer",
    ),
    (
        "Caption characters",
        "Caption Characters",
        "题注字符",
        "Caracteres de leyenda",
        "キャプションの文字",
        "캡션 문자",
        "Ký tự phụ đề",
        "Caractères de la légende",
        "Beschriftungszeichen",
    ),
    (
        "Drop Caps",
        "Drop Caps",
        "首字下沉",
        "Letras capitulares",
        "ドロップキャップ",
        "단락의 첫문자 장식",
        "Chữ hoa trang trí",
        "Lettrines",
        "Initialenzeichen",
    ),
    (
        "Numbering Symbols",
        "Numbering Symbols",
        "编号符号",
        "Símbolos de numeración",
        "番号付け記号",
        "번호 매기기 기호",
        "Ký hiệu đánh số",
        "Caractères de numérotation",
        "Nummerierungszeichen",
    ),
    (
        "Bullet Symbols",
        "Bullets",
        "项目符号",
        "Bolos",
        "箇条書き",
        "글머리 기호",
        "Chấm điểm",
        "Puces",
        "Aufzählungszeichen",
    ),
    (
        "Internet link",
        "Internet Link",
        "Internet 链接",
        "Enlace de Internet",
        "インターネットリンク",
        "인터넷 링크",
        "Liên kết Internet",
        "Lien Internet",
        "Internetverknüpfung",
    ),
    (
        "Visited Internet Link",
        "Visited Internet Link",
        "访问过的 Internet 链接",
        "Enlace de Internet visitado",
        "訪れたインターネットリンク",
        "방문한 인터넷 링크",
        "Liên kết Internet đã thăm",
        "Lien Internet visité",
        "Besuchte Internetverknüpfung",
    ),
    (
        "Placeholder",
        "Placeholder",
        "占位符",
        "Sustitutivo",
        "プレースホルダー",
        "플레이스홀더",
        "Bộ giữ chỗ",
        "Substituant",
        "Platzhalter",
    ),
    (
        "Index Link",
        "Index Link",
        "索引链接",
        "Enlace del índice",
        "索引ジャンプ",
        "색인 연결",
        "Liên kết chỉ mục",
        "Saut d'index",
        "Verzeichnissprung",
    ),
    (
        "Endnote Symbol",
        "Endnote Characters",
        "尾注符",
        "Caracteres de nota final",
        "文末脚注番号",
        "미주 기호",
        "Ký tự chú thích cuối",
        "Caractères de note de fin",
        "Endnotenzeichen",
    ),
    (
        "Line numbering",
        "Line Numbering",
        "行号",
        "Numeración de renglones",
        "行番号付け",
        "행 번호 매기기",
        "Đánh số dòng",
        "Numérotation de lignes",
        "Zeilennummerierung",
    ),
    (
        "Main index entry",
        "Main Index Entry",
        "主索引条目",
        "Entrada principal del índice",
        "索引の主項目",
        "주 항목 색인",
        "Mục nhập chỉ mục chính",
        "Entrée principale d'index",
        "Stichwortverzeichnis Haupteintrag",
    ),
    (
        "Footnote anchor",
        "Footnote Anchor",
        "脚注锚点",
        "Ancla de nota al pie",
        "脚注参照番号",
        "각주 기준 위치",
        "Neo cước chú",
        "Ancre de note de bas de page",
        "Fußnotenanker",
    ),
    (
        "Endnote anchor",
        "Endnote Anchor",
        "尾注锚点",
        "Ancla de nota final",
        "文末脚注参照記号",
        "미주 고정 기준",
        "Neo chú thích cuối",
        "Ancre de note de fin",
        "Endnotenanker",
    ),
    (
        "Rubies",
        "Rubies",
        "字旁标音",
        "Texto ágata",
        "ふりがな",
        "윗주 달기",
        "Ruby",
        "Rubys",
        "Rubys",
    ),
    (
        "Vertical Numbering Symbols",
        "Vertical Numbering Symbols",
        "竖式编号符号",
        "Caracteres de numeración vertical",
        "縦書き番号付け記号",
        "세로 번호 매기기 기호",
        "Ký hiệu đánh số nằm dọc",
        "Caractères de numérotation verticale",
        "Vertikale Nummerierungszeichen",
    ),
    (
        "Emphasis",
        "Emphasis",
        "强调",
        "Destacado",
        "強調",
        "강조",
        "Nhấn mạnh",
        "Accentuation",
        "Betont",
    ),
    (
        "Citation",
        "Quotation",
        "引用",
        "Cita",
        "引用句",
        "인용",
        "Trích dẫn",
        "Citation",
        "Zitat",
    ),
    (
        "Strong Emphasis",
        "Strong Emphasis",
        "特别强调",
        "Destaque mayor",
        "さらに強調",
        "강한 강조",
        "Rất nhấn mạnh",
        "Accentuation forte",
        "Stark betont",
    ),
    (
        "Source Text",
        "Source Text",
        "源文本",
        "Texto original",
        "ソーステキスト",
        "원본 텍스트",
        "Văn bản nguồn",
        "Texte source",
        "Quelltext",
    ),
    (
        "Example", "Example", "示例", "Ejemplo", "例", "예", "Ví dụ", "Exemple", "Beispiel",
    ),
    (
        "User Entry",
        "User Entry",
        "用户输入",
        "Entrada de usuario",
        "ユーザー入力",
        "사용자 항목",
        "Mục nhập người dùng",
        "Saisie de l'utilisateur",
        "Benutzereingabe",
    ),
    (
        "Variable", "Variable", "变量", "Variable", "変数", "변수", "Biến", "Variable", "Variable",
    ),
    (
        "Definition",
        "Definition",
        "定义",
        "Definición",
        "定義",
        "정의",
        "Định nghĩa",
        "Définition",
        "Definition",
    ),
    (
        "Teletype",
        "Teletype",
        "电传打字",
        "Teletipo",
        "等幅",
        "텔레타이프",
        "Máy điện báo đánh chữ",
        "Texte non proportionnel",
        "Nichtproportionaler Text",
    ),
];

pub(super) const PAGE: [Builtin; 10] = [
    (
        "Standard",
        "Default Page Style",
        "默认页面样式",
        "Estilo de página predeterminado",
        "標準ページスタイル",
        "기본 페이지 스타일",
        "Kiểu trang mặc định",
        "Style de page par défaut",
        "Standard",
    ),
    (
        "First Page",
        "First Page",
        "首页",
        "Primera página",
        "表紙ページ",
        "첫 페이지",
        "Trang đầu",
        "Première page",
        "Erste Seite",
    ),
    (
        "Left Page",
        "Left Page",
        "左页",
        "Página izquierda",
        "左ページ",
        "왼쪽 페이지",
        "Trang trái",
        "Page gauche",
        "Linke Seite",
    ),
    (
        "Right Page",
        "Right Page",
        "右页",
        "Página derecha",
        "右ページ",
        "오른쪽 페이지",
        "Trang phải",
        "Page droite",
        "Rechte Seite",
    ),
    (
        "Envelope",
        "Envelope",
        "信封",
        "Sobre",
        "封筒",
        "봉투",
        "Phong bì",
        "Enveloppe",
        "Briefumschlag",
    ),
    (
        "Index",
        "Index",
        "索引",
        "Índice",
        "索引",
        "색인",
        "Chỉ mục",
        "Index",
        "Verzeichnis",
    ),
    (
        "HTML", "HTML", "HTML", "HTML", "HTML", "HTML", "HTML", "HTML", "HTML",
    ),
    (
        "Footnote",
        "Footnote",
        "脚注",
        "Nota al pie",
        "脚注",
        "각주",
        "Cước chú",
        "Note de bas de page",
        "Fußnote",
    ),
    (
        "Endnote",
        "Endnote",
        "尾注",
        "Nota final",
        "文末脚注",
        "미주",
        "Chú thích cuối",
        "Note de fin",
        "Endnote",
    ),
    (
        "Landscape",
        "Landscape",
        "横向",
        "Horizontal",
        "横置き",
        "가로 방향",
        "Phong cảnh",
        "Paysage",
        "Querformat",
    ),
];
#[cfg(test)]
mod tests {
    use super::{CHARACTER, PAGE, PARAGRAPH, TABLE};

    #[test]
    fn an_english_name_names_one_style() {
        for styles in [&PARAGRAPH[..], &CHARACTER, &PAGE, &TABLE] {
            for (kernel, english, ..) in styles {
                let other = styles.iter().find(|(name, ..)| name == english);
                assert!(other.is_none_or(|(name, ..)| name == kernel), "{english}");
            }
        }
    }

    #[test]
    fn each_language_names_each_style_once() {
        for styles in [&PARAGRAPH[..], &CHARACTER, &PAGE, &TABLE] {
            let names = |pick: fn(&super::Builtin) -> &str| {
                styles
                    .iter()
                    .map(pick)
                    .collect::<std::collections::HashSet<_>>()
                    .len()
            };
            assert_eq!(names(|row| row.2), styles.len(), "Chinese");
            assert_eq!(names(|row| row.3), styles.len(), "Spanish");
            assert_eq!(names(|row| row.4), styles.len(), "Japanese");
            assert_eq!(names(|row| row.5), styles.len(), "Korean");
            assert_eq!(names(|row| row.6), styles.len(), "Vietnamese");
            assert_eq!(names(|row| row.7), styles.len(), "French");
            assert_eq!(names(|row| row.8), styles.len(), "German");
        }
    }

    #[test]
    fn a_tables_style_name_finds_its_list_name() {
        for (state, list) in [
            ("Default Table Style", "Default Style"),
            ("Default Style", "Default Style (user)"),
            ("Academic", "Academic"),
            ("Invoice", "Invoice"),
            ("Invoice (user)", "Invoice (user) (user)"),
            ("甲 (user)", "甲 (user)"),
            ("AB (user)", "AB (user) (user)"),
        ] {
            assert_eq!(super::table::listed(state), list);
        }
    }

    #[gpui::test]
    fn japanese_builtin_names_come_from_libreoffice(cx: &mut gpui::TestAppContext) {
        cx.update(|app| {
            ely_ui::i18n::install_as("ja-JP", app);
            assert_eq!(
                super::shown(&PARAGRAPH, "Standard", app),
                "標準段落スタイル"
            );
            assert_eq!(super::shown(&PARAGRAPH, "Text body", app), "本文");
            assert_eq!(super::shown(&PARAGRAPH, "Heading 1", app), "見出し1");
            assert_eq!(
                super::shown(&CHARACTER, "Standard", app),
                "文字スタイルなし"
            );
            assert_eq!(super::shown(&PAGE, "First Page", app), "表紙ページ");
            assert_eq!(
                super::shown(&PARAGRAPH, "私のスタイル", app),
                "私のスタイル"
            );
            assert_eq!(super::listed(&PARAGRAPH, "Body Text"), "Text body");
        });
    }

    #[gpui::test]
    fn spanish_builtin_names_preserve_user_and_kernel_names(cx: &mut gpui::TestAppContext) {
        cx.update(|app| {
            ely_ui::i18n::install_as("es-ES", app);
            assert_eq!(
                super::shown(&PARAGRAPH, "Text body", app),
                "Cuerpo de texto"
            );
            assert_eq!(super::shown(&PARAGRAPH, "Header", app), "Cabecera");
            assert_eq!(super::shown(&PARAGRAPH, "Heading", app), "Título");
            assert_eq!(super::shown(&PARAGRAPH, "Title", app), "Título general");
            assert_eq!(
                super::shown(&PAGE, "Standard", app),
                "Estilo de página predeterminado"
            );
            assert_eq!(
                super::shown(&CHARACTER, "Standard", app),
                "Ningún estilo de carácter"
            );
            assert_eq!(super::shown(&PARAGRAPH, "Mi estilo", app), "Mi estilo");
            assert_eq!(super::listed(&PARAGRAPH, "Body Text"), "Text body");
            assert_eq!(
                super::shown(&PARAGRAPH, "Text body (user)", app),
                "Text body"
            );
        });
    }

    #[gpui::test]
    fn korean_builtin_names_take_writers_korean(cx: &mut gpui::TestAppContext) {
        cx.update(|app| {
            ely_ui::i18n::install_as("ko-KR", app);
            assert_eq!(super::shown(&PARAGRAPH, "Heading 1", app), "제목 1");
            assert_eq!(super::shown(&PARAGRAPH, "Header", app), "머리글");
            assert_eq!(super::shown(&PARAGRAPH, "Title", app), "문서 제목");
            assert_eq!(
                super::shown(&CHARACTER, "Standard", app),
                "문자 스타일 없음"
            );
            assert_eq!(super::shown(&PARAGRAPH, "내 스타일", app), "내 스타일");
        });
    }

    #[gpui::test]
    fn vietnamese_builtin_names_come_from_libreoffice(cx: &mut gpui::TestAppContext) {
        cx.update(|app| {
            ely_ui::i18n::install_as("vi-VN", app);
            assert_eq!(super::shown(&PARAGRAPH, "Heading", app), "Tiêu đề");
            assert_eq!(super::shown(&PARAGRAPH, "Title", app), "Tựa đề");
            assert_eq!(super::shown(&PARAGRAPH, "Header", app), "Đầu trang");
            assert_eq!(super::shown(&PAGE, "Standard", app), "Kiểu trang mặc định");
            assert_eq!(
                super::shown(&PARAGRAPH, "Kiểu của tôi", app),
                "Kiểu của tôi"
            );
        });
    }

    #[gpui::test]
    fn french_builtin_names_preserve_user_and_kernel_names(cx: &mut gpui::TestAppContext) {
        cx.update(|app| {
            ely_ui::i18n::install_as("fr-FR", app);
            assert_eq!(super::shown(&PARAGRAPH, "Text body", app), "Corps de texte");
            assert_eq!(super::shown(&PARAGRAPH, "Heading", app), "Titre");
            assert_eq!(super::shown(&PARAGRAPH, "Title", app), "Titre principal");
            assert_eq!(
                super::shown(&PAGE, "Standard", app),
                "Style de page par défaut"
            );
            assert_eq!(
                super::shown(&CHARACTER, "Standard", app),
                "Aucun style de caractère"
            );
            assert_eq!(super::shown(&PARAGRAPH, "Mon style", app), "Mon style");
            assert_eq!(super::listed(&PARAGRAPH, "Body Text"), "Text body");
        });
    }

    #[gpui::test]
    fn german_builtin_names_come_from_libreoffice(cx: &mut gpui::TestAppContext) {
        cx.update(|app| {
            ely_ui::i18n::install_as("de-DE", app);
            assert_eq!(super::shown(&PARAGRAPH, "Text body", app), "Fließtext");
            assert_eq!(super::shown(&PARAGRAPH, "Heading", app), "Überschrift");
            assert_eq!(super::shown(&PARAGRAPH, "Title", app), "Titel");
            assert_eq!(super::shown(&PARAGRAPH, "Header", app), "Kopfzeile");
            assert_eq!(
                super::shown(&CHARACTER, "Standard", app),
                "Keine Zeichenvorlage"
            );
            assert_eq!(
                super::shown(&PARAGRAPH, "Meine Vorlage", app),
                "Meine Vorlage"
            );
            assert_eq!(super::listed(&PARAGRAPH, "Body Text"), "Text body");
        });
    }
}
