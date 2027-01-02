# De 52 widgets à 22 tuiles

Règle : **une fonction n'existe qu'à un endroit.** Une tuile montre l'essentiel, son panneau a le reste.

| Tuile | Remplace dans AyBar 1 |
|---|---|
| **Démarrer** | Démarrer, Recherche, Everything, Calculatrice, questions à l'IA de Google, Corbeille, bouton Réglages, alimentation |
| **Apps** | Apps, dossiers, aperçus |
| **Musique** | Musique, playlists Spotify |
| **Minuteur** | Minuteur, Chronomètre, Focus, Réveils (aube sur les LED de Lueur, arrêt en deux temps, sortie de veille) |
| **Tâches** | Tâches, Notes rapides (une tâche sans date), rappels |
| **Limites d'IA** | Claude : plusieurs comptes, trois tailles (la grande : session et semaine en barres), écart à un rythme régulier, petit chat, relance de la session |
| **Ressources** | Processeur, Mémoire, Carte graphique, Disques, Apps gourmandes, Boost |
| **Presse-papiers** | Presse-papiers, Extraits |
| **Temps d'écran** | Temps d'écran |
| **Son** | Son, mélangeur des apps, sortie, Micro. Molette : volume ; clic du milieu : couper |
| **Réglages rapides** | Système, Icônes cachées, Réseau (et test de débit), Batterie, Thème, Notifications, Rester éveillé, Capture d'écran, Bluetooth, AirPods, Luminosité, Mode cinéma, Affichage (Win+P), Langue du clavier |
| **Horloge** | Horloge, Agenda (sur ce PC, iCloud avec les anniversaires des contacts, liens .ics), Météo |
| **Foot** | Foot, scores cachés si tu veux |
| **Twitch** | Nouveau : chaînes suivies en direct, cloche pour être prévenu au début |
| **Clips OBS** | Nouveau : sauver un clip, savoir s'ils tournent |
| **Séries et animes** | Nouveau : prochain épisode, alerte à la sortie |
| **Raccourcis** | Raccourcis (deck) ; clic droit : le poser sur la barre |
| **Notes** | Pense-bête (s'ouvre d'abord : on écrit, c'est gardé), puis Notes : chaque note est un fichier .md du dossier choisi, chaque dessin un .png du leur |
| **Discord** | Discord (vocal ; les messages non lus restent sur l'icône de l'app) |
| **Lueur** | Lueur. Panneau simple (couleur, luminosité, appareils) quand AyBar l'a installé ; proposé une seule fois à qui a du matériel à LED (`src/sys/glow.rs`) |
| **Ménage** | Les scripts « Ranger » et « Ménage » d'Ayman. Aussi ouvert depuis Ressources, et en raccourci (AyBar : `menage` pour tout faire, `ranger`, `nettoyer`) |
| **Bureau** | Afficher le bureau |

Touche Windows (quand AyBar remplace la barre) : seule, ou avec S ou Q, elle ouvre Démarrer ; avec 1 à 9, la case de ce rang ; avec B, Réglages rapides ; avec P, l'affichage ; avec Alt+D, l'horloge. Pendant un jeu ou un film en plein écran, AyBar n'écoute plus le clavier : ces raccourcis redeviennent ceux de Windows.

Affichage (Win+P, ou Réglages rapides → Écrans) : étendre, dupliquer, un seul écran, par `SetDisplayConfig` (`src/sys/display.rs`), sans `DisplaySwitch.exe`. Win+P plusieurs fois puis Win relâchée choisit sans la souris ; 1 à 9 aussi. Un écran éteint choisi seul, ou un nouveau nombre d'images par seconde, demande une confirmation : sans réponse en 15 secondes, l'affichage d'avant revient.

Vue des tâches et Gestionnaire des tâches : clic droit sur la barre. Espace et Séparateur : la barre groupe seule ses tuiles.

Chaque écran peut avoir sa propre barre (Réglages → Tuiles). Celles d'AyBar 1 sont reprises.

Glisser dans un dossier ouvert (`aim` dans `src/control/folder.rs`) : le milieu d'une case range (dans le sous-dossier, ou un nouveau dossier avec l'app), ses bords écartent les autres après un quart de seconde (`PUSH`). Lâcher suit toujours la souris, sans attendre.

