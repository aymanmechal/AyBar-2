"""Le guide d'installation d'une page : docs/AyBar-2-guide.pdf.
Avant : `aybar.exe --captures captures/net --net` et `aybar.exe --captures captures/neuf --neuf --net`.
Puis : uv run --no-project --with playwright python tools/guide.py"""
import re
from pathlib import Path
from playwright.sync_api import sync_playwright

R = Path(__file__).resolve().parent.parent
V = re.search(r'^version = "(.+)"', (R / 'Cargo.toml').read_text(encoding='utf8'), re.M)[1]
LIEN = f'https://github.com/aymanmechal/AyBar-2/releases/download/v{V}/AyBar-2.exe'
u = lambda p: (R / p).as_uri()
HTML = f"""<!doctype html><html lang="fr"><meta charset="utf8"><title>Installer AyBar 2</title><style>
@font-face {{ font-family: Titre; src: url({u('assets/AyTitre.ttf')}) }}
@font-face {{ font-family: Texte; src: url({u('assets/AyTexte.ttf')}) }}
@font-face {{ font-family: Fort; src: url({u('assets/AyFort.ttf')}) }}
@page {{ size: A4; margin: 0 }}
* {{ box-sizing: border-box; margin: 0 }}
body {{ width: 210mm; height: 297mm; padding: 15mm 16mm 13mm; background: #FBE2D3; color: #2B1B14; font: 13.5pt/1.4 Texte; display: flex; flex-direction: column; justify-content: space-between; -webkit-print-color-adjust: exact }}
h1 {{ font: 38pt/1 Titre }} h2 {{ font: 21pt/1.15 Titre }} b {{ font-family: Fort; font-weight: normal }}
.barre {{ height: 14mm; background: url({u('captures/net/clair-barre-twitch.png')}) center bottom / 335mm auto; border-radius: 4mm }}
.pas {{ background: #FFF6EF; border-radius: 6mm; padding: 7mm 8mm; display: flex; align-items: center; gap: 7mm }}
.n {{ flex: none; width: 15mm; height: 15mm; border-radius: 50%; background: #FF6B45; color: #2A1004; font: 23pt/15mm Titre; text-align: center }}
.pas > div:nth-child(2) {{ flex: 1 }} p {{ margin-top: 1.5mm; color: #6E5246 }} p b {{ color: #2B1B14 }}
.bouton {{ flex: none; background: #FF6B45; color: #2A1004; font: 17pt/1 Fort; text-decoration: none; padding: 5.5mm 9mm; border-radius: 4mm }}
.bleu {{ flex: none; width: 74mm; background: #0A64AD; color: #fff; padding: 5mm; font: 8pt/1.4 'Segoe UI', sans-serif }}
.bleu strong {{ display: block; font: 13pt/1.2 'Segoe UI', sans-serif; margin-bottom: 2mm }}
.bleu u {{ background: #fff; color: #0A64AD; padding: .3mm 1.2mm; font-weight: 600 }} .bleu i {{ display: block; width: max-content; margin: 4mm 0 0 auto; border: .5mm solid #fff; padding: 1.2mm 4mm; font-style: normal; font-weight: 600 }}
.pas img {{ flex: none; width: 65mm; border-radius: 4mm; box-shadow: 0 0 0 .3mm #F0CDB9 }}
.fin {{ text-align: center; color: #6E5246 }} .fin b {{ color: #2B1B14 }}
</style>
<h1>Installe AyBar 2</h1>
<div class="barre"></div>
<div class="pas"><div class="n">1</div><div><h2>Télécharge</h2></div><a class="bouton" href="{LIEN}">Télécharger AyBar</a></div>
<div class="pas"><div class="n">2</div><div><h2>Ouvre le fichier</h2><p>Écran bleu ? C'est normal.<br><b>Informations complémentaires</b>, puis <b>Exécuter quand même</b>.</p></div>
<div class="bleu"><strong>Windows a protégé votre ordinateur</strong><u>Informations complémentaires</u><i>Exécuter quand même</i></div></div>
<div class="pas"><div class="n">3</div><div><h2>Choisis, puis clique sur Installer</h2><p>C'est fini.</p></div><img src="{u('captures/neuf/clair-neuf-accueil.png')}"></div>
<div class="fin">Tu n'aimes pas ? <b>Clic droit sur la barre, Quitter AyBar.</b> Ta barre Windows revient.</div>
</html>"""
page_html = R / 'captures' / 'guide.html'; page_html.write_text(HTML, encoding='utf8')
with sync_playwright() as p:
    b = p.chromium.launch(); g = b.new_page(viewport={'width': 794, 'height': 1123}); g.goto(page_html.as_uri()); g.wait_for_timeout(300)
    g.screenshot(path=str(R / 'captures' / 'guide.png')); g.pdf(path=str(R / 'docs' / 'AyBar-2-guide.pdf'), prefer_css_page_size=True, print_background=True); b.close()
