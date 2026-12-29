# AyBar 2 : où on en est

Mis à jour le 29 décembre 2026. Dernière version publiée : **2.0.0-alpha.19**. Moins de 80 lignes : retire ce qui est terminé.

**Prête, pas publiée : l'alpha.20**, sur la branche `claakecode/rlm-1a2c290330f`. Pour les amis d'Ayman : copies du jour,
retour après une version ratée, accueil par usages, Twitch, Discord en un clic, invisible en direct, résumé du matin.

**Prochaine action** : Ayman crée les deux apps et donne leurs Client ID (jamais les secrets), à mettre dans `src/core/ids.rs`.
Tant qu'ils sont vides, Twitch et le Discord en un clic restent éteints. Il dit aussi s'il veut publier, et s'il veut le
découpage de `src/control.rs` ([PLAN.md](PLAN.md), étape 3).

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
- [ ] Vrai OBS : AyBar absent de l'aperçu.
- [ ] Vraies connexions Discord et Twitch, une fois les Client ID en place.

Un point raté : note ici l'action faite et ce que tu as vu.

## Bugs et idées notés en route

- Essai à deux écrans : « fenêtre agrandie au-dessus de la barre » échoue parfois. Raté sur `main`
  ([passage 52547613084](https://github.com/aymanmechal/AyBar-2/actions/runs/52547613084)), réussi pour l'alpha.19 avec le
  même code. L'essai attend maintenant jusqu'à 12 s au lieu de mesurer une seule fois. À surveiller.
- Même essai : « réglages ouverts » a raté une fois (passage 52568454399), quand « Everything est prêt » est arrivé pendant
  le clic. Cause probable : la barre glisse sous la souris. L'essai reclique et l'écrit ; s'il l'écrit souvent, corriger la barre.
- La branche `r11` n'existe que sur le PC d'Ayman, avec un commit absent de `main` (`5496c05`, essai de l'alpha.11).
  À garder tant qu'il n'a pas dit si elle sert encore.

## État de référence

Relevé sur le PC d'Ayman le 29 décembre 2026, alpha.20 pas encore publiée, sans ouvrir de fenêtre.

| Contrôle | Résultat |
| --- | --- |
| `cargo clippy` | aucune erreur |
| `cargo test` | 96 tests réussis |
| `--captures` | dessinées sans erreur |
| Essais réels, un et deux écrans | sur GitHub : [dernier passage](https://github.com/aymanmechal/AyBar-2/actions/workflows/ci.yml) |
