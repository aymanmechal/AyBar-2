# Prépare les polices embarquées : une fois, à la main (uv run --with fonttools --with brotli --with shapely tools/fonts.py <dossier des sources>).
import sys, json
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.merge import Merger
from fontTools.subset import Subsetter, Options
from fontTools.varLib.instancer import instantiateVariableFont
from arrondi import round_font
from logo import add_logo
src, out = Path(sys.argv[1]), Path(__file__).parent.parent / 'assets'

def rename(f, family):
    n = f['name']
    n.names = [r for r in n.names if r.nameID in (0, 13, 14)]
    for i, v in ((1, family), (2, 'Regular'), (3, family), (4, family), (6, family.replace(' ', '')), (16, family), (17, 'Regular')):
        n.setName(v, i, 3, 1, 0x409)
    f['OS/2'].usWeightClass, f['OS/2'].usWidthClass = 400, 5
    f['OS/2'].fsSelection = (f['OS/2'].fsSelection & ~0x21) | 0x40
    f['head'].macStyle = 0
    if 'STAT' in f: del f['STAT']

def text(name, family, **axes):
    parts = []
    for p in ('latin', 'latin-ext'):
        f = TTFont(src / f'{name}-{p}.woff2'); f.flavor = None
        have = {a.axisTag for a in f['fvar'].axes}
        f = instantiateVariableFont(f, {**{a.axisTag: a.defaultValue for a in f['fvar'].axes}, **{k: v for k, v in axes.items() if k in have}})
        t = out / f'_{p}.ttf'; f.save(t); parts.append(str(t))
    m = Merger().merge(parts); rename(m, family)
    m.save(out / (family.replace(' ', '') + '.ttf'))
    for p in parts: Path(p).unlink()

text('BricolageGrotesque', 'Ay Titre', wght=700, opsz=20)
text('InstrumentSans', 'Ay Texte', wght=450)
text('InstrumentSans', 'Ay Fort', wght=620)
icons = json.loads((Path(__file__).parent / 'icons.json').read_text())
logos = json.loads((Path(__file__).parent / 'logos.json').read_text())
for f_in, fam in (('phosphor.ttf', 'Ay Icones'), ('phosphor-fill.ttf', 'Ay Icones Pleines')):
    f = TTFont(src / f_in); o = Options(); o.layout_features = []; o.glyph_names = False
    s = Subsetter(o); s.populate(unicodes=[int(c, 16) for c in icons.values()]); s.subset(f); round_font(f); rename(f, fam)
    for n, l in logos.items(): add_logo(f, n, l['code'], l['size'], l['path'])
    f.save(out / (fam.replace(' ', '') + '.ttf'))
rs = '// Fait par tools/fonts.py : ne pas modifier à la main.\n' + ''.join(f"pub const {k.upper().replace('-', '_')}: char = '\\u{{{v}}}';\n" for k, v in {**icons, **{n + '-logo': l['code'] for n, l in logos.items()}}.items())
(Path(__file__).parent.parent / 'src' / 'ui' / 'icons.rs').write_text('#![allow(dead_code)]\n' + rs, encoding='utf8')
