# Travailler sur AyBar 2

- Réponds à Ayman en français, court et clair. Interface en français, tutoiement, pas d'émoji.
- **Rien ne s'ouvre sur son PC.** Vérifie avec `--captures` (PNG) et `--lire` ; les clics réels se testent sur GitHub (`tests/reel.py`).
- AyBar 1 (`../AyBar`) reste sa vraie barre. Ne touche ni à son code ni à `%APPDATA%\AyBar`.
- Smooth (GPL) : idées seulement, jamais de code.

## Organisation

| Dossier | Rôle |
|---|---|
| `src/core/` | logique pure, testée : réglages, calculs, phrases, dates, priorités |
| `src/sys/` | appels à Windows, sans rien savoir de l'interface ; `worker.rs` : fils de fond |
| `src/ui/` | `theme.rs` (jetons de la DA), `canvas.rs` (dessin), `mod.rs` (composants) |
| `src/bar.rs`, `src/panels/` | la barre et les panneaux : lisent `App`, renvoient des `Act` |
| `src/control.rs` | exécute les `Act`, reçoit événements et messages |
| `src/win.rs` | fenêtres et boucle principale |

## Règles

- Couleurs, marges et rayons viennent de `theme.rs`. Un panneau n'invente ni composant ni taille.
- Rien de lent dans le fil de l'interface : disque, réseau, son et icônes passent par `worker.rs`.
- Une valeur qui change chaque seconde n'est pas animée : la barre se redessinerait sans arrêt.
- Une fonction, un seul endroit (`docs/WIDGETS.md`).
- Les captures sont à 100 %, comme son écran (`--net` : 150 %). C'est à 100 % que le crénelage se voit : agrandis-les pour juger une icône.
- Icônes : Phosphor, coins arrondis par `tools/arrondi.py`.
- Avant un commit : `cargo clippy --release -- -D warnings`, `cargo test`, puis regarder les captures.
- LTO seulement avec le compilateur Microsoft (CI). En local, chaîne `x86_64-pc-windows-gnullvm` et llvm-mingw.
