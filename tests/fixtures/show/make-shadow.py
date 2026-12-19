"""Writes shadow.pptx: a tilted rectangle with a soft 22% shadow (#254)."""
import os
import zipfile

HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
A = 'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"'
P = 'xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"'
R = 'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"'
NS = f"{A} {R} {P}"
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"
TYPE = "application/vnd.openxmlformats-officedocument.presentationml."
GROUP = ('<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm>'
         '<a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>')


def rels(*links):
    body = "".join(f'<Relationship Id="rId{n}" Type="{REL}{kind}" Target="{target}"/>'
                   for n, (kind, target) in enumerate(links, 1))
    return HEAD + f'<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{body}</Relationships>'


THEME = HEAD + (
    f'<a:theme {A} name="Office"><a:themeElements><a:clrScheme name="Office">'
    + "".join(f'<a:{n}><a:srgbClr val="{v}"/></a:{n}>' for n, v in [
        ("dk1", "000000"), ("lt1", "FFFFFF"), ("dk2", "44546A"), ("lt2", "E7E6E6"), ("accent1", "4472C4"),
        ("accent2", "ED7D31"), ("accent3", "A5A5A5"), ("accent4", "FFC000"), ("accent5", "5B9BD5"),
        ("accent6", "70AD47"), ("hlink", "0563C1"), ("folHlink", "954F72")])
    + '</a:clrScheme><a:fontScheme name="Office"><a:majorFont><a:latin typeface="Calibri"/><a:ea typeface=""/>'
    '<a:cs typeface=""/></a:majorFont><a:minorFont><a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/>'
    '</a:minorFont></a:fontScheme><a:fmtScheme name="Office"><a:fillStyleLst>'
    + '<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>' * 3
    + '</a:fillStyleLst><a:lnStyleLst>' + '<a:ln w="6350"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln>' * 3
    + '</a:lnStyleLst><a:effectStyleLst>' + '<a:effectStyle><a:effectLst/></a:effectStyle>' * 3
    + '</a:effectStyleLst><a:bgFillStyleLst>' + '<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>' * 3
    + "</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>")
MASTER = HEAD + (
    f'<p:sldMaster {NS}><p:cSld><p:spTree>{GROUP}</p:spTree></p:cSld>'
    '<p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" '
    'accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>'
    '<p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst></p:sldMaster>')
LAYOUT = HEAD + (f'<p:sldLayout {NS} type="blank"><p:cSld name="Blank"><p:spTree>{GROUP}</p:spTree></p:cSld>'
                 '<p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>')
PRESENTATION = HEAD + (
    f'<p:presentation {NS}><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst>'
    '<p:sldIdLst><p:sldId id="256" r:id="rId2"/></p:sldIdLst><p:sldSz cx="12192000" cy="6858000"/>'
    '<p:notesSz cx="6858000" cy="9144000"/></p:presentation>')
# The issue's shadow: 7.5 pt blur, 3 pt down, colour 111311 at 22%.
SHADOW = ('<a:effectLst><a:outerShdw blurRad="95400" dist="38160" dir="5400000" algn="bl" rotWithShape="0">'
          '<a:srgbClr val="111311"><a:alpha val="22000"/></a:srgbClr></a:outerShdw></a:effectLst>')


def rect(n, x, rot, effects):
    turn = f' rot="{rot}"' if rot else ""
    return (f'<p:sp><p:nvSpPr><p:cNvPr id="{n}" name="Rect {n}"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr>'
            f'<a:xfrm{turn}><a:off x="{x}" y="1524000"/><a:ext cx="3048000" cy="1524000"/></a:xfrm>'
            '<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="4472C4"/></a:solidFill>'
            f'<a:ln><a:noFill/></a:ln>{effects}</p:spPr></p:sp>')


# At 1280x720: x 200..520 tilted, x 760..1080 plain; y 160..320.
SLIDE = HEAD + (
    f'<p:sld {NS}><p:cSld><p:bg><p:bgPr><a:solidFill><a:srgbClr val="F4F1EA"/></a:solidFill><a:effectLst/>'
    f'</p:bgPr></p:bg><p:spTree>{GROUP}{rect(2, 1905000, 21390000, SHADOW)}{rect(3, 7239000, 0, "")}'
    '</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>')


def parts():
    over = [("/ppt/presentation.xml", "presentation.main+xml"), ("/ppt/slideMasters/slideMaster1.xml", "slideMaster+xml"),
            ("/ppt/slideLayouts/slideLayout1.xml", "slideLayout+xml"), ("/ppt/slides/slide1.xml", "slide+xml")]
    return {
        "[Content_Types].xml": HEAD + '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
        '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
        '<Default Extension="xml" ContentType="application/xml"/>'
        '<Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>'
        + "".join(f'<Override PartName="{n}" ContentType="{TYPE}{k}"/>' for n, k in over) + "</Types>",
        "_rels/.rels": rels(("officeDocument", "ppt/presentation.xml")),
        "ppt/presentation.xml": PRESENTATION,
        "ppt/_rels/presentation.xml.rels": rels(("slideMaster", "slideMasters/slideMaster1.xml"),
                                                 ("slide", "slides/slide1.xml"), ("theme", "theme/theme1.xml")),
        "ppt/theme/theme1.xml": THEME,
        "ppt/slideMasters/slideMaster1.xml": MASTER,
        "ppt/slideMasters/_rels/slideMaster1.xml.rels": rels(("slideLayout", "../slideLayouts/slideLayout1.xml"),
                                                             ("theme", "../theme/theme1.xml")),
        "ppt/slideLayouts/slideLayout1.xml": LAYOUT,
        "ppt/slideLayouts/_rels/slideLayout1.xml.rels": rels(("slideMaster", "../slideMasters/slideMaster1.xml")),
        "ppt/slides/slide1.xml": SLIDE,
        "ppt/slides/_rels/slide1.xml.rels": rels(("slideLayout", "../slideLayouts/slideLayout1.xml")),
    }


here = os.path.dirname(os.path.abspath(__file__))
with zipfile.ZipFile(os.path.join(here, "shadow.pptx"), "w", zipfile.ZIP_DEFLATED) as out:
    for name, body in parts().items():
        out.writestr(zipfile.ZipInfo(name, (2026, 12, 19, 0, 0, 0)), body.encode("utf-8"))
