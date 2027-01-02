# Installer AyBar 2

Pour Windows 10 et 11. Gratuit, sans compte. AyBar lui-même ne demande pas de droits administrateur.

1. Télécharge `AyBar-2.exe` depuis la [dernière version](https://github.com/aymanmechal/AyBar-2/releases).
   Ton navigateur peut dire que le fichier n'est pas courant : choisis « Conserver ».
2. Ouvre-le. La barre d'AyBar remplace tout de suite celle de Windows ; « Quitter AyBar » la fait revenir. Windows peut afficher « Windows a protégé votre ordinateur » : AyBar n'a pas de signature payante, donc Windows ne le connaît pas.
   Clique sur **Informations complémentaires**, puis **Exécuter quand même**. Fais-le seulement si le fichier vient de la page ci-dessus.
3. Ta barre se remplit avec tes apps. Choisis une des quatre barres, puis ajoute ou retire ce que tu veux.
4. Clique sur **Installer**. AyBar se lance alors avec Windows et se met à jour tout seul.
5. Un peu après, Windows demande ton accord pour **Everything** (voidtools) : il sert à chercher tes fichiers. C'est la seule demande d'administrateur. Tu peux refuser, le reste marche pareil.

## Revenir en arrière

- **Juste arrêter** : clic droit sur la barre, puis « Quitter AyBar ». La barre de Windows revient tout de suite.
- **Désinstaller** : Paramètres de Windows, Applications installées, AyBar 2. Everything s'enlève au même endroit. Tes réglages, notes et tâches restent dans `%APPDATA%\AyBar 2` et Documents.
- **Plus de barre du tout ?** Ctrl+Maj+Échap ouvre le Gestionnaire des tâches : redémarre « Explorateur Windows ». Si la barre de Windows se cache encore : Paramètres, Personnalisation, Barre des tâches, décoche le masquage automatique.
- **Windows refuse de l'ouvrir, sans bouton « Exécuter quand même » ?** C'est le « Contrôle intelligent des applications » de Windows 11. AyBar n'est pas signé : il ne marchera pas sur ce PC tant que ce contrôle est actif.

Rien de Windows n'est supprimé ni remplacé.

## Avec tes jeux

- En plein écran, la barre se cache et AyBar retire son écoute du clavier.
- AyBar ne lit pas et ne modifie pas les jeux. LoL a été essayé avec Vanguard, AyBar ouvert. Valorant et l'anti-triche d'EA restent à essayer.
- Avec deux écrans, le second garde une barre complète pendant que tu joues.
- Tu fais des directs avec OBS ? Réglages, Apparence, « Cacher mes infos perso en direct » : la barre reste à l'image, pas ton agenda, tes notes ni tes messages. Vérifie dans ton aperçu avant ton premier direct.

## Relier Discord et Twitch

- **Discord** : tuile Discord, « Relier », puis « Autoriser » dans Discord. Il faut d'abord être invité comme testeur par Ayman.
- **Twitch** : tuile Twitch, « Relier Twitch », puis accepte sur la page qui s'ouvre. AyBar lit seulement les chaînes que tu suis.
