# AyBar 2 : où on en est

Mis à jour le 31 décembre 2026. Dernière version publiée : **2.0.0-alpha.41**. Moins de 80 lignes : retire ce qui est terminé.

**État** : l'alpha.37 met quatre barres de base (Printemps, Été, Automne, Hiver) à l'accueil et dans « Nouveau profil », et un dossier Réseaux
au premier lancement ; l'alpha.36 n'a pas été publiée. L'alpha.38 réduit le dossier Utilitaires. L'alpha.39 remet la barre
devant après Alt+Tab depuis un jeu sans bord, l'alpha.40 corrige le serveur des mentions Discord, l'alpha.41 garde la photo avec plusieurs messages. Un premier ami a reçu le guide. L'alpha.35 réunit les profils de barre (huit modèles), la photo Discord, le sous-dossier par glisser et les alpha.33 et .34, jamais
publiées. Coupure d'Internet jamais essayée en vrai, Ayman verra plus tard. Textes de Discord
relevés dans son propre code. Ayman attend d'être sûr avant de proposer AyBar à ses amis. Signature : seul le Microsoft Store évite
l'avertissement ; reporté.

**Prochaine action** : Ayman essaie les profils et dit quels modèles garder ou changer, puis Transports, la météo, puis son espace Fifa (posé dans ses réglages, jamais lancé). Ensuite : inviter ses
amis comme testeurs de l'app Discord et donner le guide (`docs/AyBar-2-guide.pdf`) à un premier ami. Plus tard : une tuile de
streamer (spectateurs, durée du direct, micro), et le découpage de `src/control.rs` ([PLAN.md](PLAN.md), étape 3) s'il le veut.

## À vérifier par Ayman

Testé sur GitHub avec une souris simulée. Aucun retour noté ici pour l'instant sur son vrai PC.

- [ ] Second écran : la barre de Windows ne clignote plus (alpha.16).
- [ ] Fenêtres agrandies : elles s'arrêtent au-dessus de la barre, sur les deux écrans (alpha.16).
- [ ] Limites de Claude : les trois tailles, au clic droit sur la tuile (alpha.17).
- [ ] Ménage : ranger, puis tout remettre en place (alpha.18).
- [ ] Étagère : poser un fichier sur la barre, puis le glisser dans une autre app (alpha.18).
- [ ] Grand rangement : relire le plan avant « Appliquer », puis tout remettre en place (alpha.19).

Alpha.35 :

- [ ] Dire quels modèles « Pour un moment » garder.
- [ ] Dossier JEUX : poser Acs sur Content Manager pour faire « Assetto » ; dire si le glisser est encore trop sensible.
- [ ] Mention venue d'un dossier de serveurs (alpha.40) : le dossier s'affiche, et le bon serveur devant le message si la lecture est activée.
- [ ] Photo Discord : vue par Ayman avec un message ; à revoir avec plusieurs (alpha.41). Le journal note « n non lu(s), n photo(s) », jamais un nom.

Alpha.20, impossible à essayer sur GitHub :

- [ ] LoL : se lance et tourne avec Vanguard, AyBar ouvert (31 décembre, alpha.38). Reste à revoir Alt+Tab en sans bord avec l'alpha.39.
- [ ] Valorant avec son anti-triche, AyBar ouvert. À faire avant de l'envoyer à ceux qui y jouent.
- [ ] Vrai OBS, option activée : barre visible, agenda et notes absents de l'aperçu.
- [ ] Vraie connexion Twitch.
- [x] Discord (alpha.30) : validé par Ayman le 30 décembre.
- [ ] Transports (alpha.31) : ajouter la tuile, choisir une ligne, comparer les heures avec l'app du réseau.
- [ ] Sans Internet (alpha.31) : débrancher la box, lire la cause, puis voir l'annonce du retour.
- [ ] Espaces (alpha.28) : fenêtres administrateur (Live Editor, TrueFoot Hub) lancées réduites, et Lueur en ciné. Le banc GitHub ne prouve rien pour une fenêtre administrateur déjà ouverte.
- [x] Molette sur les volumes : validée par Ayman le 30 décembre (alpha.25).
- [ ] Alpha.21 : amis en vocal (annonce, « Rejoindre »), avec un vrai salon.

Un point raté : note ici l'action faite et ce que tu as vu.

## Bugs et idées notés en route

- « Fenêtre agrandie au-dessus de la barre » échouait parfois à deux écrans : l'essai agrandissait la Table des caractères (taille fixe,
  Windows l'étale sur tout l'écran) quand Paint tardait. Il vise maintenant la fenêtre de Paint. AyBar n'était pas en cause.
- Place de la barre perdue au hasard (fenêtre agrandie derrière la barre, surtout après un changement de taille ou à deux écrans) :
  les demandes d'AyBar arrivaient à sa propre fausse barre, posée pour lire les icônes cachées. Corrigé dans l'alpha.22 : elle
  s'écarte pendant la demande (`aside` dans `src/sys/tray.rs`). Mesuré : 24 changements de taille sur 24 ; avant, 1 sur 4 à un passage et 4 sur 4 au suivant.
- Barre absente après Alt+Tab depuis LoL en sans bord : Windows l'avait mise derrière toutes les fenêtres, et AyBar la remontrait sans la
  repasser devant. Vu sur le PC d'Ayman, corrigé dans l'alpha.39 (`lift` dans `src/sys/windows.rs`).
- Panneau fermé ou annonce en retard dans les essais : Everything s'installait à un moment imprévisible, et son installeur passait devant.
  L'essai attend maintenant la fin de l'installation avant Twitch, les transports et les séries (après l'alpha.38).
- Clics à côté dans les essais quand la barre bougeait (rappel ou réveil qui sonne) : AyBar pose un fichier `.bouge` pendant une
  animation, et `go` attend (alpha.35). Même attente dans `click` de `tests/ecrans.py` (après l'alpha.38).
- Clics perdus au hasard dans les essais (réglages, Démarrer) : le fichier `AYBAR_ZONES` restait périmé si l'essai le lisait
  pendant son remplacement. Corrigé dans l'alpha.20. Une annonce qui se termine ne bouge plus la barre sous la souris ,
  et une annonce qui arrive attend la fin du geste (`still`).
- La branche `r11` n'existe que sur le PC d'Ayman, avec un commit absent de `main` (`5496c05`, essai de l'alpha.11).
  À garder tant qu'il n'a pas dit si elle sert encore.

## État de référence

Relevé sur le PC d'Ayman le 29 décembre 2026, alpha.23, sans ouvrir de fenêtre.

| Contrôle | Résultat |
| --- | --- |
| `cargo clippy` | aucune erreur |
| `cargo test` | 100 tests réussis |
| `--captures` | dessinées sans erreur |
| Essais réels, un et deux écrans | sur GitHub : [dernier passage](https://github.com/aymanmechal/AyBar-2/actions/workflows/ci.yml) |