Supprimer une app, un dossier, une tâche, un réveil, un calendrier, une équipe ou un raccourci : la tuile Tâches propose d'annuler pendant 8 secondes. Elle montre aussi les avis et l'événement qui approche ; la tuile Minuteur montre ce qui sonne.

Clic droit sur une app : fenêtre privée (navigateurs), fichiers récents, renommer. Ctrl+clic : fenêtre suivante. Maj+clic : nouvelle fenêtre.

Réglages → Comportement : installer AyBar, mises à jour, sauvegarde (réglages, tâches, réveils et agenda de ce PC ; jamais un mot de passe).

## Une tuile montre son état

L'ampoule de Lueur prend les couleurs des LED, le pense-bête devient jaune quand quelque chose y est écrit, la musique prend la couleur de la pochette, l'anneau des tâches se remplit avec ce qui est fait aujourd'hui, celui du minuteur se vide, l'icône météo est coloriée.

## Pas repris, faute d'usage

**ChatGPT (Codex) et Cursor** dans Limites d'IA : aucun des deux n'est installé sur le PC d'Ayman.

## Retiré exprès

- **8 styles sur 9.** Un seul style, la DA « Ay », en clair, sombre ou auto. L'accent se choisit : corail, framboise, menthe ou fond d'écran.
- **Les doublons** : Everything (dans Recherche), Calculatrice (dans Recherche), les tuiles Micro et Réseau séparées.
- **Quotas de Gemini CLI** : Google y refuse les comptes personnels depuis juin 2026. La barre « Demander à Google IA » est reprise dans Démarrer.
- **WhatsApp** : son app s'épingle comme les autres et montre sa pastille. AyBar 2 n'a pas de moteur web pour l'afficher lui-même.
- **Modes Dev et Jeu** : remplacés par « Performances élevées », dans Ressources.
- **Temps d'écran : catégories et limites** : jamais réglées.
- **Bouger, Horloges du monde** : un minuteur ou une recherche suffit.

## Barre toute prête

Au premier lancement sans AyBar 1, et par Réglages → Tuiles → « Refaire ma barre » (annulable) :

