"""Writes sections-odd-zip64.pptx: zip64 marks only part of a full extra."""
import os
import struct
import sys

here = os.path.dirname(os.path.abspath(__file__))
source = os.path.join(here, "sections-zip64.pptx")
out = os.path.join(here, "sections-odd-zip64.pptx")
NAME = b"ppt/presentation.xml"

data = bytearray(open(source, "rb").read())
central = data.rfind(NAME) - 46
if data[central:central + 4] != b"PK\x01\x02":
    sys.exit("make-odd-zip64.py: the part's record moved")
extra = central + 46 + len(NAME)
ident, size = struct.unpack_from("<HH", data, extra)
if ident != 1 or size < 16:
    sys.exit("make-odd-zip64.py: no full zip64 extra")
# The plain size is written out; the extra still holds it first.
plain = struct.unpack_from("<Q", data, extra + 4)[0]
struct.pack_into("<I", data, central + 24, plain)
open(out, "wb").write(bytes(data))
