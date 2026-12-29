# AyBar 2 : où on en est

Mis à jour le 29 décembre 2026. Dernière version publiée : **2.0.0-alpha.20**. Moins de 80 lignes : retire ce qui est terminé.

**En cours** : essais puis publication de l'alpha.21, avec l'accord d'Ayman du 29 décembre : amis en vocal, séries et animes,
bilan de la semaine, mode soirée.

**Prochaine action** : Ayman essaie les connexions Discord et Twitch, invite ses amis comme testeurs de l'app Discord, puis donne
le guide (`docs/AyBar-2-guide.pdf`) à un premier ami. Plus tard : une tuile de streamer (spectateurs, durée du direct, micro), et
le découpage de `src/control.rs` ([PLAN.md](PLAN.md), étape 3) s'il le veut.

## À vérifier par Ayman

Testé sur GitHub avec une souris simulée. Aucun retour noté ici pour l'instant sur son vrai PC.

- [ ] Second écran : la barre de Windows ne clignote plus (alpha.16).
- [ ] Fenêtres agrandies : elles s'arrêtent au-dessus de la barre, sur les deux écrans (alpha.16).
- [ ] Limites de Claude : les trois tailles, au clic droit sur la tuile (alpha.17).
- [ ] Ménage : ranger, puis tout remettre en place (alpha.18).
- [ ] Étagère : poser un fichier sur la barre, puis le glisser dans une autre app (alpha.18).
- [ ] Grand rangement : relire le plan avant « Appliquer », puis tout remettre en place (alpha.19).

Alpha.20, impossible à essayer sur GitHub :

- [ ] LoL et Valorant avec leur anti-triche, AyBar ouvert.
- [ ] Vrai OBS, option activée : barre visible, agenda et notes absents de l'aperçu.
- [ ] Vraies connexions Discord et Twitch.
- [ ] Alpha.21 : amis en vocal (annonce, « Rejoindre »), avec un vrai salon.

Un point raté : note ici l'action faite et ce que tu as vu.

## Bugs et idées notés en route

- Essai à deux écrans : « fenêtre agrandie au-dessus de la barre » échoue parfois. Raté sur `main`
  ([passage 52547613084](https://github.com/aymanmechal/AyBar-2/actions/runs/52547613084)), réussi pour l'alpha.19 avec le
  même code. L'essai attend maintenant jusqu'à 12 s au lieu de mesurer une seule fois. À surveiller.
- Clics perdus au hasard dans les essais (réglages, Démarrer) : le fichier `AYBAR_ZONES` restait périmé si l'essai le lisait
  pendant son remplacement. Corrigé dans l'alpha.20. Une annonce qui se termine ne bouge plus la barre sous la souris ; une annonce
  qui arrive pendant un clic le peut encore.
- La branche `r11` n'existe que sur le PC d'Ayman, avec un commit absent de `main` (`5496c05`, essai de l'alpha.11).
  À garder tant qu'il n'a pas dit si elle sert encore.

## État de référence

Relevé sur le PC d'Ayman le 29 décembre 2026, alpha.21 pas encore publiée, sans ouvrir de fenêtre.

| Contrôle | Résultat |
| --- | --- |
| `cargo clippy` | aucune erreur |
| `cargo test` | 98 tests réussis |
| `--captures` | dessinées sans erreur |
| Essais réels, un et deux écrans | sur GitHub : [dernier passage](https://github.com/aymanmechal/AyBar-2/actions/workflows/ci.yml) |
