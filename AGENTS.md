# Travailler sur AyBar 2

- Lis d'abord `CURRENT.md` (où on en est), puis seulement les fichiers utiles. `PLAN.md` : le rangement prévu.
- Réponds à Ayman en français, court et clair. Interface en français, tutoiement, pas d'émoji.
- **Rien ne s'ouvre sur son PC.** Vérifie avec `--captures` (PNG) et `--lire` ; les clics réels se testent sur GitHub (`tests/reel.py`).
- AyBar 1 (`../AyBar`) reste sa vraie barre. Ne touche ni à son code ni à `%APPDATA%\AyBar`.
- Plusieurs sessions travaillent parfois en même temps : `git status` et `git fetch` avant de commencer. Ne commite pas les changements d'une autre.
- Smooth (GPL) : idées seulement, jamais de code.

## Commandes

```powershell
powershell -ExecutionPolicy Bypass -File tools/verifier.ps1   # tout vérifier : clippy, tests, captures ; aucune fenêtre
cargo test --locked                                           # la logique seule
cargo run --release -- --lire lire.txt                        # ce que lit chaque module sur ce PC (fichier privé, ignoré par git)
```

## Organisation

| Dossier | Rôle |
|---|---|
| `src/core/` | logique pure, testée : réglages, calculs, phrases, dates, priorités |
| `src/sys/` | appels à Windows, sans rien savoir de l'interface ; `worker.rs` : fils de fond |
| `src/ui/` | `theme.rs` (jetons de la DA), `canvas.rs` (dessin), `mod.rs` (composants) |
| `src/bar.rs`, `src/panels/` | la barre et les panneaux : lisent `App`, renvoient des `Act` |
| `src/control.rs`, `src/control/` | exécute les `Act`, reçoit événements et messages ; un fichier par sujet dans le dossier |
| `src/win.rs` | fenêtres et boucle principale |
| `src/snapshot.rs`, `src/probe.rs` | `--captures` et `--lire` |
| `tests/` | essais réels, pour GitHub seulement : `reel.py` (un écran), `ecrans.py` (deux écrans) |
| `tools/` | vérification, polices, icônes, logo, guide des amis (`guide.py`, à refaire à chaque version : il contient le lien), guide complet (`guide_complet.py`, à refaire quand une fonction change) |

## Règles

- Couleurs, marges et rayons viennent de `theme.rs`. Un panneau n'invente ni composant ni taille.
- Rien de lent dans le fil de l'interface : disque, réseau, son et icônes passent par `worker.rs`.
- Une valeur qui change chaque seconde n'est pas animée : la barre se redessinerait sans arrêt.
- Une fonction, un seul endroit (`docs/WIDGETS.md`).
- Les captures sont à 100 %, comme son écran (`--net` : 150 %). C'est à 100 % que le crénelage se voit : agrandis-les pour juger une icône.
- Icônes : Phosphor, coins arrondis par `tools/arrondi.py`.
- Avant un commit : `tools/verifier.ps1`, puis regarder les captures.
- Une nouvelle connexion à Internet s'ajoute dans « Vie privée » du README.
- Pas de secret dans le code : le dépôt est public.
- LTO seulement avec le compilateur Microsoft (CI). En local, chaîne `x86_64-pc-windows-gnullvm` et llvm-mingw.

## Variables d'essai

Toutes facultatives, lues seulement pour les essais : `AYBAR_DIR` (dossier des réglages), `AYBAR_ZONES` (fichier où noter
les zones cliquables), `AYBAR_ICLOUD` (faux serveur iCloud), `AYBAR_TRANSPORTS` (faux horaires), `AYBAR_METEO` (fausse météo), `AYBAR_RECUS` (faux dossier de téléchargements), `AYBAR_MAJ` (fausse mise à jour, sur `127.0.0.1`),
`AYBAR_IDS` (numéros des apps « discord,twitch »), `AYBAR_TWITCH` et `AYBAR_SERIES` (faux Twitch, faux TVmaze, sur `127.0.0.1`), `AYBAR_OBS` (faux dossier d'OBS), `AYBAR_DISCORD` (faux échange de jetons),
`AYBAR_PARTIE` et `AYBAR_SEUL` (secondes avant le résumé d'une partie, et avant le rangement tout seul).

## Publier une version

1. Même version dans `Cargo.toml` et `Cargo.lock`, et une entrée en tête de `docs/NOUVEAUTES.md` : ce que voit l'utilisateur.
2. `tools/verifier.ps1`, puis un commit : `<ce qui change> ; version X.Y.Z`. Push sur `main`.
3. `git tag vX.Y.Z`, puis `git push origin vX.Y.Z`. La CI publie `AyBar-2.exe` si les deux essais réels sont verts.
   Les AyBar 2 installés se mettent alors à jour seuls : ne pose un tag que si Ayman veut publier.
4. Vérifie la CI et la publication, puis mets `CURRENT.md` à jour.
