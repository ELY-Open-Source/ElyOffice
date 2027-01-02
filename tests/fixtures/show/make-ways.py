"""Writes ways.pptx: t.pptx with eight boxes that take the stairs, four ways in and four out."""
import os
import sys
import zipfile

here = os.path.dirname(os.path.abspath(__file__))
source = os.path.join(here, "..", "office", "t.pptx")
out = os.path.join(here, "ways.pptx")
WAYS = ((12, "downLeft"), (9, "upLeft"), (6, "downRight"), (3, "upRight"))
FIRST = 901


def par(inner, delay, attrs=""):
    """One time container that starts `delay` after its parent."""
    return (f'<p:par><p:cTn id="0" fill="hold"{attrs}><p:stCondLst><p:cond delay="{delay}"/></p:stCondLst>'
            f"<p:childTnLst>{inner}</p:childTnLst></p:cTn></p:par>")


def box(at):
    """A black box, the `at`th along the slide."""
    return (f'<p:sp><p:nvSpPr><p:cNvPr id="{FIRST + at}" name="Box {at + 1}"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr>'
            f'<a:xfrm><a:off x="{400000 + at * 1100000}" y="1800000"/><a:ext cx="900000" cy="900000"/></a:xfrm>'
            '<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="000000"/></a:solidFill></p:spPr></p:sp>')


def stair(at, kind, subtype, word):
    """One click that brings or takes box `at` by strips, as PowerPoint writes it."""
    target = f'<p:tgtEl><p:spTgt spid="{FIRST + at}"/></p:tgtEl>'
    way, shown, at = ("in", "visible", 0) if kind == "entr" else ("out", "hidden", 499)
    seen = (f'<p:set><p:cBhvr><p:cTn id="0" dur="1" fill="hold"><p:stCondLst><p:cond delay="{at}"/></p:stCondLst></p:cTn>'
            f"{target}<p:attrNameLst><p:attrName>style.visibility</p:attrName></p:attrNameLst></p:cBhvr>"
            f'<p:to><p:strVal val="{shown}"/></p:to></p:set>')
    strips = (f'<p:animEffect transition="{way}" filter="strips({word})"><p:cBhvr><p:cTn id="0" dur="500"/>{target}'
              "</p:cBhvr></p:animEffect>")
    preset = f' presetID="18" presetClass="{kind}" presetSubtype="{subtype}" nodeType="clickEffect"'
    return par(par(par(seen + strips if kind == "entr" else strips + seen, 0, preset), 0), "indefinite")


ways = [(kind, *way) for kind in ("entr", "exit") for way in WAYS]
clicks = "".join(stair(at, *way) for at, way in enumerate(ways))
boxes = "".join(box(at) for at in range(len(ways)))
parts = ('<p:timing><p:tnLst><p:par><p:cTn id="0" dur="indefinite" restart="never" nodeType="tmRoot"><p:childTnLst>'
         '<p:seq concurrent="1" nextAc="seek"><p:cTn id="0" dur="indefinite" nodeType="mainSeq"><p:childTnLst>'
         f"{clicks}</p:childTnLst></p:cTn>"
         '<p:prevCondLst><p:cond evt="onPrev" delay="0"><p:tgtEl><p:sldTgt/></p:tgtEl></p:cond></p:prevCondLst>'
         '<p:nextCondLst><p:cond evt="onNext" delay="0"><p:tgtEl><p:sldTgt/></p:tgtEl></p:cond></p:nextCondLst>'
         "</p:seq></p:childTnLst></p:cTn></p:par></p:tnLst></p:timing>").split('<p:cTn id="0"')
timing = parts[0] + "".join(f'<p:cTn id="{at}"{part}' for at, part in enumerate(parts[1:], 1))

with zipfile.ZipFile(source) as old, zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as new:
    for item in old.infolist():
        data = old.read(item)
        if item.filename == "ppt/slides/slide1.xml":
            text = data.decode("utf-8")
            if text.count("</p:spTree>") != 1 or "<p:timing" in text:
                sys.exit("make-ways.py: slide 1 is not as it was")
            text = text.replace("</p:spTree>", boxes + "</p:spTree>")
            data = text.replace("</p:sld>", timing + "</p:sld>").encode("utf-8")
        new.writestr(item, data)
