"""Writes video-link.xlsx: B1 links to 附件/clip.mp4 beside it (#234)."""
import os
import zipfile

HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
NS = 'xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"'
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"
RELS = '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
TYPE = "application/vnd.openxmlformats-officedocument.spreadsheetml."

SHEET = HEAD + (
    f'<worksheet {NS} xmlns:r="{REL[:-1]}"><sheetData><row r="1">'
    '<c r="A1" t="inlineStr"><is><t>video</t></is></c>'
    '<c r="B1" t="inlineStr"><is><t>clip.mp4</t></is></c>'
    '</row></sheetData><hyperlinks><hyperlink ref="B1" r:id="rId1"/></hyperlinks></worksheet>'
)
PARTS = {
    "[Content_Types].xml": HEAD
    + '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
    '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
    '<Default Extension="xml" ContentType="application/xml"/>'
    f'<Override PartName="/xl/workbook.xml" ContentType="{TYPE}sheet.main+xml"/>'
    f'<Override PartName="/xl/worksheets/sheet1.xml" ContentType="{TYPE}worksheet+xml"/>'
    "</Types>",
    "_rels/.rels": HEAD
    + RELS
    + f'<Relationship Id="rId1" Type="{REL}officeDocument" Target="xl/workbook.xml"/></Relationships>',
    "xl/workbook.xml": HEAD
    + f'<workbook {NS} xmlns:r="{REL[:-1]}"><sheets><sheet name="Sheet" sheetId="1" r:id="rId1"/></sheets></workbook>',
    "xl/_rels/workbook.xml.rels": HEAD
    + RELS
    + f'<Relationship Id="rId1" Type="{REL}worksheet" Target="worksheets/sheet1.xml"/></Relationships>',
    "xl/worksheets/sheet1.xml": SHEET,
    "xl/worksheets/_rels/sheet1.xml.rels": HEAD
    + RELS
    + f'<Relationship Id="rId1" Type="{REL}hyperlink" Target="附件/clip.mp4" TargetMode="External"/>'
    "</Relationships>",
}

out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "video-link.xlsx")
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as package:
    for name, body in PARTS.items():
        package.writestr(name, body)
