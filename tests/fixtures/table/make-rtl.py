"""Writes rtl.xlsx: sheet RTL is right to left, LTR is not (#256)."""
import os
import zipfile

HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
NS = 'xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"'
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"
TYPE = "application/vnd.openxmlformats-officedocument.spreadsheetml."
NAMES = ("RTL", "LTR")


def sheet(rtl):
    view = ' rightToLeft="1"' if rtl else ""
    cells = "".join(
        f'<c r="{ref}" t="inlineStr"><is><t>{text}</t></is></c>'
        for ref, text in (("A1", "مرحبا"), ("B1", "Hello"))
    )
    return (
        HEAD
        + f'<worksheet {NS}><sheetViews><sheetView{view} workbookViewId="0"/></sheetViews>'
        + f'<sheetData><row r="1">{cells}</row></sheetData></worksheet>'
    )


SHEETS = "".join(
    f'<sheet name="{name}" sheetId="{n}" r:id="rId{n}"/>' for n, name in enumerate(NAMES, 1)
)
LINKS = "".join(
    f'<Relationship Id="rId{n}" Type="{REL}worksheet" Target="worksheets/sheet{n}.xml"/>'
    for n in range(1, len(NAMES) + 1)
)
OVERRIDES = "".join(
    f'<Override PartName="/xl/worksheets/sheet{n}.xml" ContentType="{TYPE}worksheet+xml"/>'
    for n in range(1, len(NAMES) + 1)
)
PARTS = {
    "[Content_Types].xml": HEAD
    + '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
    '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
    '<Default Extension="xml" ContentType="application/xml"/>'
    f'<Override PartName="/xl/workbook.xml" ContentType="{TYPE}sheet.main+xml"/>'
    f"{OVERRIDES}</Types>",
    "_rels/.rels": HEAD
    + '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
    f'<Relationship Id="rId1" Type="{REL}officeDocument" Target="xl/workbook.xml"/></Relationships>',
    "xl/workbook.xml": HEAD
    + f'<workbook {NS} xmlns:r="{REL[:-1]}"><sheets>{SHEETS}</sheets></workbook>',
    "xl/_rels/workbook.xml.rels": HEAD
    + '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
    f"{LINKS}</Relationships>",
    "xl/worksheets/sheet1.xml": sheet(True),
    "xl/worksheets/sheet2.xml": sheet(False),
}

out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "rtl.xlsx")
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as package:
    for name, body in PARTS.items():
        package.writestr(name, body)
