"""Le guide complet, par thème : docs/AyBar-2-guide-complet.pdf. Le court, pour installer, est dans guide.py.
Avant : `aybar.exe --captures captures/complet --net`, et les deux séries d'images de guide.py.
Puis : uv run --no-project --with playwright python tools/guide_complet.py
S'arrête si une page déborde ou si une image manque."""
import re
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

R = Path(__file__).resolve().parent.parent
V = sys.argv[1] if len(sys.argv) > 1 else re.search(r'^version = "(.+)"', (R / 'Cargo.toml').read_text(encoding='utf8'), re.M)[1]
PAGE = 'https://github.com/aymanmechal/AyBar-2/releases'


def img(n):
    p = R / 'captures' / f"{n if '/' in n else 'complet/clair-' + n}.png"
    if not p.exists(): sys.exit(f'image absente : {p}')
    return p.as_uri()


def li(l): return '<ul>' + ''.join(f'<li>{x}</li>' for x in l) + '</ul>'
def vue(n, h=None): return f'<div class="coupe{" fin" if n in ("partie", "menu") else ""}"{f' style="max-height: {h}mm"' if h else ""}><img src="{img(n)}"></div>'
def fiche(titre, image, intro, points, h=None, note=''):
    """Capture à gauche, texte à droite."""
    return f'<div class="fiche"><div class="im">{vue(image, h)}</div><div><h2>{titre}</h2><p>{intro}</p>{li(points)}{f"<p class=astuce>{note}</p>" if note else ""}</div></div>'
def carte(titre, image, intro, points=(), h=None):
    """Capture en haut, texte dessous : deux ou trois par ligne."""
    return f'<div class="carte">{f"<div class=haut>{vue(image, h)}</div>" if image else ""}<h3>{titre}</h3><p>{intro}</p>{li(points) if points else ""}</div>'
def ligne(*c): return f'<div class="ligne n{len(c)}">{"".join(c)}</div>'
def table(tete, l): return '<table><tr>' + ''.join(f'<th>{x}</th>' for x in tete) + '</tr>' + ''.join('<tr>' + ''.join(f'<td>{x}</td>' for x in r) + '</tr>' for r in l) + '</table>'
def barre(n): return f'<div class="barre" style="background-image: url({img(n)})"></div>'
def t(s): return f'<kbd>{s}</kbd>'


