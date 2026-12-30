//! Table styles, named as in LibreOffice.

use super::{Builtin, USER, unmarked};

pub(in crate::props) const TABLE: [Builtin; 11] = [
    (
        "Default Style",
        "Default Table Style",
        "默认表格样式",
        "Estilo de tabla predeterminado",
        "標準表スタイル",
        "기본 표 스타일",
        "Kiểu bảng mặc định",
        "Style de tableau par défaut",
        "Standard",
    ),
    (
        "Academic",
        "Academic",
        "学术研究",
        "Académico",
        "論文",
        "학술",
        "Học viện",
        "Universitaire",
        "Akademisch",
    ),
    (
        "Box List Blue",
        "Box List Blue",
        "蓝色列表框",
        "Lista azul",
        "ボックスリスト（青）",
        "파란 상자 목록",
        "Hộp danh sách xanh dương",
        "Zone bleue",
        "Liste blau",
    ),
    (
        "Box List Green",
        "Box List Green",
        "绿色列表框",
        "Lista verde",
        "ボックスリスト（緑）",
        "녹색 상자 목록",
        "Hộp danh sách xanh lá",
        "Zone verte",
        "Liste grün",
    ),
    (
        "Box List Red",
        "Box List Red",
        "红色列表框",
        "Lista roja",
        "ボックスリスト（赤）",
        "빨간 상자 목록",
        "Hộp danh sách đỏ",
        "Zone rouge",
        "Liste rot",
    ),
    (
        "Box List Yellow",
        "Box List Yellow",
        "黄色列表框",
        "Lista amarilla",
        "ボックスリスト（黄）",
        "노란 상자 목록",
        "Hộp danh sách vàng",
        "Zone jaune",
        "Liste gelb",
    ),
    (
        "Elegant",
        "Elegant",
        "优雅",
        "Elegante",
        "エレガント",
        "예쁘게",
        "Thanh lịch",
        "Élégant",
        "Elegant",
    ),
    (
        "Financial",
        "Financial",
        "财务",
        "Finanzas",
        "会計",
        "회계",
        "Tài chính",
        "Financier",
        "Finanzen",
    ),
    (
        "Simple Grid Columns",
        "Simple Grid Columns",
        "简单网格列",
        "Columnas simples",
        "格子1列おき色分け",
        "단순 격자 열",
        "Cột lưới đơn giản",
        "Colonnes simples",
        "Schlichte Spalten",
    ),
    (
        "Simple Grid Rows",
        "Simple Grid Rows",
        "简单网格行",
        "Filas simples",
        "格子1行おき色分け",
        "단순 격자 행",
        "Hàng lưới đơn giản",
        "Lignes simples",
        "Schlichte Zeilen",
    ),
    (
        "Simple List Shaded",
        "Simple List Shaded",
        "简单阴影列表",
        "Lista simple sombreada",
        "網かけ1行おき色分け",
        "그림자가 있는 단순 목록",
        "Danh sách đơn giản được tô bóng",
        "Liste simple ombrée",
        "Schlichte Schatten",
    ),
];

/// The list name of a table's style, as LibreOffice's FillProgName.
pub(in crate::props) fn listed(name: &str) -> String {
    if let Some((kernel, ..)) = TABLE.iter().find(|(_, english, ..)| *english == name) {
        return kernel.to_string();
    }
    // Tables add the suffix where paragraphs drop it.
    if unmarked(name) != name || TABLE.iter().any(|(kernel, ..)| *kernel == name) {
        return format!("{name}{USER}");
    }
    name.to_string()
}
