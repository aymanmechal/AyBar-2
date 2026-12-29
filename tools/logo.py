"""Ajoute à une police d'icônes un logo donné en SVG (tools/logos.json), à la même échelle que Phosphor."""
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.svgLib.path import parse_path

def add_logo(f, name, code, size, path, fill=0.8):
    em, up = f['head'].unitsPerEm, f['hhea'].ascent
    k = em * fill / size
    pen = TTGlyphPen(None)
    # y vers le haut, centré comme les autres icônes
    mid = (f['hhea'].ascent + f['hhea'].descent) / 2
    parse_path(path, TransformPen(Cu2QuPen(pen, em / 1000), (k, 0, 0, -k, (em - size * k) / 2, mid + size * k / 2)))
    g = 'logo_' + name
    f.setGlyphOrder(f.getGlyphOrder() + [g])
    f['glyf'][g] = pen.glyph()
    f['hmtx'][g] = (em, 0)
    for t in f['cmap'].tables:
        if t.isUnicode(): t.cmap[int(code, 16)] = g
