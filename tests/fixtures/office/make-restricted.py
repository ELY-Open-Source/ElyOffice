"""Writes two texts embedding alias.ttf: one bars editing, one not."""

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


def write(name, rights):
    with open(os.path.join(HERE, "alias.ttf"), "rb") as file:
        font = bytearray(file.read())
    entry = font.index(b"OS/2")
    table = struct.unpack_from(">I", font, entry + 8)[0]
    struct.pack_into(">H", font, table + 8, rights)
    parts = [
        ("mimetype", ODT.encode()),
        ("content.xml", CONTENT.encode()),
        ("Fonts/f.ttf", bytes(font)),
        ("META-INF/manifest.xml", MANIFEST.encode()),
    ]
    with zipfile.ZipFile(os.path.join(HERE, name), "w") as out:
        for path, data in parts:
            out.writestr(zipfile.ZipInfo(path), data)


# fsType: 4 allows preview and print alone, 0 everything.
write("font-restricted.odt", 4)
write("font-free.odt", 0)
