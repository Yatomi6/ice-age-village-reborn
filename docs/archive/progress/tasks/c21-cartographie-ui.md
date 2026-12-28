# C21 — Cartographie Ghidra des panneaux UI

- **Identifiant** : C21 (worktree `agent/cartographie-ui`) — attribuée à
  **FreePi** le 27 décembre 2026. Prompt :
  `docs/prompts/c21-cartographie-ui.md`.
- **Objectif** : produire la carte des 116 panneaux UI à partir du
  gestionnaire de panneaux et de la table de dispatch dans `libiceage.so`,
  pour piloter la réimplémentation UI 1:1 :
  - copie Ghidra privée neuve depuis `~/tmp/ghidra_proj_e7` (ne jamais
    modifier les projets d'origine) ;
  - vérifier les points de départ C19 (`55e500`, `55e820`, `55e9a4–55ea74`,
    table relative à `1659640`, `P=0 → 5614fc`, `P` de 0 à 115) ;
  - pour chaque panneau : identifiant, branche d'entrée, écran/rôle probable,
    clés `.LANG`, callbacks principaux, inconnues et confiance ;
  - proposer l'ordre de décodage détaillé des panneaux (HUD puis menus
    principaux).
- **Priorité** : P0 (démarrage de la méthode UI 1:1)
- **Dépendances** : C19/C20 intégrées ; projet Ghidra `~/tmp/ghidra_proj_e7`
  et binaire `/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so` hors
  dépôt ; **Ghidra exclusif**.
- **Fichiers autorisés** : `research/64-ui-panneaux.md`,
  `docs/progress/cartographie-ui.md`, `tools/ghidra/**` (nouveau script
  seulement si nécessaire).
- **Fichiers interdits** : `crates/**`, `docs/prompts/**`,
  `docs/progress/tasks/**`, `docs/progress/board.md`, `AGENTS.md`,
  `PROGRESS.md`, `ROADMAP.md`, `Cargo.*` racine, `.github/`,
  `tools/check.sh`, `crates/*/AGENTS.md`, autres `research/**`, assets,
  captures, sauvegardes, secrets, fichiers `.gpr`/projets Ghidra.
- **Critère de fin** : carte fiable des panneaux avec preuves et limites,
  ordre de priorité argumenté, sorties brutes hors dépôt, `./dev agent check`
  vert, branche propre, `./dev agent finish` et SHA complet.
