# Arrondit les coins des icônes Phosphor : même famille, même trait, coins plus doux.
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from shapely.geometry import Polygon, MultiPolygon
from shapely.ops import unary_union

def outline(gs, name, steps=10):
    pen = DecomposingRecordingPen(gs); gs[name].draw(pen); rings, at = [], None
    for op, a in pen.value:
        if op == 'moveTo': rings.append([a[0]]); at = a[0]
        elif op == 'lineTo': rings[-1].append(a[0]); at = a[0]
        elif op == 'qCurveTo':
            pts = list(a)
            for i, c in enumerate(pts[:-1]):
                end = pts[-1] if i == len(pts) - 2 else ((c[0] + pts[i + 1][0]) / 2, (c[1] + pts[i + 1][1]) / 2)
                for k in range(1, steps + 1):
                    t = k / steps; u = 1 - t
                    rings[-1].append((u * u * at[0] + 2 * u * t * c[0] + t * t * end[0], u * u * at[1] + 2 * u * t * c[1] + t * t * end[1]))
                at = end
    return [r for r in rings if len(r) > 2]
def area(r): return sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(r, r[1:] + r[:1])) / 2

def soft(p, r, thin):
    """Coins arrondis au rayon r ; les traits plus fins que le rayon restent entiers."""
    for k in (r, r * 0.55):
        op = p.buffer(-k, 24).buffer(k, 24)
        rest = p.difference(op)
        keep = [g for g in getattr(rest, 'geoms', [rest]) if not g.is_empty and g.area > 0 and not g.buffer(-thin).is_empty]
        p = unary_union([op] + [g.buffer(0.6) for g in keep]).intersection(p.buffer(0.1))
    return p
def rounded(rings, r=120., stroke=64.):
    # un contour dans un autre est un vide, puis un plein, et ainsi de suite
    p = Polygon()
    for x in sorted(rings, key=lambda x: -abs(area(x))): p = p.symmetric_difference(Polygon(x).buffer(0))
    o = []
    for g in getattr(p, 'geoms', [p]):
        h = [soft(Polygon(i.coords), max(r - stroke, 24.), stroke * 0.42) for i in g.interiors]
        o.append(soft(Polygon(g.exterior.coords), r, stroke * 0.42).difference(unary_union(h)) if h else soft(Polygon(g.exterior.coords), r, stroke * 0.42))
    return unary_union(o).simplify(1.2)
def round_font(f, **k):
    gs = f.getGlyphSet(); done = {}
    for n in f.getGlyphOrder():
        rings = outline(gs, n)
        if not rings: continue
        p = rounded(rings, **k); pen = TTGlyphPen(None)
        for g in (p.geoms if isinstance(p, MultiPolygon) else [p]):
            for ring, cw in [(g.exterior, True)] + [(i, False) for i in g.interiors]:
                c = [(round(x), round(y)) for x, y in ring.coords[:-1]]
                if (area(c) < 0) != cw: c.reverse()
                pen.moveTo(c[0]); [pen.lineTo(q) for q in c[1:]]; pen.closePath()
        done[n] = pen.glyph()
    for n, g in done.items(): f['glyf'][n] = g; f['hmtx'][n] = (f['hmtx'][n][0], min(x for x, _ in g.coordinates))
    for t in ('fpgm', 'prep', 'cvt ', 'gasp', 'hdmx', 'VDMX', 'LTSH'):
        if t in f: del f[t]
