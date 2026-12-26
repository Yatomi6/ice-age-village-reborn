# V13 — Validation de l'UI Reborn (captures locales hors dépôt)

- **Identifiant** : V13 (worktree `agent/validation-ui-reborn`)
- **Objectif** : valider l'UI Reborn non plus par pixel-diff 1:1 mais par
  **couverture fonctionnelle + QoL** :
  - lancer le client avec un profil isolé hors dépôt (jamais le profil réel),
    capturer chaque écran Reborn (HUD, boutique, inventaire, collections,
    nurserie, quêtes, VIP/IAP, menu pause, statut village, carte, mini-jeux)
    en 1280×720 et 938×522, sorties dans `~/iav-validation/ui-reborn/` ;
  - comparer chaque écran à la capture originale correspondante (inventaire
    R12) : éléments présents/absents, lisibilité, chevauchements, libellés
    bruts, marqueurs bracket, focus, molette, confirmation d'achat ;
  - produire un rapport priorisé (P0/P1/P2) avec preuves locales et
    propositions de correctifs, sans modifier le code ;
  - vérifier l'absence de régression des raccourcis clavier et de la
    sauvegarde (`iav_save.bin` compatible).
- **Priorité** : P1 (après C9..C13, C5, C6, C7)
- **Dépendances** : C9, C10, C11, C12, C13, C5, C6, C7 intégrées.
- **Fichiers autorisés** : `docs/validation/rapport-v13.md`,
  `docs/progress/validation-ui-reborn.md` ; captures et journaux vivent hors
  dépôt (`~/iav-validation/ui-reborn/`).
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, code Rust, assets, sauvegardes versionnées, secrets.
- **Critères de réussite** : rapport avec preuves locales, écarts priorisés et
  mappings capture↔écran ; aucune capture ni sauvegarde dans le dépôt.
- **Tests** : `./dev agent check` (docs only) ; aucune écriture hors worktree
  et `~/iav-validation/ui-reborn/`.
- **Livrables** : `docs/validation/rapport-v13.md`,
  `docs/progress/validation-ui-reborn.md`.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
