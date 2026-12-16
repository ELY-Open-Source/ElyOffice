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


def parts(style, styles):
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
        "word/document.xml": HEAD + f"<w:document {W}><w:body>{body(style)}<w:sectPr/></w:body></w:document>",
        "word/settings.xml": HEAD + f"<w:settings {W}><w:compat><w:ulTrailSpace/></w:compat></w:settings>",
        "word/styles.xml": HEAD
        + f'<w:styles {W}><w:docDefaults><w:rPrDefault><w:rPr><w:sz w:val="21"/><w:szCs w:val="21"/></w:rPr></w:rPrDefault></w:docDefaults>{styles}</w:styles>',
    }


def package(path, style="", styles=""):
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as out:
        for name, data in parts(style, styles).items():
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
cover = to_doc(os.path.join(here, "cover.docx"), here)
# PDxcLeft1 198 then PDxaLeft 1504 becomes a left pair.
swapped(cover, "5744c6005e84e005", ("cover-zero-first.doc", "cover-zero-last.doc"))
with tempfile.TemporaryDirectory() as work:
    styled = os.path.join(work, "styled.docx")
    package(styled, '<w:pStyle w:val="Indented"/>', INDENTED)
    # PDxcLeft1 198 then PDxcLeft 200, under the two-character style.
    swapped(to_doc(styled, work), "5744c6005644c800", ("cover-styled-first.doc", "cover-styled-last.doc"))