# (chapitre, titre de la page, contenu)
PAGES = [
('Bien commencer', 'L\'essentiel en une page', f"""
<p class="intro">Si tu ne lis qu'une page, lis celle-ci. Chaque case de la barre s'appelle une <b>tuile</b>. Elle montre l'essentiel, et un clic ouvre son <b>panneau</b> avec le reste.</p>
{barre('barre-base-0')}
""" + table(['Le geste', 'Ce qu\'il fait'], [
    ('<b>Clic</b>', 'Ouvre l\'app, ou le panneau de la tuile.'),
    ('<b>Clic droit</b>', 'Sur une tuile ou une app : ses options. Sur un endroit vide de la barre : profils, réglages, « Ça bug ? », quitter.'),
    ('<b>Molette</b>', 'Sur Son : le volume du PC. Sur Discord : le volume de Discord. Dans un panneau : le curseur sous la souris.'),
    ('<b>Clic molette</b>', 'Sur Son : tout couper. Sur une app : nouvelle fenêtre.'),
    ('<b>Glisser</b>', 'Change une app de place, ou la range dans un dossier. Un fichier lâché sur la barre y reste (Étagère).'),
    (t('Windows'), 'Ouvre Démarrer. Écris tout de suite ce que tu cherches.'),
    (t('Échap'), 'Ferme le panneau ouvert.'),
]) + ligne(
    carte('Sans rien ouvrir', None, 'Coche ta tâche, mets la musique en pause ou coupe ton micro directement dans la barre.'),
    carte('Rien n\'est définitif', None, 'Tu supprimes une app, une tâche ou un réveil ? « Annuler » reste affiché 8 secondes dans la barre.'),
    carte('Tu veux arrêter', None, 'Clic droit sur la barre, « Quitter AyBar ». Ta barre Windows revient tout de suite.'))),

('Bien commencer', 'Installer et choisir ta barre', fiche('L\'accueil', 'neuf/clair-neuf-accueil', 'Il s\'ouvre au premier lancement. Tes apps sont déjà rangées par thème.', [
    '<b>Choisis ta barre</b> parmi quatre toutes prêtes. Un clic la pose, tu peux en essayer plusieurs.',
    '<b>Ajoute ou retire</b> ce qui te sert : jeux, Twitch, foot, transports…',
    '<b>Installer</b> : AyBar se lance avec Windows et se met à jour tout seul.',
], note='Pour le revoir : Réglages, Comportement, « Revoir l\'accueil ».') + table(['Barre', 'Pour qui'], [
    ('<b>Printemps</b>', 'Un peu de tout : foot, lives, séries, transports.'), ('<b>Été</b>', 'Foot, séries et lives.'), ('<b>Automne</b>', 'Lives et séries.'), ('<b>Hiver</b>', 'Lives et transports.')]) + ligne(
    carte('L\'écran bleu de Windows', None, 'AyBar n\'a pas de signature payante, donc Windows ne le connaît pas. « Informations complémentaires », puis « Exécuter quand même ».'),
    carte('La demande pour Everything', None, 'Environ une minute après, Windows demande ton accord. Everything sert à trouver tes fichiers tout de suite. Tu peux refuser.'))),

('Tes apps', 'Apps, dossiers et fenêtres', fiche('Les dossiers', 'dossier-modifie', 'Médias, Jeux, Utilitaires… AyBar en crée au départ, et tu en fais d\'autres.', [
    'Glisse une app <b>au milieu</b> d\'une autre : ça crée un dossier. Ça marche aussi dans un dossier ouvert.',
    'Glisse-la <b>au bord</b> d\'une autre : elle change juste de place.',
    'Le crayon change le nom et la couleur.',
]) + fiche('Le clic droit sur une app', 'menu', 'Tout ce qu\'on fait à une app est là.', [
    'L\'épingler, la ranger dans un dossier, la renommer.', 'Ouvrir une fenêtre privée (navigateurs) ou un fichier récent.', '« Toujours l\'ouvrir ici » retient sa place à l\'écran.', 'L\'ouvrir en administrateur, ou la fermer.',
]) + table(['Sur une app de la barre', ''], [
    ('Souris dessus', 'Aperçu de ses fenêtres. Clic molette sur un aperçu : le fermer.'), (t('Ctrl') + ' + clic', 'Fenêtre suivante de cette app.'), (t('Maj') + ' + clic', 'Nouvelle fenêtre. Pareil avec le clic molette.'), (t('Windows') + ' + ' + t('1') + ' à ' + t('9'), 'Ouvre l\'app de ce rang.')]) + fiche('Où s\'ouvrent les apps', 'places', 'Discord toujours à gauche, le navigateur toujours à droite.', [
    'Choisis une app, puis sa place sur le dessin de tes écrans.', '« Tout remettre en place » range toutes les fenêtres d\'un coup.', 'Clic droit sur la barre pour l\'ouvrir.'], h=52)),

('Tes apps', 'Démarrer et chercher', fiche('Démarrer', 'demarrer', 'Touche Windows, ou clic sur le logo. Tes apps sont là, et tu peux écrire sans cliquer nulle part.', [
    'Apps, fichiers, réglages, tâches et notes sont cherchés ensemble.', '<b>Entrée</b> ouvre le premier résultat.', 'En bas : réglages, corbeille, veille, redémarrer, éteindre.'], h=66) + table(['Écris', 'Tu obtiens'], [
    ('<i>chrome</i>', 'L\'app, puis tes fichiers qui portent ce nom.'), ('<i>80 + 20%</i>', '96. Entrée copie le résultat.'), ('<i>5 km en m</i>, <i>20 °C en °F</i>', 'La conversion.'), ('<i>minuteur 10</i>', 'Un minuteur de 10 minutes.'), ('<i>dentiste demain 15h</i>', 'Une tâche, avec son rappel.'), ('<i>étude</i>', 'Passe à ton profil Étude.'), ('<i>pourquoi le ciel est bleu ?</i>', 'La question est posée à l\'IA de Google, ou cherchée sur le web.'), ('<i>wifi, bluetooth, pastilles…</i>', 'Le réglage d\'AyBar qui correspond.')]) + ligne(
    carte('Tes fichiers, tout de suite', None, 'La recherche passe par Everything. Sans lui, tout le reste marche quand même. Réglage : Comportement, « Chercher dans mes fichiers ».'))),

('Ta journée', 'Agenda et météo', fiche('Agenda', 'agenda-jours', 'Un clic sur l\'heure. Le mois, ta journée, tes tâches et tes matchs sont au même endroit.', [
    'Ajoute en écrivant : « Yoga lundi 19h ».', 'Clic sur un événement : le répéter, choisir le rappel, le montrer dans la barre.', '<b>Compter les jours</b> : l\'horloge affiche « J-12 » avant un examen ou des vacances.', 'La roue dentée relie iCloud, Google ou Outlook.'], h=108, note='Les anniversaires de tes contacts iCloud s\'affichent aussi.') + fiche('Météo', 'meteo', 'Un clic sur la météo de l\'agenda donne le détail.', [
    'Quand la pluie arrive, et quand elle s\'arrête.', '24 heures, vent, UV, lever et coucher du soleil, sept jours.', 'Clic sur un jour : ses heures.', '<b>Me prévenir quand la pluie arrive</b> : une annonce dans l\'heure d\'avant.', 'Ta ville : Réglages, Comportement.'], h=108)),

('Ta journée', 'Tâches, minuteur et réveils', fiche('Tâches', 'taches', 'La prochaine tâche est dans la barre. Coche-la sans rien ouvrir.', [
    '« Appeler mamie dimanche 18h » comprend le jour et l\'heure, et te le rappelle.', '« ! » pour importante, « !! » pour urgente, ou le drapeau.', 'L\'anneau se remplit avec ce que tu as fait aujourd\'hui.', 'Clic droit : modifier, répéter, rappeler.']) + fiche('Minuteur et Focus', 'minuteur', 'Quatre onglets : minuteur, chrono, Focus et réveil.', [
    'Un bouton de durée, ou écris « 1h30 ».', '<b>Focus</b> : 25 minutes de travail, 5 de pause, et ça s\'enchaîne tout seul. Les durées se changent.', 'Chrono avec les tours.', 'Il se lance et se met en pause depuis la barre.'], h=66) + fiche('Réveils', 'reveil-modifier', 'Écris « réveil 7h en semaine ».', [
    'Une fois, chaque jour ou en semaine.', 'Le PC peut sortir de veille pour sonner. Éteint, il ne sonne pas.', '<b>Aube</b> : si tu as des LED avec Lueur, elles s\'allument doucement avant l\'heure.'], h=62)),

('Ta journée', 'Notes et copier-coller', fiche('Pense-bête et notes', 'pense-bete', 'Un clic, tu écris, c\'est gardé. Aucun bouton « Enregistrer ».', [
    'L\'icône devient jaune quand quelque chose y est écrit.', '« Garder en note » le transforme en vraie note.', '« Mettre au clair » demande à Claude de remettre ton texte en ordre (il faut Claude Code).', 'Tes notes sont de simples fichiers dans tes Documents.']) + ligne(
    carte('Dessins', 'dessin', 'Crayon, formes et couleurs. Gardés en image.', h=58), carte('Presse-papiers', 'copies', 'Tes dernières copies. Clic pour recopier, punaise pour garder.', h=58)) + ligne(
    carte('Copier un texte à l\'écran', None, f'Un texte dans une image ou une vidéo ? {t("Ctrl")} {t("Alt")} {t("Maj")} {t("T")}, entoure-le : il est copié. La lecture se fait sur ton PC.'),
    carte('Le résumé du matin', None, 'Une fois par jour : rendez-vous, tâches et matchs du jour. Rien de prévu, rien ne s\'ouvre. Réglage : Apparence.'))),

('Musique et son', 'Musique et volume', fiche('Musique', 'musique', 'Spotify, YouTube dans le navigateur… Ce qui joue s\'affiche dans la barre, avec la couleur de la pochette.', [
    'Pause et morceau suivant sans rien ouvrir.', 'Avance dans le morceau, lecture aléatoire, répéter.', 'Deux lecteurs ouverts ? Un onglet chacun.', '<b>Tes playlists</b> : copie un lien Spotify, puis « + » pour l\'épingler.', 'Clic molette sur la tuile : couper ce qui joue.']) + fiche('Son', 'son', 'Baisse le jeu sans baisser tes potes.', [
    'Un curseur pour chaque app, et le micro.', 'Change de casque ou d\'enceinte en un clic.', 'Molette sur la tuile : le volume. Clic molette : tout couper.', 'Batterie des AirPods, quand ils sont reliés.'], note='AirPods : pause automatique quand tu retires un écouteur, dans Bluetooth.')),

('Tes potes et tes lives', 'Discord', fiche('En vocal', 'discord', 'Qui est là, qui parle, et ton micro, sans passer par Discord.', [
    'Micro, casque et quitter le salon en un clic.', 'Un volume pour chaque personne.', '<b>Rien que Discord</b> coupe le son de tout le reste. Pareil avec un clic molette.', 'Hors vocal : qui est dans ton salon habituel, avec « Rejoindre » et une alerte quand ça se remplit.']) + fiche('Qui t\'écrit', 'discord-qui', 'Le nom de ceux qui attendent une réponse, même en « Ne pas déranger ».', [
    '<b>Lire les messages ici</b> : active-le pour voir le texte et le serveur. Pas en « Ne pas déranger ».', 'La réponse se fait dans Discord, un clic t\'y amène.', 'La roue dentée règle la forme et la couleur des pastilles.'], h=62) + ligne(
    carte('Le relier', None, '1. Demande à Ayman de t\'inviter (50 places). 2. Accepte l\'invitation. 3. Tuile Discord, « Relier », puis « Autoriser ».'),
    carte('En tout petit', 'vocal-mini-epingle', 'La flèche en haut du panneau garde le vocal à l\'écran, même par-dessus un jeu en fenêtre sans bord.'))),

('Tes potes et tes lives', 'Twitch et foot', fiche('Twitch', 'guide/twitch', 'Qui est en live, à quoi, et depuis quand.', [
    '<b>Étoile</b> : ta chaîne reste en haut, même hors ligne. Glisse pour changer l\'ordre.', '<b>Cloche</b> : une annonce quand elle démarre.', 'La première en direct est celle de la barre.', 'Clic : le live s\'ouvre dans ton navigateur.'], note='Le relier : tuile Twitch, « Relier Twitch », puis accepte sur la page. AyBar lit seulement les chaînes que tu suis.') + fiche('Foot', 'guide/foot', 'Le score en direct dans la barre, sans rien chercher.', [
    'Écris le nom d\'une équipe, puis Entrée. Tu peux en suivre plusieurs.', 'Rappel 15, 30 ou 60 minutes avant le match.', 'Derniers résultats, prochain match et classement.', '<b>Cacher les scores</b> : pour regarder plus tard sans te faire spoiler.'])),

('Tes potes et tes lives', 'Séries et transports', fiche('Séries et animes', 'guide/series', 'Prévenu le jour où ton épisode sort.', [
    'Écris un titre, puis Entrée. Pour les animes, le titre français marche aussi.', 'Où tu en es, et combien d\'épisodes il te reste.', 'Clic sur une série : l\'épisode où tu es, et son site.', 'La semaine en haut montre les sorties à venir.'], h=92) + fiche('Transports', 'transports-trajet', 'Ton prochain train, métro ou bus, en direct quand le réseau le donne.', [
    'Cherche ton arrêt, puis touche ta ligne dans ton sens. Quatre lignes au plus.', '<b>Temps à pied</b> : la barre te dit quand partir.', '<b>Trajet habituel</b> : ton heure et tes jours. AyBar te prévient si ton train est supprimé ou en retard.', 'Marche dans une grande partie de l\'Europe.'], h=92)),

('Jouer', 'Pendant tes parties', '<p class="intro">En plein écran, la barre se cache toute seule. Pour la revoir : souris en bas de l\'écran sans bouger, ou Alt+Tab.</p>' + fiche('Réglages par jeu', 'jeux', 'Lance un jeu une fois, il apparaît ici : Ressources, « Jeux ».', [
    'Un volume, une sortie audio et le vocal en tout petit, pour chaque jeu. Tout redevient comme avant à la fin.', '<b>J\'arrête de jouer</b> dans 1 h : le rappel attend la fin de ta partie.'], h=70) + ligne(
    carte('Après la partie', 'partie', 'Messages, score, tâches : ce que tu as raté, en trois lignes, après dix minutes de jeu au moins.'), carte('Clips OBS', 'clips', 'Sauve ce qui vient de se passer en un clic, et sois prévenu si les clips s\'arrêtent.', h=46)) + ligne(
    carte('Deux écrans', None, 'Le jeu prend l\'écran principal ? L\'autre récupère toutes tes tuiles, le temps de la partie.'), carte('Plus de puissance', None, 'Le PC passe en performances élevées et ralentit les apps de fond. Tout est rendu à la fin.'), carte('Anti-triche', None, 'LoL a été essayé avec AyBar ouvert. Pas encore Valorant : quitte AyBar avant d\'y jouer.'))),

('Ton PC', 'Quand ça rame', fiche('Pourquoi ça rame ?', 'rame', 'Dans Ressources. Trois secondes de mesure, puis la cause en clair, avec un bouton pour agir.', [
    'Mémoire pleine, app trop gourmande, connexion instable…', 'Il mesure aussi pendant ta partie : demande-lui juste après.', 'Rien d\'anormal ? Il te le dit aussi.']) + fiche('Ressources', 'ressources', 'Processeur, mémoire, carte graphique et disques.', [
    'Choisis les jauges à montrer dans la barre.', 'Les apps les plus gourmandes. Clic droit pour en fermer une.'], h=58) + fiche('Alléger ce PC', 'alleger', 'Trop d\'apps se lancent avec Windows ? Coupe-les ici.', [
    'Rien n\'est supprimé, tout se rallume d\'un clic.', 'Antivirus, pilotes et anti-triche ne sont jamais proposés.', 'Les effets de Windows se coupent aussi : utile sur un vieux PC.'], h=68)),

('Ton PC', 'Faire le ménage', fiche('Ménage', 'menage', 'Range et libère de la place. Dans Ressources, ou en tuile.', [
    '<b>Ranger</b> déplace les fichiers du bureau, des téléchargements et des captures. Rien n\'est supprimé, et « Remettre » annule.', '<b>Nettoyer</b> vide les fichiers temporaires et les caches. Jamais tes mots de passe ni ton historique.', '<b>Ranger tout seul</b> : une fois par semaine, quand tu n\'es pas là.'], h=72) + ligne(
    carte('Grand rangement', 'grand', 'Un plan pour trier tes fichiers par dossier. Rien ne bouge avant « Appliquer ».', h=44), carte('Gros fichiers oubliés', 'gros', 'Plus de 100 Mo, pas touchés depuis trois mois. Tu décides un par un.', h=44)) + fiche('Étagère', 'etagere-recu', 'Un fichier lâché sur la barre y reste, prêt à être glissé ailleurs.', [
    'Tes téléchargements y passent quand ils sont finis.', '<b>En un seul PDF</b> : réunit photos et PDF, pratique pour un dossier à rendre.', '<b>Alléger</b> : un PDF trop lourd pour un mail. L\'original n\'est pas touché.'], h=60)),

('Ton PC', 'Réglages rapides', fiche('Réglages rapides', 'systeme', 'Les réglages de Windows qu\'on cherche toujours.', [
    'Internet, Bluetooth, thème, langue du clavier, notifications.', '<b>Rester éveillé</b> : le PC ne se met pas en veille. Clic droit pour choisir une durée.', '<b>Capture</b> : une image, ou le texte à l\'écran.', 'Les icônes cachées près de l\'heure sont en bas.'], h=78) + ligne(
    carte('Réseau', 'reseau-box', 'Une panne ? AyBar dit si ça vient de ta box ou de ton opérateur. Test de débit inclus.', h=60), carte('Bluetooth', 'bluetooth-batteries', 'Relie ton casque en un clic. Batterie de la manette et de la souris, avec une alerte.', h=60), carte('Écrans', 'ecrans', 'Luminosité, images par seconde, et l\'autre écran noir pendant un film.', h=60)) + fiche('Affichage', 'affichage', 'Une télé ou un second écran ? '+t('Windows')+' '+t('P')+'.', [
    'Étendre, dupliquer, ou un seul écran.', 'Appuie plusieurs fois sur P, puis relâche : c\'est choisi.', 'Écran noir ? Attends 15 secondes, tout revient.'])),

('Ton PC', 'Soirée et temps d\'écran', fiche('Mode soirée', 'soiree', 'Un seul interrupteur quand tu lances un film. Il est dans Réglages rapides.', [
    'Les autres écrans s\'éteignent. Un clic en rallume un.', 'Notifications coupées, sauf tes réveils.', 'Le son au niveau que tu as choisi.', '« Finir la soirée » : tout redevient comme avant.']) + ligne(
    carte('Temps d\'écran', 'temps', 'Combien de temps aujourd\'hui, et sur quelles apps. Tout reste sur ton PC.'), carte('Bilan de la semaine', 'bilan', 'Ta semaine en une image, à copier et à envoyer si tu veux.'))),

('En plus', 'Claude et tes LED', '<p class="intro">Deux tuiles pour ceux qui ont ce qu\'il faut. Sinon, elles ne sont pas sur ta barre.</p>' + fiche('Limites d\'IA', 'ia', 'Tu utilises Claude ? Vois ce qu\'il te reste avant d\'être bloqué.', [
    'Session et semaine, et si tu vas trop vite.', 'Plusieurs comptes, avec celui à prendre maintenant.', 'Une alerte à 80 %.', '<b>Discuter</b> ouvre un petit chat dans la barre.', 'Il faut Claude Code sur ton PC.'], h=100) + fiche('Lueur', 'lueur-couleurs', 'La couleur de tes LED : clavier, souris, bande lumineuse.', [
    'AyBar te propose de l\'installer s\'il voit du matériel à LED.', 'Couleur, luminosité, et chaque appareil à part.', 'La tuile prend la couleur de tes LED.', 'Elles peuvent suivre ce qu\'il y a à l\'écran.'])),

('À ta façon', 'L\'allure et les tuiles', fiche('Apparence', 'reglages-0', 'Clic droit sur la barre, Réglages.', [
    'Clair, sombre, ou comme Windows.', 'Couleur : corail, framboise, menthe, ou celle de ton fond d\'écran.', 'Trois tailles, en bas ou en haut.', 'Effets réduits si ton PC est un peu vieux.'], h=60) + fiche('Tuiles', 'reglages-1', 'Choisis ce que tu vois, et dans quel ordre.', [
    'Glisse une ligne, ou utilise les flèches.', 'Trois blocs : à gauche, au milieu, à droite.', '<b>Une barre différente par écran</b>, plus une pour quand tu joues.', 'Clic droit sur une tuile : icône seule, ou en grand.', '« Refaire ma barre » repart de zéro. Ça s\'annule.'], h=72) + fiche('Comportement', 'reglages-2', 'Comment elle vit avec Windows.', [
    'Se lancer au démarrage, être sur tous les écrans.', 'Se cacher toute seule, ou prendre toute la largeur.', 'La touche Windows ouvre AyBar, ou garde le menu de Windows.', '<b>Partager ma barre</b> : donne la tienne à un pote, sans rien de perso dedans.'], h=66)),

('À ta façon', 'Profils et espaces', fiche('Profils', 'profils-modeles', 'Une barre par moment. Tu passes de l\'une à l\'autre en un clic.', [
    'Clic droit sur la barre, « Créer un profil de barre ».', 'Chaque profil a son nom, son icône et sa couleur.', 'Il peut couper les notifications, cacher des apps ou lancer un Focus.', 'Ce que tu règles pendant un profil lui reste.', 'Ta barre d\'avant est gardée sous le nom « Habituel ».'], h=88, note=f'{t("Ctrl")} {t("Alt")} {t("Maj")} {t("P")} : profil suivant.') + fiche('Espaces', 'espace-modeles', 'Un bouton qui ouvre plusieurs apps, à leur place, avec l\'ambiance qui va avec.', [
    'Pars d\'un modèle, ou de tes fenêtres ouvertes.', 'Règle l\'autre écran, tes LED, les panneaux à garder et les notifications.', 'Un second clic : l\'ambiance redevient comme avant. Tes apps restent ouvertes.', 'Ils sont dans la tuile Raccourcis.'], h=80)),

('À ta façon', 'Raccourcis et panneaux épinglés', fiche('Raccourcis', 'raccourci', 'Tes propres boutons, avec leur icône et leur couleur.', [
    'Ouvrir une app, un lien ou un dossier.', 'Appuyer sur des touches, écrire un texte tout prêt.', 'Lancer une action d\'AyBar, comme le ménage.', 'Plusieurs étapes à la suite.', 'Clic droit : le poser directement sur la barre.'], h=100) + fiche('Panneaux épinglés', 'series-epingle', 'La punaise en haut d\'un panneau le garde à l\'écran.', [
    'Déplace-le où tu veux, il retient sa place.', 'Il reste même par-dessus un film ou un jeu en fenêtre.', 'Pratique pour le vocal, la musique ou un minuteur.'], h=62)),

('Bon à savoir', 'Ta vie privée', '<p class="intro">Gratuit, sans pub, sans compte à créer. AyBar n\'envoie rien sur ce que tu fais.</p>' + table(['Ce que tu te demandes', 'La réponse'], [
    ('<b>Où sont mes données ?</b>', 'Sur ton PC : notes, tâches, réveils, historique et réglages.'), ('<b>Quand va-t-il sur Internet ?</b>', 'Pour ce que tu utilises : météo, scores, horaires, séries, Twitch, Discord, Claude, test de débit, et les mises à jour.'), ('<b>Et sans choisir ma ville ?</b>', 'La météo utilise ta ville approximative, trouvée avec ta connexion.'), ('<b>Mes messages Discord ?</b>', 'Gardés en mémoire seulement, effacés dès que tu ouvres Discord.'), ('<b>Qui peut vérifier ?</b>', 'Tout le monde : le code est public, et la liste des sites contactés aussi.')]) + ligne(
    carte('Tu fais des lives ?', None, 'Réglages, Apparence, <b>Cacher mes infos perso en direct</b>. Agenda, notes, tâches et messages disparaissent de l\'image, pas de ton écran. Vérifie dans ton aperçu avant ton premier live.'),
    carte('Sauvegardes', None, 'Une copie par jour de tes réglages, tâches et réveils, sept jours gardés. Pour changer de PC : Comportement, « Faire une copie », puis « Charger une copie ».')) + ligne(
    carte('Mises à jour', None, 'Elles se téléchargent seules et se posent au prochain démarrage d\'AyBar. Si une version plante deux fois au lancement, l\'ancienne revient.'),
    carte('Désinstaller', None, 'Paramètres de Windows, Applications installées, AyBar 2. Rien de Windows n\'a été supprimé.'))),

('Bon à savoir', 'Tous les raccourcis', table(['Clavier', ''], [
    (t('Windows'), 'Démarrer et chercher'), (t('Windows') + ' ' + t('1') + ' à ' + t('9'), 'L\'app de ce rang. Avec ' + t('Maj') + ' : nouvelle fenêtre'), (t('Windows') + ' ' + t('B'), 'Réglages rapides'), (t('Windows') + ' ' + t('P'), 'Étendre, dupliquer ou éteindre un écran'), (t('Windows') + ' ' + t('Alt') + ' ' + t('D'), 'Agenda'),
    (f'{t("Ctrl")} {t("Alt")} {t("Maj")} {t("P")}', 'Profil suivant'), (f'{t("Ctrl")} {t("Alt")} {t("Maj")} {t("T")}', 'Copier un texte à l\'écran'), (f'{t("Ctrl")} {t("Alt")} {t("Maj")} {t("F")}', 'Retenir la place de la fenêtre active'), (f'{t("Ctrl")} {t("Alt")} {t("Maj")} {t("X")}', 'Oublier sa place'), (f'{t("Ctrl")} {t("Alt")} {t("Maj")} {t("R")}', 'Remettre toutes les fenêtres en place')]) + '<p class="petit">La touche Windows ouvre AyBar seulement s\'il remplace la barre de Windows. Les raccourcis de profil et de place marchent dès que tu utilises ces fonctions.</p>' + table(['Clic molette sur…', ''], [
    ('Son', 'Couper tout'), ('Musique', 'Couper ce qui joue'), ('Discord', 'Rien que Discord'), ('Une app', 'Nouvelle fenêtre'), ('Un aperçu de fenêtre', 'Fermer cette fenêtre'), ('Un lien ou un fichier dans un panneau', 'L\'ouvrir en gardant le panneau')])),

('Bon à savoir', 'Un souci ?', table(['Ce qui arrive', 'Quoi faire'], [
    ('<b>La barre a disparu</b>', 'Un jeu ou une vidéo est en plein écran. Souris tout en bas sans bouger, ou Alt+Tab.'), ('<b>Discord refuse de se relier</b>', 'Il faut être invité par Ayman, et avoir accepté l\'invitation.'), ('<b>Je ne vois pas le texte de mes messages</b>', 'Panneau Discord, « Lire les messages ici ». Ça ne marche pas en « Ne pas déranger ».'), ('<b>Mes fichiers ne sortent pas</b>', 'Everything n\'est pas installé. Réglages, Comportement, « Chercher dans mes fichiers ».'), ('<b>Il me manque une tuile</b>', 'Clic droit sur la barre, « Choisir les tuiles ».'), ('<b>J\'ai tout mélangé</b>', 'Réglages, Tuiles, « Refaire ma barre ».'), ('<b>Je veux la barre de Windows</b>', 'Clic droit sur la barre, « Quitter AyBar ».')]) + ligne(
    carte('Ça bug ?', 'bug', 'Clic droit sur la barre. Écris ce qui s\'est passé, « Copier le rapport », et colle-le à Ayman. Il n\'y a ni tes messages, ni tes mots de passe dedans.', h=62), carte('Une idée ?', 'idee', 'Même endroit. Écris ce qui te manque, « Copier mon idée », et envoie-la à Ayman.', h=62)) + '<p class="intro">AyBar 2 est encore en version de test. Si quelque chose te gêne, le dire aide vraiment.</p>'),
]

