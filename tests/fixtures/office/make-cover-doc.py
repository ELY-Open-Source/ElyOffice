"""Writes cover.docx, and cover.doc as SOFFICE (argument one) saves it."""
import os
import subprocess
import sys
import tempfile
import zipfile

HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
W = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"
TYPE = "application/vnd.openxmlformats-officedocument.wordprocessingml."
BOLD = '<w:b/><w:bCs/><w:sz w:val="30"/><w:szCs w:val="30"/>'
LABEL = '<w:r><w:rPr>' + BOLD + "</w:rPr><w:t>{}</w:t></w:r>"
BLANK = '<w:r><w:rPr>' + BOLD + '<w:u w:val="single"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r>'
SPACES = " " * 24

# Twips left and first; twips left, first in characters.
def body(style):
    return (
        f'<w:p><w:pPr><w:ind w:left="1680" w:firstLine="420"/></w:pPr>{LABEL.format("专业：")}{BLANK.format(SPACES)}</w:p>'
        f'<w:p><w:pPr>{style}<w:ind w:left="1504" w:firstLine="595" w:firstLineChars="198"/></w:pPr>{LABEL.format("班级：")}{BLANK.format(SPACES)}</w:p>'
        f'<w:p>{LABEL.format("无缩进")}</w:p>'
    )


# A paragraph style two characters in, for the inherited case.
INDENTED = '<w:style w:type="paragraph" w:styleId="Indented"><w:name w:val="Indented"/><w:pPr><w:ind w:leftChars="200"/></w:pPr></w:style>'


def run(text, size=30, line=""):
    return f'<w:r><w:rPr><w:sz w:val="{size}"/><w:szCs w:val="{size}"/>{line}</w:rPr><w:t xml:space="preserve">{text}</w:t></w:r>'


UNDER = '<w:u w:val="single"/>'
# Blanks in runs of their own, on a page 2520 twips wide.
RUNS = (
    "".join(
        f"<w:p>{p}</w:p>"
        for p in (
            run("Lab: ") + run(SPACES, line=UNDER),
            run("Lab:") + run(" " * 12, line=UNDER) + run(" " * 12),
            run("Lab:") + run(SPACES, 60, UNDER),
            run("Lab:", 60) + run(SPACES, line=UNDER),
            '<w:pPr><w:jc w:val="center"/></w:pPr>' + run("Lab:") + run(SPACES, line=UNDER),
            '<w:pPr><w:jc w:val="right"/></w:pPr>'
            + run("Lab:")
            + run(" " * 12, line='<w:color w:val="FF0000"/>')
            + run(" " * 12),
        )
    )
    + '<w:sectPr><w:pgSz w:w="5400" w:h="8000"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="0" w:footer="0" w:gutter="0"/></w:sectPr>'
)


# Two fixed cells; the right runs right to left, three alignments.
CELL = '<w:tc><w:tcPr><w:tcW w:w="2520" w:type="dxa"/></w:tcPr><w:p>{}</w:p></w:tc>'
RTL = (
    '<w:tbl><w:tblPr><w:tblW w:w="5040" w:type="dxa"/><w:tblLayout w:type="fixed"/></w:tblPr>'
    '<w:tblGrid><w:gridCol w:w="2520"/><w:gridCol w:w="2520"/></w:tblGrid>'
    + "".join(
        "<w:tr>"
        + CELL.format(run("Left Cell"))
        + CELL.format(f"<w:pPr><w:bidi/>{jc}</w:pPr>" + run("Lab:" + " " * 72, line=UNDER))
        + "</w:tr>"
        for jc in ("", '<w:jc w:val="center"/>', '<w:jc w:val="right"/>')
    )
    + "</w:tbl><w:p/>"
    + '<w:sectPr><w:pgSz w:w="7920" w:h="8000"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="0" w:footer="0" w:gutter="0"/></w:sectPr>'
)


def parts(style, styles, compat, content=None):
    return {
        "[Content_Types].xml": HEAD
        + '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
        '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
        '<Default Extension="xml" ContentType="application/xml"/>'
        f'<Override PartName="/word/document.xml" ContentType="{TYPE}document.main+xml"/>'
        f'<Override PartName="/word/settings.xml" ContentType="{TYPE}settings+xml"/>'
        f'<Override PartName="/word/styles.xml" ContentType="{TYPE}styles+xml"/></Types>',
        "_rels/.rels": HEAD
        + '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
        f'<Relationship Id="rId1" Type="{REL}officeDocument" Target="word/document.xml"/></Relationships>',
        "word/_rels/document.xml.rels": HEAD
        + '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
        f'<Relationship Id="rId1" Type="{REL}styles" Target="styles.xml"/>'
        f'<Relationship Id="rId2" Type="{REL}settings" Target="settings.xml"/></Relationships>',
        "word/document.xml": HEAD + f"<w:document {W}><w:body>{content or body(style) + "<w:sectPr/>"}</w:body></w:document>",
        "word/settings.xml": HEAD + f"<w:settings {W}><w:compat>{compat}</w:compat></w:settings>",
        "word/styles.xml": HEAD
        + f'<w:styles {W}><w:docDefaults><w:rPrDefault><w:rPr><w:sz w:val="21"/><w:szCs w:val="21"/></w:rPr></w:rPrDefault></w:docDefaults>{styles}</w:styles>',
    }


def package(path, style="", styles="", compat="<w:ulTrailSpace/>", content=None):
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as out:
        for name, data in parts(style, styles, compat, content).items():
            out.writestr(zipfile.ZipInfo(name, (2026, 12, 16, 0, 0, 0)), data)


def to_doc(docx, outdir):
    with tempfile.TemporaryDirectory() as profile:
        home = "file:///" + profile.replace("\\", "/").lstrip("/")
        subprocess.run(
            [sys.argv[1], f"-env:UserInstallation={home}", "--headless", "--convert-to", "doc", "--outdir", outdir, docx],
            check=True,
        )
    return os.path.join(outdir, os.path.splitext(os.path.basename(docx))[0] + ".doc")


def swapped(doc, sprms, names):
    """Writes doc with sprms replaced, zero left first then last."""
    data = open(doc, "rb").read()
    assert data.count(bytes.fromhex(sprms)) == 1, sprms
    for name, order in zip(names, ("56440000" "5e84e005", "5e84e005" "56440000")):
        with open(os.path.join(here, name), "wb") as out:
            out.write(data.replace(bytes.fromhex(sprms), bytes.fromhex(order)))


here = os.path.dirname(os.path.abspath(__file__))
package(os.path.join(here, "cover.docx"))
# Without ulTrailSpace, the trailing blanks stay bare.
package(os.path.join(here, "cover-plain.docx"), compat="")
package(os.path.join(here, "cover-runs.docx"), content=RUNS)
package(os.path.join(here, "cover-rtl.docx"), content=RTL)
cover = to_doc(os.path.join(here, "cover.docx"), here)
# PDxcLeft1 198 then PDxaLeft 1504 becomes a left pair.
swapped(cover, "5744c6005e84e005", ("cover-zero-first.doc", "cover-zero-last.doc"))
with tempfile.TemporaryDirectory() as work:
    styled = os.path.join(work, "styled.docx")
    package(styled, '<w:pStyle w:val="Indented"/>', INDENTED)
    # PDxcLeft1 198 then PDxcLeft 200, under the two-character style.
    swapped(to_doc(styled, work), "5744c6005644c800", ("cover-styled-first.doc", "cover-styled-last.doc"))
