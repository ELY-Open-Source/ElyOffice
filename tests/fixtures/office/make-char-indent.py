"""Writes char-indent.docx: #202's indents in characters, 17 pt runs over a 12 pt default."""
import os
import zipfile

HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
W = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"
TYPE = "application/vnd.openxmlformats-officedocument.wordprocessingml."
RUN = '<w:r><w:rPr><w:sz w:val="34"/><w:szCs w:val="34"/></w:rPr><w:t>{}</w:t></w:r>'

# First line two characters, left two, hanging two over left four (long ones wrap), none.
BODY = (
    f'<w:p><w:pPr><w:ind w:firstLineChars="200" w:firstLine="680"/></w:pPr>{RUN.format("中文排版按字符缩进" * 4)}</w:p>'
    f'<w:p><w:pPr><w:ind w:leftChars="200" w:left="680"/></w:pPr>{RUN.format("左缩进")}</w:p>'
    f'<w:p><w:pPr><w:ind w:leftChars="400" w:left="1360" w:hangingChars="200" w:hanging="680"/></w:pPr>{RUN.format("中文排版悬挂缩进" * 4)}</w:p>'
    f'<w:p>{RUN.format("无缩进")}</w:p>'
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
    "word/document.xml": HEAD + f"<w:document {W}><w:body>{BODY}<w:sectPr/></w:body></w:document>",
    "word/styles.xml": HEAD
    + f'<w:styles {W}><w:docDefaults><w:rPrDefault><w:rPr><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:rPrDefault></w:docDefaults></w:styles>',
}

out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "char-indent.docx")
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as package:
    for name, body in PARTS.items():
        package.writestr(zipfile.ZipInfo(name, (2026, 12, 4, 0, 0, 0)), body)
