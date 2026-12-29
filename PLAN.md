# Plan de remise à niveau d'AyBar 2

Demandé par Ayman le 29 décembre 2026. L'avancement est dans [CURRENT.md](CURRENT.md).

## But

Reprendre le projet sans relire tout l'historique, et tout vérifier avec une seule commande.
Rien ne change pour l'utilisateur : même barre, mêmes réglages.

## Où est quoi

```text
CURRENT.md             où on en est, ce qui reste à vérifier
PLAN.md                ce plan
AGENTS.md + CLAUDE.md  consignes pour les assistants
README.md              présentation, installation, développement, vie privée
docs/WIDGETS.md        chaque tuile, et les choix faits
docs/NOUVEAUTES.md     historique des versions, affiché dans l'app
docs/VERSION.md        début du texte de chaque publication GitHub
```

## Étapes

| Étape | Risque | Comment on vérifie | État |
| --- | --- | --- | --- |
| 1. Fichiers de suivi, consignes, licence complète | Faible | Chemins cités présents, commandes lancées | Fait |
| 2. Une commande pour tout vérifier (`tools/verifier.ps1`) | Faible | Lancée en entier | Fait |
| 3. Découper `src/control.rs` | Moyen | `verifier.ps1`, puis les deux essais réels sur GitHub | À valider par Ayman |

## Étape 3, si Ayman dit oui

`src/control.rs` fait plus de 1 200 lignes et change à presque chaque version. Le dossier `src/control/` existe déjà :
on y sort un morceau par commit, sans changer le code déplacé. Dans l'ordre : menus du clic droit, clavier et saisie,
souris et glisser-déposer. À faire quand aucune autre session ne travaille sur le projet.

## Laissé de côté

- `src/core/config.rs`, `src/bar.rs` : autour de 600 lignes, un seul rôle chacun.
- `.env.example` : AyBar 2 ne lit aucun fichier `.env`. Ses variables d'essai sont dans [AGENTS.md](AGENTS.md).
