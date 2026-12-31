# AyBar 2

La barre des tâches d'Ayman, réécrite en natif (Rust). Un seul programme, sans moteur web.

> **Alpha.** Au premier lancement, elle prend la place de la barre de Windows, qui revient dès que tu quittes AyBar.
> Si AyBar 1 est là, elle se pose au-dessus et n'y touche pas. Ce choix se change à l'accueil, ou dans Réglages → Comportement.
> AyBar 1 et ses réglages ne sont jamais modifiés : AyBar 2 les lit une fois pour reprendre tes apps et tes dossiers.

## Ce qu'elle fait

- **Profils** : une barre par moment (étude, jeu, tous les jours), changée d'un clic.
- **Apps** : épingles, dossiers en couleur (23 couleurs et une teinte libre), aperçus des fenêtres, glisser pour ranger.
- **Démarrer et rechercher** au même endroit : apps, fichiers (Everything), calculs, conversions, « minuteur 10 », web.
- **Musique, Minuteur, Tâches** : trois tuiles qui s'utilisent sans rien ouvrir. « Dentiste demain 15h » crée la tâche et son rappel.
- **Pense-bête** : un clic, tu écris, c'est gardé.
- **Son** : le mélangeur des apps en un clic, le volume à la molette.
- **Réglages rapides** : son, micro, volume de chaque app, réseau, batterie, thème de Windows.
- **Ressources**, **limites d'IA** et petit chat (Claude), **presse-papiers**, **agenda et météo** (jours à compter, pluie qui arrive), **temps d'écran**.
- **« Pourquoi ça rame ? »** : la cause dite simplement, même mesurée pendant ta partie.
- **Étagère** : poser un fichier sur la barre, retrouver un téléchargement, réunir photos et PDF en un seul, les alléger.
- **Notes et dessins** : de simples fichiers `.md` et `.png` dans tes dossiers.
- **Écrans** (luminosité, mode cinéma), **vocal Discord**, **Twitch** (tes chaînes en direct), **séries et animes**, **transports** (prochains trains, métros et bus en direct), **foot**, **raccourcis**, **Lueur**.
- **Pendant un direct** (OBS ouvert), AyBar peut cacher tes infos perso : agenda, notes, tâches, messages. À activer dans Réglages → Apparence.

Le détail de ce qui a été fusionné ou retiré : [docs/WIDGETS.md](docs/WIDGETS.md).

## Installer

Le guide en deux pages : [docs/AyBar-2-guide.pdf](docs/AyBar-2-guide.pdf). Toutes les fonctions, page par page : [docs/AyBar-2-guide-complet.pdf](docs/AyBar-2-guide-complet.pdf). Plus de détails : [docs/INSTALLER.md](docs/INSTALLER.md).

1. Télécharge `AyBar-2.exe` depuis la [dernière version](https://github.com/aymanmechal/AyBar-2/releases).
2. Lance-le. Pour le garder : Réglages → Comportement → installer AyBar. Il se met ensuite à jour tout seul.
3. Pour l'arrêter : clic droit sur la barre, puis « Quitter AyBar ».

## Développer

```powershell
cargo test                                  # logique, sans fenêtre
cargo run --release -- --captures captures  # chaque écran en PNG, sans fenêtre (--site : fond transparent, en double taille)
cargo run --release -- --lire lire.txt      # ce que lit chaque module sur ce PC
cargo run --release -- --essai              # lance la barre sans jamais toucher à celle de Windows
```

Tout vérifier d'un coup, sans fenêtre : `powershell -ExecutionPolicy Bypass -File tools/verifier.ps1`.
`tests/reel.py` et `tests/ecrans.py` prennent la souris : ils sont faits pour GitHub Actions.

Où on en est : [CURRENT.md](CURRENT.md). Règles du code et publication : [AGENTS.md](AGENTS.md).

## Vie privée

Pas de télémétrie. Connexions : `api.open-meteo.com` et `geocoding-api.open-meteo.com` (météo), `ipwho.is` (ville
approximative si tu n'en choisis pas), `site.api.espn.com`, `site.web.api.espn.com` et `a.espncdn.com` (foot, si tu suis une équipe), `caldav.icloud.com` et
`contacts.icloud.com` (anniversaires), tes liens .ics (si tu relies un calendrier), `discord.com` et `cdn.discordapp.com` (si tu
relies le vocal), `id.twitch.tv`, `api.twitch.tv` et `static-cdn.jtvnw.net` (chaînes en direct, si tu relies Twitch), `api.transitous.org` (arrêts que tu cherches et prochains passages des lignes que tu suis), `api.tvmaze.com` et `static.tvmaze.com` (dates et affiches des séries que tu suis), `graphql.anilist.co` (titres français des animes que tu cherches), Lueur sur ce PC (`127.0.0.1`), `api.anthropic.com` (limites Claude, avec la connexion de Claude Code ; quand elle expire et qu'AyBar 1 est fermé, elle est renouvelée par `platform.claude.com` ou `console.anthropic.com`, comme le fait Claude Code),
`api.github.com` (nouvelle version, toutes les 4 h, si AyBar est installé), `open.spotify.com` (nom d'une playlist que tu épingles),
`speed.cloudflare.com` (test de débit, quand tu le lances ; et, avec `1.1.1.1` et ta box, pour trouver la panne quand Windows dit « sans Internet », et mesurer le délai pour « Pourquoi ça rame ? » : au clic, et une fois par minute pendant un jeu), `www.msftconnecttest.com` (page de connexion d'un Wi-Fi public, si tu cliques), `www.voidtools.com` (installeur d'Everything, une fois, s'il manque), `github.com` (installeur de Lueur, seulement si tu cliques sur « Installer Lueur »), Google (quand tu y poses une question). « Mettre au clair » envoie la note ouverte à Claude, par Claude Code, seulement quand tu cliques.

Licence [MIT](LICENSE). Polices : Bricolage Grotesque et Instrument Sans (OFL), icônes Phosphor (MIT), PDF par lopdf (MIT). Horaires des transports : [Transitous](https://transitous.org/sources/) et ses sources, dont OpenStreetMap.
