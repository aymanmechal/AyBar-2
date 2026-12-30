"""Le guide pour les amis, deux pages (installer, pourquoi) : docs/AyBar-2-guide.pdf.
Les chiffres sont mesurés sur un vrai PC (mémoire propre à chaque app) : à refaire s'ils changent beaucoup.
Avant : les logos dans captures/avatars (kamet0, jltomy, mowraa .png), `aybar.exe --captures captures/guide --guide --net` et `aybar.exe --captures captures/neuf --neuf --net`.
Puis : uv run --no-project --with playwright python tools/guide.py"""
import re
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

R = Path(__file__).resolve().parent.parent
# version du lien : celle de Cargo.toml, ou celle donnée en argument
V = sys.argv[1] if len(sys.argv) > 1 else re.search(r'^version = "(.+)"', (R / 'Cargo.toml').read_text(encoding='utf8'), re.M)[1]
LIEN = f'https://github.com/aymanmechal/AyBar-2/releases/download/v{V}/AyBar-2.exe'
MEMOIRE = {'Chrome': 1570, 'Discord': 970, 'AyBar': 50}  # Mo, le 29 décembre 2026
u = lambda p: (R / p).as_uri()
HTML = f"""<!doctype html><html lang="fr"><meta charset="utf8"><title>Installer AyBar 2</title><style>
@font-face {{ font-family: Titre; src: url({u('assets/AyTitre.ttf')}) }}
@font-face {{ font-family: Texte; src: url({u('assets/AyTexte.ttf')}) }}
@font-face {{ font-family: Fort; src: url({u('assets/AyFort.ttf')}) }}
@page {{ size: A4; margin: 0 }}
* {{ box-sizing: border-box; margin: 0 }}
body {{ color: #2B1B14; font: 13.5pt/1.4 Texte; -webkit-print-color-adjust: exact }}
section {{ width: 210mm; height: 297mm; padding: 15mm 16mm 13mm; background: #FBE2D3; display: flex; flex-direction: column; justify-content: space-between; overflow: hidden; break-inside: avoid }}
h1 {{ font: 38pt/1 Titre }} h2 {{ font: 21pt/1.15 Titre }} b {{ font-family: Fort; font-weight: normal }}
.barre {{ height: 14mm; background: url({u('captures/guide/barre.png')}) center bottom / 280mm auto; border-radius: 4mm }}
.pas {{ background: #FFF6EF; border-radius: 6mm; padding: 7mm 8mm; display: flex; align-items: center; gap: 7mm }}
.n {{ flex: none; width: 15mm; height: 15mm; border-radius: 50%; background: #FF6B45; color: #2A1004; font: 23pt/15mm Titre; text-align: center }}
.pas > div:nth-child(2) {{ flex: 1 }} p {{ margin-top: 1.5mm; color: #6E5246 }} p b {{ color: #2B1B14 }}
.bouton {{ flex: none; background: #FF6B45; color: #2A1004; font: 17pt/1 Fort; text-decoration: none; padding: 5.5mm 9mm; border-radius: 4mm }}
.bleu {{ flex: none; width: 74mm; background: #0A64AD; color: #fff; padding: 5mm; font: 8pt/1.4 'Segoe UI', sans-serif }}
.bleu strong {{ display: block; font: 13pt/1.2 'Segoe UI', sans-serif; margin-bottom: 2mm }}
.bleu u {{ background: #fff; color: #0A64AD; padding: .3mm 1.2mm; font-weight: 600 }} .bleu i {{ display: block; width: max-content; margin: 4mm 0 0 auto; border: .5mm solid #fff; padding: 1.2mm 4mm; font-style: normal; font-weight: 600 }}
.pas img {{ flex: none; width: 65mm; border-radius: 4mm; box-shadow: 0 0 0 .3mm #F0CDB9 }}
.trois {{ display: grid; grid-template-columns: repeat(3, 1fr); gap: 5mm }}
.carte {{ background: #FFF6EF; border-radius: 6mm; padding: 4mm; text-align: center }} .carte p {{ font-size: 12pt; line-height: 1.3 }}
.vue {{ height: 47mm; border-radius: 3.5mm; background-size: 102% auto; background-repeat: no-repeat; background-color: #FBE2D3; margin-bottom: 4mm }}
.ecrans {{ background: #FF6B45; color: #2A1004; border-radius: 6mm; padding: 5mm 8mm; text-align: center; font: 19pt/1.25 Titre }} .ecrans small {{ display: block; font: 12pt/1.35 Fort; margin-top: 1.5mm }}
.leger {{ background: #FFF6EF; border-radius: 6mm; padding: 7mm 8mm }}
.j {{ display: grid; grid-template-columns: 22mm 1fr; align-items: center; margin-top: 3.5mm; font-family: Fort }} .j div {{ display: flex; align-items: center; gap: 3mm }}
.j + p {{ margin-top: 4mm }} .j i {{ display: block; height: 8mm; border-radius: 2mm; background: #F0CDB9 }} .j.nous i {{ background: #FF6B45 }}
.gros {{ font: 21pt/1.2 Titre; white-space: nowrap; color: #A4381A }}
.note {{ font-size: 9pt; text-align: center; color: #6E5246 }}
.fin {{ text-align: center; color: #6E5246 }} .fin b {{ color: #2B1B14 }}
</style>
<section><h1>Installe AyBar 2</h1>
<div class="barre"></div>
<div class="pas"><div class="n">1</div><div><h2>Télécharge</h2></div><a class="bouton" href="{LIEN}">Télécharger AyBar</a></div>
<div class="pas"><div class="n">2</div><div><h2>Ouvre le fichier</h2><p>Écran bleu ? C'est normal.<br><b>Informations complémentaires</b>, puis <b>Exécuter quand même</b>.</p></div>
<div class="bleu"><strong>Windows a protégé votre ordinateur</strong><u>Informations complémentaires</u><i>Exécuter quand même</i></div></div>
<div class="pas"><div class="n">3</div><div><h2>Choisis, puis clique sur Installer</h2><p>C'est fini.</p></div><img src="{u('captures/neuf/clair-neuf-accueil.png')}"></div>
<div class="fin">Tu n'aimes pas ? <b>Clic droit sur la barre, Quitter AyBar.</b> Ta barre Windows revient.</div></section>
<section><h1>Pourquoi l'utiliser ?</h1>
<div class="trois">
<div class="carte"><div class="vue" style="background-image: url({u('captures/guide/discord.png')}); background-position: center -9mm"></div><h2>Discord</h2><p>Qui est en vocal,<br>ton micro en un clic</p></div>
<div class="carte"><div class="vue" style="background-image: url({u('captures/guide/twitch.png')}); background-position: center 3mm; background-size: 107%"></div><h2>Twitch</h2><p>Qui est en live,<br>avec une alerte</p></div>
<div class="carte"><div class="vue" style="background-image: url({u('captures/guide/foot.png')}); background-position: center -.6mm"></div><h2>Foot</h2><p>Le score en direct,<br>sans rien chercher</p></div>
</div>
<div class="ecrans">Tout est rangé et à portée de main.<small>Apps, musique, notes, agenda : tout est dans ta barre.<br>Deux écrans ? Elle reste là pendant que tu joues.</small></div>
<div class="leger"><h2>Ton PC ne va pas ramer</h2><p>Mémoire utilisée :</p>
{''.join(f'<div class="j{" nous" if n == "AyBar" else ""}"><span>{n}</span><div><i style="width: {m / MEMOIRE["Chrome"] * 100:.1f}mm"></i>{f"{m:,}".replace(",", " ")} Mo</div></div>' for n, m in MEMOIRE.items())}
<p><b>{round(MEMOIRE["Discord"] / MEMOIRE["AyBar"])} fois moins que Discord.</b> PC de 16 Go : 0,3 %. PC de 8 Go : 0,6 %.</p></div>
<div class="trois">
<div class="carte"><div class="gros">3,6 Mo</div><p>à télécharger, comme une photo de téléphone</p></div>
<div class="carte"><div class="gros">Moins de 1 %</div><p>du processeur,<br>en moyenne</p></div>
<div class="carte"><div class="gros">En jeu</div><p>elle se cache quand tu es en plein écran</p></div>
</div>
<div class="fin"><b>Gratuit. Sans pub. Sans compte à créer.</b></div>
<div class="note">Mesuré sur un vrai PC après 2 h d'utilisation, avec Chrome (plusieurs onglets) et Discord ouverts.</div>
</section>
</html>"""
page_html = R / 'captures' / 'guide.html'; page_html.write_text(HTML, encoding='utf8')
with sync_playwright() as p:
    b = p.chromium.launch(); g = b.new_page(viewport={'width': 794, 'height': 1123}); g.goto(page_html.as_uri()); g.wait_for_timeout(300)
    g.screenshot(path=str(R / 'captures' / 'guide.png')); g.pdf(path=str(R / 'docs' / 'AyBar-2-guide.pdf'), prefer_css_page_size=True, print_background=True); b.close()
