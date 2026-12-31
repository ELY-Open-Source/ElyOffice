"""Writes texts embedding alias.ttf, free or barring edits."""

import os
import struct
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
NS = "urn:oasis:names:tc:opendocument:xmlns:"
KIND = "application/vnd.oasis.opendocument."
# The text, a sheet's cell and a slide's box, all saying Hello.
BODIES = {
    "text": '<office:text><text:p text:style-name="P">Hello</text:p></office:text>',
    "spreadsheet": '<office:spreadsheet><table:table table:name="S"><table:table-row><table:table-cell table:style-name="C" office:value-type="string"><text:p>Hello</text:p></table:table-cell></table:table-row></table:table></office:spreadsheet>',
    "presentation": '<office:presentation><draw:page draw:name="P1"><draw:frame svg:x="2cm" svg:y="2cm" svg:width="10cm" svg:height="3cm"><draw:text-box><text:p text:style-name="P">Hello</text:p></draw:text-box></draw:frame></draw:page></office:presentation>',
}


def content(kind):
    return f"""<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:office="{NS}office:1.0" xmlns:style="{NS}style:1.0" xmlns:text="{NS}text:1.0" xmlns:table="{NS}table:1.0" xmlns:draw="{NS}drawing:1.0" xmlns:svg="{NS}svg-compatible:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" office:version="1.3"><office:font-face-decls><style:font-face style:name="F" svg:font-family="'Ely Alias Sans'"><svg:font-face-src><svg:font-face-uri xlink:href="Fonts/f.ttf" xlink:type="simple"><svg:font-face-format svg:string="truetype"/></svg:font-face-uri></svg:font-face-src></style:font-face></office:font-face-decls><office:automatic-styles><style:style style:name="P" style:family="paragraph"><style:text-properties style:font-name="F"/></style:style><style:style style:name="C" style:family="table-cell"><style:text-properties style:font-name="F"/></style:style></office:automatic-styles><office:body>{BODIES[kind]}</office:body></office:document-content>"""


def manifest(kind):
    return f"""<?xml version="1.0" encoding="UTF-8"?>
<manifest:manifest xmlns:manifest="{NS}manifest:1.0" manifest:version="1.3"><manifest:file-entry manifest:full-path="/" manifest:version="1.3" manifest:media-type="{KIND}{kind}"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/><manifest:file-entry manifest:full-path="Fonts/f.ttf" manifest:media-type="application/x-font-ttf"/></manifest:manifest>"""


def barred(rights):
    with open(os.path.join(HERE, "alias.ttf"), "rb") as file:
        font = bytearray(file.read())
    entry = font.index(b"OS/2")
    table = struct.unpack_from(">I", font, entry + 8)[0]
    struct.pack_into(">H", font, table + 8, rights)
    return bytes(font)


def pack(name, parts, how=zipfile.ZIP_STORED):
    with zipfile.ZipFile(os.path.join(HERE, name), "w") as out:
        for path, data in parts:
            out.writestr(zipfile.ZipInfo(path), data, how)


def odf(name, kind, rights):
    pack(name, [
        ("mimetype", (KIND + kind).encode()),
        ("content.xml", content(kind).encode()),
        ("Fonts/f.ttf", barred(rights)),
        ("META-INF/manifest.xml", manifest(kind).encode()),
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


def eot(rights):
    """The font as PowerPoint embeds it, uncompressed."""
    font = barred(rights)
    name = "Ely Alias Sans".encode("utf-16-le")
    head = struct.pack("<IIII10sBBIHH", 0, len(font), 0x00020001, 0, bytes(10), 1, 0, 400, rights, 0x504C)
    head += bytes(4 * 11)
    # Family, style, version and full name, then no root.
    for text in (name, b"", b"", name, b""):
        head += struct.pack("<HH", 0, len(text)) + text
    return struct.pack("<I", len(head) + len(font)) + head[4:] + font


def pptx(name, rights):
    """t.pptx with the font embedded and no text in it."""
    with zipfile.ZipFile(os.path.join(HERE, "t.pptx")) as deck:
        parts = {item.filename: deck.read(item.filename) for item in deck.infolist()}

    def put(path, old, new):
        assert old in parts[path], (path, old)
        parts[path] = parts[path].replace(old, new, 1)

    deck = "ppt/presentation.xml"
    put(deck, b"<p:presentation ", b'<p:presentation embedTrueTypeFonts="1" ')
    fonts = b'<p:embeddedFontLst><p:embeddedFont><p:font typeface="Ely Alias Sans"/><p:regular r:id="rId99"/></p:embeddedFont></p:embeddedFontLst>'
    put(deck, b"</p:presentation>", fonts + b"</p:presentation>")
    put("ppt/_rels/presentation.xml.rels", b"</Relationships>", f'<Relationship Id="rId99" Type="{REL}/font" Target="fonts/font1.fntdata"/></Relationships>'.encode())
    parts["ppt/fonts/font1.fntdata"] = eot(rights)
    pack(name, parts.items(), zipfile.ZIP_DEFLATED)


# fsType: 4 allows preview and print alone, 0 everything.
odf("font-restricted.odt", "text", 4)
odf("font-restricted.ods", "spreadsheet", 4)
odf("font-restricted.odp", "presentation", 4)
odf("font-free.odt", "text", 0)
docx("font-restricted.docx", 4)
pptx("font-restricted.pptx", 4)
