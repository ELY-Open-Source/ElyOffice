"""Writes line-height.docx: 20 pt lines, no grid, in three fonts (#265)."""
import os
import zipfile

HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
W = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"
TYPE = "application/vnd.openxmlformats-officedocument.wordprocessingml."

def lines(latin, asian):
    """Three one-line paragraphs."""
    fonts = f'<w:rFonts w:ascii="{latin}" w:hAnsi="{latin}" w:eastAsia="{asian}"/><w:sz w:val="40"/>'
    return f"<w:p><w:r><w:rPr>{fonts}</w:rPr><w:t>中文 Word 行高</w:t></w:r></w:p>" * 3


# The kernel's own font, Windows' SimSun, and SimSun beside Times.
BODY = (
    lines("Noto Serif SC", "Noto Serif SC")
    + lines("宋体", "宋体")
    + lines("Times New Roman", "宋体")
    + '<w:p/><w:sectPr><w:docGrid w:linePitch="286"/></w:sectPr>'
)
PARTS = {
    "[Content_Types].xml": HEAD
    + '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
    '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
    '<Default Extension="xml" ContentType="application/xml"/>'
    f'<Override PartName="/word/document.xml" ContentType="{TYPE}document.main+xml"/>'
    f'<Override PartName="/word/styles.xml" ContentType="{TYPE}styles+xml"/></Types>',
    "_rels/.rels": HEAD
    + '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
    f'<Relationship Id="rId1" Type="{REL}officeDocument" Target="word/document.xml"/></Relationships>',
    "word/_rels/document.xml.rels": HEAD
    + '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
    f'<Relationship Id="rId1" Type="{REL}styles" Target="styles.xml"/></Relationships>',
    "word/document.xml": HEAD + f"<w:document {W}><w:body>{BODY}</w:body></w:document>",
    "word/styles.xml": HEAD
    + f'<w:styles {W}><w:docDefaults><w:rPrDefault><w:rPr><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:rPrDefault></w:docDefaults></w:styles>',
}

out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "line-height.docx")
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as package:
    for name, body in PARTS.items():
        package.writestr(zipfile.ZipInfo(name, (2026, 12, 21, 0, 0, 0)), body)
