"""Writes texts embedding alias.ttf, free or barring edits."""

import os
import struct
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
ODT = "application/vnd.oasis.opendocument.text"
NS = "urn:oasis:names:tc:opendocument:xmlns:"
CONTENT = f"""<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:office="{NS}office:1.0" xmlns:style="{NS}style:1.0" xmlns:text="{NS}text:1.0" xmlns:svg="{NS}svg-compatible:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" office:version="1.3"><office:font-face-decls><style:font-face style:name="F" svg:font-family="'Ely Alias Sans'"><svg:font-face-src><svg:font-face-uri xlink:href="Fonts/f.ttf" xlink:type="simple"><svg:font-face-format svg:string="truetype"/></svg:font-face-uri></svg:font-face-src></style:font-face></office:font-face-decls><office:automatic-styles><style:style style:name="P" style:family="paragraph"><style:text-properties style:font-name="F"/></style:style></office:automatic-styles><office:body><office:text><text:p text:style-name="P">Hello</text:p></office:text></office:body></office:document-content>"""
MANIFEST = f"""<?xml version="1.0" encoding="UTF-8"?>
<manifest:manifest xmlns:manifest="{NS}manifest:1.0" manifest:version="1.3"><manifest:file-entry manifest:full-path="/" manifest:version="1.3" manifest:media-type="{ODT}"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/><manifest:file-entry manifest:full-path="Fonts/f.ttf" manifest:media-type="application/x-font-ttf"/></manifest:manifest>"""


def barred(rights):
    with open(os.path.join(HERE, "alias.ttf"), "rb") as file:
        font = bytearray(file.read())
    entry = font.index(b"OS/2")
    table = struct.unpack_from(">I", font, entry + 8)[0]
    struct.pack_into(">H", font, table + 8, rights)
    return bytes(font)


def pack(name, parts):
    with zipfile.ZipFile(os.path.join(HERE, name), "w") as out:
        for path, data in parts:
            out.writestr(zipfile.ZipInfo(path), data)


def odt(name, rights):
    pack(name, [
        ("mimetype", ODT.encode()),
        ("content.xml", CONTENT.encode()),
        ("Fonts/f.ttf", barred(rights)),
        ("META-INF/manifest.xml", MANIFEST.encode()),
    ])


HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
OOXML = "http://schemas.openxmlformats.org/"
RELS = f'{HEAD}<Relationships xmlns="{OOXML}package/2006/relationships">'
REL = f"{OOXML}officeDocument/2006/relationships"
WORD = f'xmlns:w="{OOXML}wordprocessingml/2006/main" xmlns:r="{REL}"'
MAIN = "application/vnd.openxmlformats-officedocument.wordprocessingml."
GUID = "00112233-4455-6677-8899-AABBCCDDEEFF"


def docx(name, rights):
    font = bytearray(barred(rights))
    # Word hides the first 32 bytes behind the reversed GUID.
    key = bytes.fromhex(GUID.replace("-", ""))[::-1]
    for at in range(32):
        font[at] ^= key[at % 16]
    pack(name, [
        ("[Content_Types].xml", f'{HEAD}<Types xmlns="{OOXML}package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="odttf" ContentType="application/vnd.openxmlformats-officedocument.obfuscatedFont"/><Override PartName="/word/document.xml" ContentType="{MAIN}document.main+xml"/><Override PartName="/word/fontTable.xml" ContentType="{MAIN}fontTable+xml"/></Types>'),
        ("_rels/.rels", f'{RELS}<Relationship Id="rId1" Type="{REL}/officeDocument" Target="word/document.xml"/></Relationships>'),
        ("word/document.xml", f'{HEAD}<w:document {WORD}><w:body><w:p><w:r><w:rPr><w:rFonts w:ascii="Ely Alias Sans" w:hAnsi="Ely Alias Sans"/></w:rPr><w:t>Hello</w:t></w:r></w:p></w:body></w:document>'),
        ("word/_rels/document.xml.rels", f'{RELS}<Relationship Id="rId1" Type="{REL}/fontTable" Target="fontTable.xml"/></Relationships>'),
        ("word/fontTable.xml", f'{HEAD}<w:fonts {WORD}><w:font w:name="Ely Alias Sans"><w:embedRegular r:id="rId1" w:fontKey="{{{GUID}}}"/></w:font></w:fonts>'),
        ("word/_rels/fontTable.xml.rels", f'{RELS}<Relationship Id="rId1" Type="{REL}/font" Target="fonts/font1.odttf"/></Relationships>'),
        ("word/fonts/font1.odttf", bytes(font)),
    ])


# fsType: 4 allows preview and print alone, 0 everything.
odt("font-restricted.odt", 4)
odt("font-free.odt", 0)
docx("font-restricted.docx", 4)
