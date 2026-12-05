"""Writes slanted.pdf: one Letter page with a highlight turned 45 degrees."""

from pathlib import Path

QUAD = "222.22 336.36 363.64 477.78 236.36 322.22 377.78 463.64"
OBJECTS = [
    "<< /Type /Catalog /Pages 2 0 R >>",
    "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Annots [4 0 R] >>",
    "<< /Type /Annot /Subtype /Highlight /Rect [222.22 322.22 377.78 477.78] "
    f"/QuadPoints [{QUAD}] /C [1 1 0] /T (Ann) /Contents () >>",
]

out = b"%PDF-1.7\n"
offsets = []
for number, body in enumerate(OBJECTS, 1):
    offsets.append(len(out))
    out += f"{number} 0 obj\n{body}\nendobj\n".encode()
table = len(out)
out += f"xref\n0 {len(OBJECTS) + 1}\n0000000000 65535 f \n".encode()
out += b"".join(f"{offset:010d} 00000 n \n".encode() for offset in offsets)
out += f"trailer\n<< /Size {len(OBJECTS) + 1} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n".encode()
(Path(__file__).parent / "slanted.pdf").write_bytes(out)
