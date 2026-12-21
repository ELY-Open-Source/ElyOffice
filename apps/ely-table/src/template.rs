//! The blank workbook and start panel actions (TABLE-01).

use ely_gpui_component::primitives::IconName;
use ely_office::StartAction;
use gpui::{App, Context};

use crate::book::Book;

/// A one-sheet flat ODF workbook with a local name.
pub fn blank(cx: &App) -> String {
    let name = ely_ui::i18n::text(cx, "table.sheet.default", &[("n", "1")]);
    let escaped = |text: &str| {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    };
    let name = escaped(&name);
    let font = match escaped(&ely_ui::settings::fonts::sheet(cx)) {
        font if font.is_empty() => font,
        font => format!(
            "<office:font-face-decls><style:font-face style:name=\"cells\" svg:font-family=\"&apos;{font}&apos;\"/></office:font-face-decls><office:styles><style:style style:name=\"Default\" style:family=\"table-cell\"><style:text-properties style:font-name=\"cells\" style:font-name-asian=\"cells\" style:font-name-complex=\"cells\"/></style:style></office:styles>"
        ),
    };
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:svg=\"urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0\" office:version=\"1.3\" office:mimetype=\"application/vnd.oasis.opendocument.spreadsheet\">{font}<office:body><office:spreadsheet><table:table table:name=\"{name}\"/></office:spreadsheet></office:body></office:document>\n"
    )
}

impl Book {
    /// Creation cards shown on the start panel.
    pub(crate) fn start_actions(&self, cx: &mut Context<Self>) -> Vec<StartAction> {
        let this = cx.weak_entity();
        vec![StartAction {
            id: "table-start-blank".into(),
            label: Book::text(cx, "table.new.blank", &[]),
            detail: "".into(),
            icon: IconName::FileSpreadsheet,
            primary: true,
            run: Box::new(move |_, cx| {
                this.update(cx, |book, cx| book.new_blank(cx)).ok();
            }),
        }]
    }
}
