"""Writes sections-zip64.pptx: sections.pptx with every zip64 record."""
import os
import zipfile

here = os.path.dirname(os.path.abspath(__file__))
source = os.path.join(here, "sections.pptx")
out = os.path.join(here, "sections-zip64.pptx")

# Limits of zero make every size, offset and count zip64.
zipfile.ZIP64_LIMIT = 0
zipfile.ZIP_FILECOUNT_LIMIT = 0
with zipfile.ZipFile(source) as old, zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as new:
    for item in old.infolist():
        new.writestr(item, old.read(item))

# The plain end record then points only at the zip64 one.
with open(out, "r+b") as file:
    data = file.read()
    end = data.rfind(b"PK\x05\x06")
    file.seek(end + 8)
    file.write(b"\xff" * 12)
