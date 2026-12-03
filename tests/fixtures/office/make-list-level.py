"""Writes list-level.docx: numbered items whose margins must not freeze the list's indents."""
import os
import zipfile

HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
W = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"
TYPE = "application/vnd.openxmlformats-officedocument.wordprocessingml."
NUM = '<w:numPr><w:ilvl w:val="{n}"/><w:numId w:val="1"/></w:numPr>'


def item(style, num="", ind=""):
    return f'<w:p><w:pPr><w:pStyle w:val="{style}"/>{num}{ind}</w:pPr><w:r><w:t>Item</w:t></w:r></w:p>'


# In order: RightFirst, StyleLeft, DirectRight, DirectHanging, StyleRight,
# DeepRight, DeepPlain, AboveList, LongRight, then TableRight in a table.
LONG = 66
BODY = (
    item("RightFirst", NUM.format(n=1))
    + item("Level2", ind='<w:ind w:left="425"/>')
    + item("Normal", NUM.format(n=0), '<w:ind w:right="200"/>')
    + item("Normal", NUM.format(n=1), '<w:ind w:hanging="300"/>')
    + item("NumChild")
    + item("Leaf", ind='<w:ind w:right="200"/>')
    + item("Leaf")
    + item("Leaf2")
    + item("Chain0", ind='<w:ind w:right="200"/>')
    + '<w:tbl><w:tblPr><w:tblStyle w:val="Indented"/></w:tblPr><w:tblGrid><w:gridCol w:w="5000"/></w:tblGrid>'
    + f'<w:tr><w:tc><w:tcPr><w:tcW w:w="5000" w:type="dxa"/></w:tcPr>{item("NumChild", ind='<w:ind w:right="200"/>')}</w:tc></w:tr></w:tbl>'
    + "<w:p/>"
)


def style(sid, ppr, based=""):
    base = f'<w:basedOn w:val="{based}"/>' if based else ""
    return f'<w:style w:type="paragraph" w:styleId="{sid}"><w:name w:val="{sid}"/>{base}<w:pPr>{ppr}</w:pPr></w:style>'


STYLES = (
    style("Normal", "")
    + style("RightFirst", '<w:ind w:right="200" w:firstLine="200"/>')
    + style("Level2", '<w:numPr><w:ilvl w:val="1"/><w:numId w:val="1"/></w:numPr>')
    + style("RightParent", '<w:ind w:right="200"/>')
    + style("NumChild", '<w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr>', based="RightParent")
    # Indents on the numbering style, two styles below it.
    + style("NumBase", '<w:numPr><w:ilvl w:val="0"/><w:numId w:val="2"/></w:numPr><w:ind w:left="900" w:firstLine="200"/>')
    + style("Mid", "", based="NumBase")
    + style("Leaf", "", based="Mid")
    # Indents above the numbering style: the list's win.
    + style("Top", '<w:ind w:left="900" w:firstLine="200"/>')
    + style("NumMid", '<w:numPr><w:ilvl w:val="0"/><w:numId w:val="3"/></w:numPr>', based="Top")
    + style("Leaf2", "", based="NumMid")
    # NumBase LONG styles up: no depth limit.
    + "".join(style(f"Chain{n}", "", based=f"Chain{n + 1}" if n + 1 < LONG else "NumBase") for n in range(LONG))
    # A table style's indents lose to style numbering.
    + '<w:style w:type="table" w:styleId="Indented"><w:name w:val="Indented"/><w:pPr><w:ind w:left="900" w:hanging="200" w:leftChars="300" w:hangingChars="100"/></w:pPr></w:style>'
)
PSTYLE = '<w:pStyle w:val="{}"/>'
LEVEL = (
    '<w:lvl w:ilvl="{n}"><w:start w:val="1"/><w:numFmt w:val="decimal"/>{link}<w:lvlText w:val="{text}"/>'
    '<w:lvlJc w:val="left"/><w:pPr><w:ind w:left="{at}" w:hanging="{at}"/></w:pPr></w:lvl>'
)
PARTS = {
    "[Content_Types].xml": HEAD
    + '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
    '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
    '<Default Extension="xml" ContentType="application/xml"/>'
    f'<Override PartName="/word/document.xml" ContentType="{TYPE}document.main+xml"/>'
    f'<Override PartName="/word/styles.xml" ContentType="{TYPE}styles+xml"/>'
    f'<Override PartName="/word/numbering.xml" ContentType="{TYPE}numbering+xml"/></Types>',
    "_rels/.rels": HEAD
    + '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
    f'<Relationship Id="rId1" Type="{REL}officeDocument" Target="word/document.xml"/></Relationships>',
    "word/_rels/document.xml.rels": HEAD
    + '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
    f'<Relationship Id="rId1" Type="{REL}styles" Target="styles.xml"/>'
    f'<Relationship Id="rId2" Type="{REL}numbering" Target="numbering.xml"/></Relationships>',
    "word/document.xml": HEAD + f"<w:document {W}><w:body>{BODY}<w:sectPr/></w:body></w:document>",
    "word/styles.xml": HEAD + f"<w:styles {W}>{STYLES}</w:styles>",
    # As Word writes heading numbering: ilvl in the style, pStyle on the level.
    "word/numbering.xml": HEAD
    + f'<w:numbering {W}><w:abstractNum w:abstractNumId="0">'
    + LEVEL.format(n=0, text="%1.", at=425, link='<w:pStyle w:val="NumChild"/>')
    + LEVEL.format(n=1, text="%1.%2.", at=567, link='<w:pStyle w:val="Level2"/>')
    + "</w:abstractNum>"
    # One list per numbering style: a level links to one style.
    + f'<w:abstractNum w:abstractNumId="1">{LEVEL.format(n=0, text="%1.", at=425, link=PSTYLE.format("NumBase"))}</w:abstractNum>'
    + f'<w:abstractNum w:abstractNumId="2">{LEVEL.format(n=0, text="%1.", at=425, link=PSTYLE.format("NumMid"))}</w:abstractNum>'
    + "".join(f'<w:num w:numId="{n + 1}"><w:abstractNumId w:val="{n}"/></w:num>' for n in range(3))
    + "</w:numbering>",
}

out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "list-level.docx")
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as package:
    for name, body in PARTS.items():
        package.writestr(zipfile.ZipInfo(name, (2026, 12, 3, 0, 0, 0)), body)
