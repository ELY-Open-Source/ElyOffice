"""A DOCX of Word formulas, one structure a paragraph."""
import sys
import zipfile
r = lambda t, p="": f"<m:r>{p}<m:t>{t}</m:t></m:r>"
e = lambda tag, x: f"<m:{tag}>{x}</m:{tag}>"
F = {
 "fraction": e("f", e("num", r("a")) + e("den", r("b"))),
 "bar-less": "<m:f><m:fPr><m:type m:val=\"noBar\"/></m:fPr>" + e("num", r("n")) + e("den", r("k")) + "</m:f>",
 "linear": "<m:f><m:fPr><m:type m:val=\"lin\"/></m:fPr>" + e("num", r("a")) + e("den", r("b")) + "</m:f>",
 "radical": "<m:rad><m:radPr><m:degHide m:val=\"1\"/></m:radPr><m:deg/>" + e("e", r("x")) + "</m:rad>",
 "root": e("rad", e("deg", r("3")) + e("e", r("x"))),
 "sub": e("sSub", e("e", r("x")) + e("sub", r("i"))),
 "sup": e("sSup", e("e", r("x")) + e("sup", r("2"))),
 "subsup": e("sSubSup", e("e", r("x")) + e("sub", r("i")) + e("sup", r("2"))),
 "prescript": e("sPre", e("sub", r("a")) + e("sup", r("b")) + e("e", r("X"))),
 "sum": "<m:nary><m:naryPr><m:chr m:val=\"∑\"/><m:limLoc m:val=\"undOvr\"/></m:naryPr>" + e("sub", r("i=1")) + e("sup", r("n")) + e("e", r("i")) + "</m:nary>",
 "integral": "<m:nary><m:naryPr><m:limLoc m:val=\"subSup\"/></m:naryPr>" + e("sub", r("0")) + e("sup", r("1")) + e("e", r("x")) + "</m:nary>",
 "brackets": "<m:d><m:dPr><m:begChr m:val=\"[\"/><m:endChr m:val=\"]\"/></m:dPr>" + e("e", r("x")) + "</m:d>",
 "cases": "<m:d><m:dPr><m:begChr m:val=\"{\"/><m:endChr m:val=\"\"/></m:dPr>" + e("e", e("eqArr", e("e", r("a")) + e("e", r("b")))) + "</m:d>",
 "matrix": e("m", e("mr", e("e", r("a")) + e("e", r("b"))) + e("mr", e("e", r("c")) + e("e", r("d")))),
 "function": e("func", e("fName", r("sin", "<m:rPr><m:sty m:val=\"p\"/></m:rPr>")) + e("e", r("x"))),
 "limit": e("limLow", e("e", r("lim")) + e("lim", r("n"))),
 "limit-over": e("limUpp", e("e", r("x")) + e("lim", r("n"))),
 "accent": "<m:acc><m:accPr><m:chr m:val=\"\u0302\"/></m:accPr>" + e("e", r("x")) + "</m:acc>",
 "bar": "<m:bar><m:barPr><m:pos m:val=\"top\"/></m:barPr>" + e("e", r("x")) + "</m:bar>",
 "brace": "<m:groupChr><m:groupChrPr><m:chr m:val=\"⏟\"/></m:groupChrPr>" + e("e", r("x")) + "</m:groupChr>",
 "box": e("box", e("e", r("x"))), "border": e("borderBox", e("e", r("x"))), "phantom": e("phant", e("e", r("x"))),
 "greek": r("α+β≤γ"),
}
ns = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"'
body = "".join(f"<w:p><w:r><w:t>{n}: </w:t></w:r><m:oMath>{x}</m:oMath></w:p>" for n, x in F.items())
CT = '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>'
RL = '<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>'
DOC = f'<?xml version="1.0" encoding="UTF-8"?><w:document {ns}><w:body>{body}</w:body></w:document>'
with zipfile.ZipFile(sys.argv[1], "w", zipfile.ZIP_DEFLATED) as z:
    for name, text in (("[Content_Types].xml", CT), ("_rels/.rels", RL), ("word/document.xml", DOC)):
        z.writestr(zipfile.ZipInfo(name, (2026, 12, 22, 0, 0, 0)), text, zipfile.ZIP_DEFLATED)
