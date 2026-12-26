# R12 — Spécification UI Reborn à partir des captures originales

- **Identifiant** : R12 (worktree `agent/spec-ui-reborn`)
- **Objectif** : la direction du propriétaire remplace l'objectif de
  conformité pixel 1:1 (PC-01) par une **UI Reborn** reconstruite par nous,
  inspirée des captures du jeu original. Produire la spécification de design
  qui servira de référence unique aux tâches C9..C13 et C5/C6/C7 :
  - inventorier les 28 captures de `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`
    (dossier ignoré par Git, **hors worktree** : lecture seule, ne rien copier
    dans le dépôt) : écran, résolution, éléments de HUD, panneaux, boutons,
    états, textes visibles ;
  - en extraire un **design system Reborn** : palette (bleu glacier, or, vert
    action, orange alerte, rouge fermeture), typographie (polices du cache
    local, tailles), grille et marges, rayons/bordures/ombres, boutons
    (primaire/secondaire/icône/fermer), onglets, grilles, listes, modales,
    popups de récompense, badges de notification ;
  - définir la **cible d'affichage** : 1280×720 et 938×522 (desktop) +
    adaptation mobile 16:9 portrait/paysage, sans dépendre d'un pixel-diff ;
  - lister les **améliorations QoL** retenues (lisibilité des prix et
    libellés, séparateur de milliers, survol/appui/focus, molette + barre de
    défilement, confirmation d'achat, retour cohérent, toast de gain, pas de
    texte brut ni de marqueur `[x]`, hitbox minimale 44 px tactile) ;
  - mapper chaque écran de capture vers une tâche (C9..C13, C5, C6, C7) et
    l'écran/panneau correspondant du client actuel.
- **Priorité** : P0 (débloque la vague UI Reborn)
- **Dépendances** : aucune (lecture seule des captures et du code).
- **Fichiers autorisés** : `docs/design/ui-reborn.md`,
  `docs/design/inventaire-captures.md`, `docs/progress/spec-ui-reborn.md`.
- **Fichiers interdits** : tout le reste (`crates/**`, `docs/progress/board.md`,
  `AGENTS.md`, `PROGRESS.md`, assets, sauvegardes, secrets). Aucune capture
  copiée dans le dépôt.
- **Critères de réussite** : les 28 captures inventoriées et mappées ; design
  system exploitable directement par un développeur (couleurs en hexadécimal,
  tailles, espacements) ; liste QoL priorisée ; aucune valeur de gameplay
  inventée (les libellés restent data-driven via `.LANG`/tables locales).
- **Tests** : aucun test de code ; `./dev agent check` non requis (docs only,
  lancer `./dev docs` si pertinent).
- **Livrables** : `docs/design/ui-reborn.md`,
  `docs/design/inventaire-captures.md`, `docs/progress/spec-ui-reborn.md`.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