- **Apps** (`src/core/setup.rs`) : Explorateur, épingles de la barre de Windows, une ou deux discussions, puis un dossier par thème : Médias (avec le navigateur par défaut), Utilitaires (six apps au plus, sans Bloc-notes ni Gestionnaire des tâches), IA et code, Documents, Création, Jeux. Sans app de musique ou de vidéo, le navigateur reste seul. À partir de trois discussions, elles vont dans un dossier Réseaux (demande d'Ayman du 31/12/2026 : des dossiers génériques, comme les siens, sans son dossier personnel).
- **Tuiles** : celles d'Ayman (29/12/2026), une liste par écran et une pour le relais ; un seul écran les réunit. L'accueil propose les quatre barres de base (`BASES` dans `src/core/profile.rs`, faites à partir des profils d'Ayman du 31/12/2026), puis « Ajoute ou retire » : chaque choix montre ou retire ses tuiles (`group` et `want`), rangées à la même place. Une barre de base ne pose ni Discord, ni Claude, ni Lueur si le PC ne les a pas (`pc` dans `src/app.rs`). La revoir plus tard remplace la barre, avec « Annuler ».
- Une app fournie avec Windows n'a jamais sa place à elle seule.
- **Ce qui est lu** (`src/sys/setup.rs`) : menu Démarrer, bureau, épingles de Windows, jeux Steam et Epic installés. Les jeux que Windows a reconnus servent seulement à classer une app déjà visible, jamais à en montrer une autre.
- **Fenêtre agrandie** : chaque écran garde sa barre, étirée. Seules les barres allégées d'avant l'alpha.17 passent à celle du principal.

## Ménage

`src/core/tidy.rs` (règles), `src/sys/tidy.rs` (disque), `src/control/tidy.rs`, `src/panels/tidy.rs`.

- **Ranger** déplace, ne supprime et ne remplace jamais. Chaque déplacement est noté dans `rangement.jsonl` avant d'être fait ; « Remettre » défait le dernier rangement.
- **Laissés sur place** : dossiers du bureau, raccourcis, fichiers cachés, liens, fichiers du nuage, téléchargements en cours, ce qui a moins de cinq minutes, ce qui est ouvert, et tout ce que visent la barre, un raccourci ou un programme lancé. Les dossiers téléchargés ne bougent que si on le demande.
- **Nettoyer** suit une liste fermée, dans les données d'apps du compte seulement, sans suivre un lien. Temporaires et rapports : ce qui dort depuis deux jours, dossier entier ou rien. Caches : app fermée. Jamais les données des sites, l'historique ni les mots de passe. La corbeille se coche à chaque fois.

- **Ranger et nettoyer** : ranger, puis nettoyer. Depuis un raccourci ou le clic droit, la corbeille n'est jamais vidée.
- **Tout seul** (`tidy_auto`, éteint d'office) : une fois par semaine, après un quart d'heure sans souris ni clavier, hors jeu. Ranger seulement, jamais nettoyer. Le résultat s'affiche au retour.
- **Grand rangement** (`src/core/sort.rs`, `src/sys/sort.rs`, `src/panels/sort.rs`) : un plan à changer, puis à appliquer. Sans IA et sans rien envoyer, par choix : seuls les noms comptent, aucun fichier n'est ouvert pour décider. Un fichier va vers le dossier dont le nom ou les fichiers lui ressemblent, sinon vers un thème (`THEMES`), sinon vers son année. Dans le doute, il reste en place. Jeux, programmes, code et nuage sont passés. Même journal que Ranger.
- **Gros fichiers oubliés** (`src/sys/big.rs`) : 100 Mo ou plus, rien de modifié depuis 90 jours, dans les dossiers du compte. La date d'ouverture ne compte pas : un antivirus les ouvre tous. Les dossiers de code et du nuage sont passés : effacer une photo d'iCloud ici l'effacerait aussi du téléphone. Corbeille en deux clics, un fichier à la fois.

## Texte à l'écran

`src/sys/ocr.rs` : un voile sur un fil à part, puis la lecture de Windows, sur ce PC. En raccourci : AyBar, `texte`.

## Barre partagée

`src/core/share.rs` : allure, tuiles, tailles, dossiers et noms des apps. Jamais de chemin, compte, lien, tâche ni raccourci (un raccourci peut lancer une commande). À la reprise, chaque app est cherchée par son nom ; une app absente est passée. « Annuler » rend tous les réglages d'avant.

## Étagère

Un fichier lâché sur la barre, ailleurs que sur une app, y reste (`shelf`). La tuile n'existe que s'il y a quelque chose. En sortir donne une copie ou un lien, jamais l'original. Une image tirée d'une page web n'est pas un fichier : elle n'est pas prise.

- **Téléchargements** (`src/sys/got.rs`) : Windows prévient quand le dossier change. Un fichier fini montre la tuile trois minutes et reste une heure dans le panneau, en mémoire seulement. Se coupe dans le panneau.
- **Papiers** (`src/sys/paper.rs`) : photos et PDF en un seul PDF, dans l'ordre de l'étagère (clic droit : monter), ou allégés. Seules les images d'un PDF sont recompressées, le texte reste du texte. Fait dans un processus à part (`--papiers`) : un PDF abîmé ne ferme pas la barre. Le résultat va à côté de l'original, qui n'est jamais touché, et prend sa place sur l'étagère. Un PDF qui ne se rouvre pas n'est pas gardé ; moins de 10 % gagnés, la copie est jetée.

## Pourquoi ça rame ?

Dans Ressources. `src/core/lag.rs` (les causes), `src/sys/lag.rs` (trois secondes de mesure). Revenir au bureau change tout ce qu'on mesure : pendant un jeu, une mesure par minute est gardée, et c'est elle qui répond si la partie a moins de dix minutes. Une cause doit revenir dans un tiers des mesures. La box répond mal : c'est chez soi ; elle répond bien : c'est derrière. Une cause trouvée pendant la partie est dite dans le résumé d'après.

## Batteries

`src/sys/power.rs`, toutes les cinq minutes, montrées dans Bluetooth. Appareils Bluetooth : le pourcentage que Windows connaît. Manette Xbox avec son adaptateur : quatre paliers. Manette PlayStation : seulement si Windows donne sa batterie, souvent non. Faible en plein jeu : un son bref, l'annonce attend le retour de la barre.

## Profils de barre

`src/core/profile.rs`, `src/control/profile.rs`, `src/panels/profile.rs`. Un profil garde toute la barre : tuiles, tailles, jauges et raccourcis, sur chaque écran. La barre portée vit dans les réglages comme avant (`tiles`, `bars`, `small`…) ; en changer range celle-ci dans son profil et sort l'autre. Tout réglage fait pendant un profil lui reste donc, sans bouton « Enregistrer ». « Habituel » est la barre d'avant : elle ne se supprime pas.

- **Options** : notifications de Windows coupées, « Rien pour me distraire » (pastille Discord, lives, séries, vocal), Focus lancé à l'arrivée, apps et dossiers cachés. Une app cachée mais ouverte reste visible.
- **Changer** : clic droit sur la barre, réglages des tuiles, Démarrer (« étude »), Ctrl+Alt+Maj+P, ou un espace qui l'emporte avec lui et rend la barre d'avant en partant.
- **Sur Démarrer** : l'icône et la couleur du profil remplacent le logo. « Habituel » garde le logo.
- **Modèles** : quatre barres de base (`BASES`, logo et couleur d'accent), et huit pour un moment (`MODELS`) ; douze profils au plus. Une tuile en très grand vient de `GRAND` (limites d'IA, minuteur).

## Espaces

Un raccourci avec des apps (`wins`) et une ambiance (`mood`) au lieu d'étapes. Code : `src/control/space.rs`, `src/panels/space.rs`.

- **Apps** : déjà ouverte, remise en place ; fermée, lancée puis placée, ou réduite (`low`). Une app à réduire qui tourne déjà sans fenêtre est laissée tranquille. « L'une après l'autre » (`chain`) attend la fenêtre d'avant (25 s au plus), et l'accord demandé par Windows (3 min au plus). AyBar ne peut pas répondre à cette demande à la place de la personne.
- **Ambiance** : autres écrans, Lueur, panneaux épinglés, notifications. L'état d'avant est gardé dans `live` ; un second clic, la fermeture d'AyBar ou un arrêt brutal le rendent. Les apps restent ouvertes.
- **Modèles** (`MODELS` dans `src/core/deck.rs`) : six espaces tout prêts, remplis avec les apps installées sur ce PC. Une app absente est passée ; tout se change ensuite.
- Programme dans un dossier à son numéro de version (EA, Discord) : `heal` retrouve le plus récent.

## Après une partie

Jeu reconnu, plein écran de dix minutes au moins : un résumé s'ouvre sans prendre le clavier et part après 14 secondes. Rien à dire : rien ne s'ouvre. Réglage dans Alléger ce PC.

## Le matin

Une fois par jour, entre 5 h et 14 h, quand quelqu'un est devant le PC : rendez-vous, tâches dues et matchs du jour. Rien de prévu : rien ne s'ouvre. Code : `morning` dans `src/control/tidy.rs`.

## Twitch

`src/core/twitch.rs`, `src/sys/twitch.rs`, `src/control/twitch.rs`, `src/panels/twitch.rs`. Connexion par code (« device code »), client public : aucun code secret dans AyBar. Seule autorisation demandée : `user:read:follows`. Relu chaque minute, seulement si la tuile est sur une barre visible. L'alerte ne concerne que les chaînes à cloche. `twitch_top` : les chaînes choisies (étoile), montrées même hors ligne grâce à la liste des abonnements (`channels/followed`, relue toutes les six heures). Leur ordre compte : la première en direct est celle de la tuile. Les autres chaînes n'y apparaissent jamais, ni pastille ni alerte.

## Transports

`src/core/transit.rs`, `src/sys/transit.rs`, `src/control/transit.rs`, `src/panels/transit.rs`. Horaires de Transitous (`api.transitous.org`), sans compte ni clé : une grande partie de l'Europe, le direct quand le réseau le publie. Service bénévole : s'annoncer dans `User-Agent`, laisser le lien vers ses sources, demander peu (une fois par minute ; toutes les 4 min si le prochain est loin ; 10 min en jeu ou personne devant le PC). Quatre lignes au plus, chacune dans un sens ; la première est celle de la barre. Temps à pied : la barre dit quand partir, et passe au suivant quand un train est manqué. Un arrêt dit où habite la personne : panneau perso, caché pendant un direct, jamais dans une barre partagée.

Trajet habituel (l'horloge d'une ligne) : heure de départ et jours. Dans les trois quarts d'heure d'avant, le train visé est surveillé, même sans la tuile ; AyBar ne parle que s'il est supprimé ou en retard de cinq minutes ou plus.

## Sans Internet

Windows dit « connecté sans Internet » : AyBar vérifie lui-même (`check` dans `src/sys/net.rs`), puis dit où ça coince. Le site répond : Windows se trompe, rien n'est affiché. `1.1.1.1` répond : le DNS. La box répond : l'opérateur. Rien ne répond : la box ou le Wi-Fi. Wi-Fi public : bouton vers sa page de connexion. Retour annoncé après une coupure de 20 s ou plus.

## Clips OBS

`src/core/obs.rs`, `src/sys/obs.rs`, `src/control/play.rs`. Rien à activer dans OBS : son journal dit si le tampon de relecture tourne et confirme chaque clip ; le raccourci est lu dans son profil, puis pressé 120 ms. Lu toutes les dix secondes, seulement si la tuile est dans une barre. Journal terminé mais programme encore là : OBS est bloqué. Il n'est arrêté que dans ce cas, et seulement quand on clique sur « Relancer ».

## Réglages par jeu, heure d'arrêt

Un jeu reconnu en plein écran s'ajoute à `games`. `rules_on` met ses réglages, `rules_off` les rend ; l'état d'avant est dans `before`, donc rendu même après un arrêt brutal. `stop_at` : le rappel attend la fin du plein écran.

## Ça bug ?

`report` dans `src/control/play.rs`, nettoyé par `src/core/report.rs` : dossier et nom de la personne, adresses mail et lignes qui parlent de ses fichiers sont retirés. Copié dans le presse-papiers, jamais envoyé.

## Une idée ?

`idea` dans `src/panels/play.rs`. Clic droit sur la barre, Réglages (Comportement) ou « proposer » dans Démarrer. Le texte est copié avec la version, jamais envoyé : AyBar n'a pas de serveur, et une adresse d'envoi dans un dépôt public serait vite inondée. Le brouillon reste jusqu'à la fermeture d'AyBar.

## Météo

`src/core/weather.rs`, `src/sys/weather.rs`, `src/panels/weather.rs`. Open-Meteo, relue toutes les 20 min. Dans l'agenda, un aperçu de six heures ; un clic ouvre le détail : quand la pluie arrive ou s'arrête, 24 heures, vent, pluie, UV, soleil et sept jours. Un clic sur un jour montre ses heures. Une colonne couvre trois heures et montre le pire des trois. « Me prévenir quand la pluie arrive » : prévision par quart d'heure, dans l'heure, une fois toutes les trois heures au plus.

## Jours à compter

Option d'un événement de l'agenda (`counts`). Le plus proche se montre dans l'horloge, « J-12 ». Un événement déplacé garde son compte ; passé, il s'efface.

## Panneaux épinglés

`src/control/stick.rs`. Un seul panneau est « ouvert » (`pop`) : celui qui a le clavier. Un panneau épinglé qu'on quitte passe dans `parked` : toujours dessiné, il redevient `pop` au premier clic. Peut être épinglé tout panneau d'une tuile, sauf Démarrer (`sticks` dans `src/app.rs`). Tuile et place sont gardées dans `stuck`. Épinglé, un panneau reste même par-dessus un plein écran.

## Séries et animes

`src/core/series.rs`, `src/sys/series.rs`, `src/control/evening.rs`, `src/panels/evening.rs`. Dates, épisodes et affiches : TVmaze, sans compte, relus toutes les six heures. AniList, sans compte aussi, sert seulement quand TVmaze ne trouve rien (titres français des animes) et pour les animes du moment d'une liste vide. Un épisode compte comme sorti dès que son heure passe. À la première lecture, ce qui est déjà sorti n'est pas annoncé. `seen` : dernier épisode vu ; le reste se compte dans `progress`. Au bout d'une semaine, un épisode n'est plus une nouveauté : il reste « à voir » dans le panneau, plus dans la barre.

## Molette

Tourner règle le curseur sous la souris, ou celui de sa ligne si rien ne défile (`wheel` et `notch` dans `src/control.rs`) : 2 % par cran. Une liste qu'on vient de faire défiler garde la molette un instant : aucun volume ne change au passage. Tuile Discord : volume de Discord. Vocal en tout petit : volume de la personne sous la souris.

## Clic molette

| Où | Effet |
| --- | --- |
| Son | coupe tout |
| Musique | coupe ce qui joue |
| Discord | « Rien que Discord » |
| App de la barre | nouvelle fenêtre |
| Aperçu d'une fenêtre | la ferme |
| Icône cachée | transmis à l'app |
| App, lien ou fichier dans un panneau | ouvre sans fermer (`open_more` dans `src/control/stick.rs`) ; fermé quand la souris le quitte |

## Qui t'écrit

Deux sources. **Qui a écrit** (`senders` dans `src/sys/badge.rs`) : quand la pastille change, AyBar lit par l'accessibilité de Windows la liste des messages privés non lus dans la fenêtre de Discord (`guild-list-unread-dms`), et les mentions des serveurs. Marche en « Ne pas déranger » et sans compte relié ; donne le nom et le nombre, pas le texte. Rien n'est écrit ni envoyé. Un dossier fermé porte le nom de ses serveurs (« A, B, ..., dossier ») sans dire lequel te mentionne : AyBar montre le dossier entier. Dossier ouvert : seuls ses serveurs comptent. Si Discord change sa page, on retombe sur le simple nombre.

**La photo** : Discord ne donne pas l'adresse des photos par l'accessibilité. Elle est donc relue dans l'image de sa fenêtre (`faces` dans `src/sys/badge.rs`), même derrière une autre. Fenêtre réduite : pas d'image, l'initiale reste, ou la photo déjà connue du vocal. Recouverte, la fenêtre peut garder une image ancienne : sans la pastille rouge à sa place, ou si la photo est déjà celle d'un autre, elle est refusée. En mémoire seulement.

**Le texte** : événement `NOTIFICATION_CREATE` de Discord (le serveur est demandé ensuite avec `GET_CHANNEL` et `GET_GUILD`, une fois par salon), avec l'autorisation `rpc.notifications.read`, demandée à part (`Notes`) : un refus laisse le vocal tel quel. En « Ne pas déranger », ou notifications de bureau coupées dans Discord, il n'envoie rien. Discord ne donne que ce qui arrive pendant qu'AyBar tourne, et ne permet pas de répondre par cette voie. Quarante messages au plus, en mémoire seulement, vidés dès que Discord passe devant. Jamais dans le journal ni dans le rapport « Ça bug ».

## Amis en vocal

Le dernier salon d'un serveur où on est entré est retenu (`room`). Hors vocal, `GET_CHANNEL` le relit toutes les dix secondes (`there` dans `src/sys/discord.rs`). Une annonce par rassemblement, jamais en quittant soi-même le salon (`gather`). Un appel privé n'est pas retenu.

## Mode soirée

Écrans : les voiles du mode cinéma. Notifications : « Ne pas déranger » de Windows, par une interface non documentée (`src/sys/quiet.rs`) ; un refus est noté dans le journal. Volume et notifications d'avant sont gardés dans les réglages, donc rendus même après un arrêt brutal.

## Bilan de la semaine

`week` dans `src/core/usage.rs`. L'image est dessinée par la même fonction que le panneau (`card`) et copiée dans le presse-papiers. Rien n'est envoyé. Proposé dans le premier résumé du matin de la semaine.

## Pendant un direct

Option « Cacher mes infos perso en direct », désactivée de base. Quand un logiciel de direct tourne (`streams` dans `src/core/light.rs`) :

- la barre reste à l'image, sans texte perso : tâches en icône, salon Discord sans nom, comptes Claude sans nom, annonces et rendez-vous neutres ;
- les bulles et les panneaux perso sont retirés de toute capture (`WDA_EXCLUDEFROMCAPTURE`), mais restent à l'écran ;
- un panneau est perso tant qu'il n'est pas dans `open_to_all` (`src/control/twitch.rs`).

## Ce qui ne doit pas se perdre

- Réglages, tâches, réveils, agenda, pense-bête et temps d'écran sont copiés chaque jour dans `copies`, sept jours gardés. Un fichier illisible est mis de côté, puis repris de la dernière copie (`recover` dans `src/core/config.rs`).
- Une mise à jour garde l'ancienne version jusqu'à deux minutes de marche. Deux arrêts brutaux avant : l'ancienne revient et la ratée n'est plus reprise (`begin` dans `src/sys/install.rs`).

## Alléger ce PC

Ouvert depuis Ressources (`src/panels/lighten.rs`, `src/core/light.rs`, `src/sys/light.rs`). Rien n'est supprimé, tout se rend d'un clic.

- **Démarrage** : couper écrit la même valeur que le Gestionnaire des tâches (`StartupApproved`, ou l'état de la tâche pour une app du Store). Ce qui est installé pour tout le PC s'ouvre dans les Paramètres de Windows.
- **Jamais proposé** : sécurité, pilotes, anti-triche, programmes de Windows (`KEEP`). Services et tâches planifiées ne sont ni lus ni changés.
- **Jeu en plein écran** : plan « Performances élevées » sauf sur batterie, et mode économe de Windows pour une liste fermée d'apps de fond (`ECO`). Rendu à la fin du jeu ou en quittant AyBar.
- **Gain affiché** : mémoire des apps coupées depuis le lancement d'AyBar, qui tournent encore. Aucune estimation.

## Everything

La recherche de fichiers passe par Everything (`src/sys/files.rs`). `src/sys/everything.rs` l'installe s'il manque : installeur officiel de voidtools.com, signature vérifiée, une seule demande de Windows, jamais refaite toute seule après un refus. Une fois par minute, AyBar le relance s'il est fermé ; sans son service, une seule fois par lancement d'AyBar, car Windows redemande l'accord. Réglage : Comportement → « Chercher dans mes fichiers ».

## Icône seule

Clic droit sur une tuile, ou Réglages → Tuiles. Le choix est propre à chaque barre (`small`, `SIZED` dans `src/core/config.rs`) et repris d'AyBar 1 (`iconWidgets`). Un message en cours s'affiche quand même en entier. Sans ce choix, une tuile se réduit seulement quand la place manque.

## Discord

Panneau et réglages : `src/panels/discord.rs`, `src/control/discord.rs`. Avec l'app Discord d'AyBar (`src/core/ids.rs`), relier prend un clic, sans code secret (PKCE) ; Discord limite cet accès aux 50 testeurs invités. Le nombre de messages est lu sur la pastille que Discord pose sur la barre de Windows (`src/sys/badge.rs`, comparée à ses propres images), donc seulement quand AyBar remplace cette barre. « Rien que Discord » rend le son en quittant AyBar, ou à son lancement après un arrêt brutal. Non repris d'AyBar 1 : deviner un appel au son continu, quand le vocal n'est pas relié.

## Jauges de Ressources

`gauges` dans `src/core/config.rs`, une liste par barre : `cpu`, `ram`, `gpu` ou un disque (« C: »). Les chiffres s'effacent les premiers quand la barre est pleine, les anneaux restent. La carte graphique n'est mesurée que si une barre ou le panneau la montre (toutes les deux secondes).

## Trois blocs

La liste des tuiles d'une barre contient deux séparateurs (`CUT`) : gauche, milieu, droite. Sans séparateur, chaque tuile va dans son bloc habituel (`block_of` dans `src/core/config.rs`) ; le premier déplacement les écrit.

## Barre de relais

Quand une fenêtre remplit l'écran principal depuis trois secondes (`relaying`, `src/control/desk.rs`), les autres écrans montrent la barre `RELAY`, rangée dans `bars`, `small` et `gauges` à une position qu'aucun écran n'a. Tant qu'elle n'a pas été réglée : la barre de l'écran, plus les tuiles du principal qui y manquent. Un clic droit pendant le relais règle cette barre-là.

## Où s'ouvrent les apps

`src/core/places.rs`, `src/sys/places.rs`, `src/control/places.rs`, `src/panels/places.rs`. Remplace le script Fenetres d'Ayman, dont les règles se reprennent d'un clic. Une fenêtre n'est placée que si c'est la seule de son app, qu'elle est assez grande, et que son écran est branché. Deux passages, à 0,2 et 0,9 s : certaines apps se replacent juste après leur ouverture. Aucun sondage : Windows prévient des nouvelles fenêtres. Une app lancée en administrateur ne peut pas être déplacée.
