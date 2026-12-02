"""Writes list-indent.docx: #184's list items, each with only firstLineChars="0" but the first; all read "Item"."""
import os
import zipfile

HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
W = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"
TYPE = "application/vnd.openxmlformats-officedocument.wordprocessingml."
ZERO = '<w:ind w:firstLineChars="0"/>'


# Alpha (#184's 1.2), Beta (1.3), Zero, Bare, Styled, Body, Ruled, in this order.
def item(text, num, ind=ZERO, style="ListPara"):
    return f'<w:p><w:pPr><w:pStyle w:val="{style}"/><w:numPr>{num}</w:numPr>{ind}</w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>'


def level(n):
    return f'<w:ilvl w:val="{n}"/><w:numId w:val="1"/>'


BODY = (
    item("Item", level(1), '<w:ind w:left="569" w:hangingChars="270" w:hanging="569"/>')
    + item("Item", level(1))
    + item("Item", level(0))
    + item("Item", '<w:numId w:val="1"/>')
    + item("Item", '<w:numId w:val="1"/>', style="ListLevel2")
    + item("Item", level(9))
    + f'<w:p><w:pPr><w:pStyle w:val="ListRight"/>{ZERO}</w:pPr><w:r><w:t>Item</w:t></w:r></w:p>'
)
STYLE = '<w:style w:type="paragraph" w:styleId="{id}"><w:name w:val="{id}"/><w:pPr>{num}<w:ind w:firstLineChars="200" w:firstLine="420"/></w:pPr></w:style>'
LEVEL = (
    '<w:lvl w:ilvl="{n}"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="{text}"/>'
    '<w:lvlJc w:val="left"/><w:pPr><w:ind w:left="{at}" w:hanging="{at}"/></w:pPr></w:lvl>'
)
PARTS = {
    "[Content_Types].xml": HEAD
    + '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
    '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
    '<Default Extension="xml" ContentType="application/xml"/>'
    f'<Override PartName="/word/document.xml" ContentType="{TYPE}document.main+xml"/>'
    f'<Override PartName="/word/styles.xml" ContentType="{TYPE}styles+xml"/>'
    f'<Override PartName="/word/settings.xml" ContentType="{TYPE}settings+xml"/>'
    f'<Override PartName="/word/numbering.xml" ContentType="{TYPE}numbering+xml"/></Types>',
    "_rels/.rels": HEAD
    + '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
    f'<Relationship Id="rId1" Type="{REL}officeDocument" Target="word/document.xml"/></Relationships>',
    "word/_rels/document.xml.rels": HEAD
    + '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
    f'<Relationship Id="rId1" Type="{REL}styles" Target="styles.xml"/>'
    f'<Relationship Id="rId2" Type="{REL}numbering" Target="numbering.xml"/>'
    f'<Relationship Id="rId3" Type="{REL}settings" Target="settings.xml"/></Relationships>',
    "word/document.xml": HEAD + f"<w:document {W}><w:body>{BODY}<w:sectPr/></w:body></w:document>",
    "word/styles.xml": HEAD
    + f'<w:styles {W}><w:docDefaults><w:rPrDefault><w:rPr><w:sz w:val="21"/></w:rPr></w:rPrDefault></w:docDefaults>'
    + STYLE.format(id="ListPara", num="")
    + STYLE.format(id="ListLevel2", num=f"<w:numPr>{level(1)}</w:numPr>")
    + '<w:style w:type="paragraph" w:styleId="Base"><w:name w:val="Base"/><w:pPr><w:ind w:right="100" w:firstLine="420"/></w:pPr></w:style>'
    + f'<w:style w:type="paragraph" w:styleId="ListRight"><w:name w:val="ListRight"/><w:basedOn w:val="Base"/><w:pPr><w:numPr>{level(1)}</w:numPr></w:pPr></w:style>'
    + "</w:styles>",
    "word/settings.xml": HEAD
    + f'<w:settings {W}><w:defaultTabStop w:val="420"/><w:compat><w:compatSetting w:name="compatibilityMode"'
    ' w:uri="http://schemas.microsoft.com/office/word" w:val="15"/></w:compat></w:settings>',
    "word/numbering.xml": HEAD
    + f'<w:numbering {W}><w:abstractNum w:abstractNumId="0">'
    + LEVEL.format(n=0, text="%1.", at=425)
    + LEVEL.format(n=1, text="%1.%2.", at=567)
    + '</w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num></w:numbering>',
}

out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "list-indent.docx")
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as package:
    for name, body in PARTS.items():
        package.writestr(zipfile.ZipInfo(name, (2026, 12, 1, 0, 0, 0)), body)