chapitres = []
for i, (c, titre, _) in enumerate(PAGES):
    if not chapitres or chapitres[-1][0] != c: chapitres.append((c, []))
    chapitres[-1][1].append((titre, i + 3))
sommaire = ''.join(f'<div class="chap"><h3>{c}</h3>' + ''.join(f'<a href="#p{n}"><span>{x}</span><i></i><b>{n}</b></a>' for x, n in l) + '</div>' for c, l in chapitres)
corps = ''.join(f'<section id="p{i + 3}"><header><span>{c}</span><a href="#sommaire">Sommaire</a></header><h1>{titre}</h1><main>{x}</main><footer>{i + 3}</footer></section>' for i, (c, titre, x) in enumerate(PAGES))
# espaces insécables : un guillemet ou un « ? » ne passe jamais seul à la ligne
corps = re.sub(r'>[^<]+<', lambda m: re.sub(r' (?=[»?!:;])', '\u00a0', m[0].replace('« ', '«\u00a0')), corps)
u = lambda p: (R / p).as_uri()
HTML = f"""<!doctype html><html lang="fr"><meta charset="utf8"><title>AyBar 2, le guide complet</title><style>
@font-face {{ font-family: Titre; src: url({u('assets/AyTitre.ttf')}) }} @font-face {{ font-family: Texte; src: url({u('assets/AyTexte.ttf')}) }} @font-face {{ font-family: Fort; src: url({u('assets/AyFort.ttf')}) }}
@page {{ size: A4; margin: 0 }} * {{ box-sizing: border-box; margin: 0 }}
body {{ color: #2B1B14; font: 10.5pt/1.42 Texte; -webkit-print-color-adjust: exact }}
section {{ position: relative; width: 210mm; height: 297mm; padding: 11mm 15mm 13mm; background: #FBE2D3; display: flex; flex-direction: column; overflow: hidden; break-after: page }}
header {{ display: flex; justify-content: space-between; font: 9.5pt/1 Fort; color: #A4381A; margin-bottom: 5mm }} header a {{ color: #6E5246; text-decoration: none }}
footer {{ position: absolute; bottom: 5.5mm; left: 0; right: 0; text-align: center; font: 9pt/1 Fort; color: #6E5246 }}
h1 {{ font: 27pt/1.05 Titre; margin-bottom: 5mm }} h2 {{ font: 16pt/1.15 Titre }} h3 {{ font: 12.5pt/1.2 Titre }} b {{ font-family: Fort; font-weight: normal }}
.g {{ font-size: 12pt }} .g .fiche {{ grid-template-columns: 74mm 1fr; padding: 6mm }} .g h2 {{ font-size: 18.5pt }} .g h3 {{ font-size: 14pt }} .g td {{ padding: 2.7mm 0 }} .g td i {{ font-size: 12pt }} .g main {{ gap: 6mm }} .g li {{ margin-top: 2mm }} .g li::before {{ top: 2.4mm }} .g .intro {{ font-size: 13pt }} .g .petit, .g .fiche .astuce {{ font-size: 10.5pt }} .g kbd {{ font-size: 10pt }}
main {{ flex: 1; min-height: 0; display: flex; flex-direction: column; gap: 4.5mm; justify-content: flex-start }}
.fiche {{ background: #FFF6EF; border-radius: 5mm; padding: 5mm; display: grid; grid-template-columns: 64mm 1fr; gap: 6mm; align-items: center }}
.coupe {{ overflow: hidden; border-radius: 4.4mm; border: .3mm solid #F0CDB9 }} .coupe.fin {{ border-radius: 6.6mm }} .coupe img {{ display: block; width: 100% }}
.fiche p, .carte p {{ margin-top: 1.2mm; color: #6E5246 }} .fiche p b, .carte p b, .intro b {{ color: #2B1B14 }}
ul {{ margin: 2.2mm 0 0; padding: 0; list-style: none }} li {{ position: relative; padding-left: 4mm; margin-top: 1.3mm }} li::before {{ content: ''; position: absolute; left: 0; top: 2.1mm; width: 1.6mm; height: 1.6mm; border-radius: 50%; background: #FF6B45 }}
.fiche .astuce {{ background: #FFD3C2; color: #2B1B14; border-radius: 2.5mm; padding: 1.8mm 3mm; margin-top: 3mm; font-size: 9.5pt }}
.ligne {{ display: grid; gap: 4.5mm }} .n2 {{ grid-template-columns: 1fr 1fr }} .n3 {{ grid-template-columns: repeat(3, 1fr) }}
.carte {{ background: #FFF6EF; border-radius: 5mm; padding: 4.5mm }} .haut {{ margin-bottom: 3mm }}
.intro {{ font-size: 11.5pt; color: #6E5246 }} .petit {{ font-size: 9pt; color: #6E5246 }}
.barre {{ flex: none; height: 10.4mm; border-radius: 3.5mm; background: center bottom / 194mm auto no-repeat }}
table {{ width: 100%; border-collapse: separate; border-spacing: 0; background: #FFF6EF; border-radius: 5mm; padding: 2mm 5mm }}
th {{ text-align: left; font: 11pt/1.2 Titre; color: #A4381A; padding: 2mm 0 }} td {{ padding: 1.9mm 0; border-top: .25mm solid #F3D9CA; vertical-align: top }} td:first-child {{ width: 37%; padding-right: 5mm }} td i {{ font: 10.5pt/1.4 Fort; font-style: normal; color: #A4381A }}
kbd {{ display: inline-block; font: 9pt/1.2 Fort; background: #FFD3C2; border-radius: 1.4mm; padding: .7mm 1.8mm }}
.une {{ padding: 24mm 18mm 16mm; background: #FF6B45; color: #2A1004 }} .une h1 {{ font-size: 62pt; margin: 0 }} .une h2 {{ font-size: 27pt; margin-top: 2mm }} .une p {{ font: 14pt/1.4 Fort; margin-top: 7mm }}
.une .barre {{ height: 14.4mm; border-radius: 4.5mm; margin-top: 11mm; background-size: 272mm auto }} .trio {{ flex: 1; min-height: 0; display: grid; grid-template-columns: repeat(3, 1fr); gap: 5mm; margin-top: 9mm; align-items: start }} .trio .coupe {{ border: 0; border-radius: 4mm }} .trio div {{ display: grid; gap: 5mm }}
.une small {{ font: 10.5pt/1.3 Fort }}
.somm {{ columns: 2; column-gap: 4.5mm }} .chap {{ break-inside: avoid; margin-bottom: 4.5mm; background: #FFF6EF; border-radius: 5mm; padding: 5mm }} .chap h3 {{ font-size: 14pt; margin-bottom: 1.5mm; color: #A4381A }}
.chap a {{ display: flex; align-items: baseline; gap: 2mm; color: #2B1B14; text-decoration: none; padding: 1.2mm 0; font-size: 11pt }} .chap i {{ flex: 1; border-bottom: .3mm dotted #C9A493 }} .chap b {{ color: #6E5246 }}
.lien {{ color: #A4381A }}
</style>
<section class="une"><h1>AyBar 2</h1><h2>Le guide complet</h2><p>Tout ce que ta barre sait faire, rangé par thème.<br>Pas besoin de tout lire : va directement à ce qui t'intéresse.</p>
<div class="barre" style="background-image: url({img('guide/barre')})"></div>
<div class="trio"><div>{vue('musique')}{vue('minuteur')}</div><div>{vue('guide/twitch')}{vue('partie')}{vue('taches')}</div><div>{vue('agenda', 96)}{vue('etagere')}</div></div>
<small>Version {V} · 31 décembre 2026</small></section>
<section id="sommaire"><h1>Sommaire</h1><main><p class="intro">Clique sur une ligne pour y aller. « Sommaire », en haut de chaque page, te ramène ici.</p><div class="somm">{sommaire}</div>
<div class="carte"><h3>Pas encore installé ?</h3><p>Prends <b>AyBar-2.exe</b> dans la dernière version : <a class="lien" href="{PAGE}">{PAGE.removeprefix('https://')}</a></p></div></main><footer>2</footer></section>
{corps}</html>"""
f = R / 'captures' / 'guide-complet.html'; f.write_text(HTML, encoding='utf8')
with sync_playwright() as p:
    b = p.chromium.launch(); g = b.new_page(viewport={'width': 794, 'height': 1123}); g.goto(f.as_uri()); g.wait_for_timeout(800)
    # reste sous le contenu, en millimètres : négatif, la page déborde. Une page peu remplie passe en plus grand, si elle tient.
    reste = g.evaluate("""() => { const vide = s => { const m = s.querySelector('main') || s.querySelector('.trio'); return Math.round((m.getBoundingClientRect().bottom - Math.max(...[...m.children].map(x => x.getBoundingClientRect().bottom))) / 3.78) };
        return [...document.querySelectorAll('section')].map(s => { if (/^p/.test(s.id) && vide(s) > 20) { s.classList.add('g'); if (vide(s) < 0) s.classList.remove('g') } return [s.id || 'une', vide(s)] }) }""")
    print(reste)
    g.pdf(path=str(R / 'docs' / 'AyBar-2-guide-complet.pdf'), prefer_css_page_size=True, print_background=True, outline=True, tagged=True); b.close()
if any(r < 0 for _, r in reste): sys.exit('une page déborde')
