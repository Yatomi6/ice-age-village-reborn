# C31 — Dossier Ghidra du panneau P=13 Boutique

- **Identifiant** : C31 (worktree `agent/dossier-p13`) — attribuée à
  **FreePi** le 27 décembre 2026. Prompt :
  `docs/prompts/c31-dossier-p13.md`.
- **Objectif** : produire le dossier Ghidra complet du panneau **P=13
  Boutique** (panneau suivant de la file `research/64-ui-panneaux.md` §5),
  pour préparer son implémentation 1:1 :
  - copie Ghidra privée neuve depuis `~/tmp/ghidra_proj_e7` ;
  - branche d'entrée `560a84`, aperçu article `61cda4`, tables `21_002`,
    appels `6e1844`/`6e17c8`, `683f84`, `664c70/664c94`, `4db290` ;
  - dossier `research/71-panneau-p13.md` : entrée, ordre de dessin,
    boîtes/formules, clips, visibilité, transitions, textes (indices, clés
    `.LANG`, polices, échelles, alignement, ombre), ressources IDs, boutons/
    hitboxes/états/callbacks, cibles, inconnues ;
  - chaque valeur avec adresse/provenance et confiance ; sorties brutes hors
    dépôt (`/home/yatomi/tmp/c31/`).
- **Priorité** : P0 (UI 1:1, suite P=12)
- **Dépendances** : C21/C23/C27 intégrées ; **Ghidra exclusif** ; binaire et
  projet hors dépôt.
- **Fichiers autorisés** : `research/71-panneau-p13.md`,
  `docs/progress/dossier-p13.md`, `tools/ghidra/**` (nouveau script seulement
  si nécessaire).
- **Fichiers interdits** : `crates/**`, `docs/prompts/**`,
  `docs/progress/tasks/**`, `docs/progress/board.md`, `AGENTS.md`,
  `PROGRESS.md`, `ROADMAP.md`, `Cargo.*` racine, `.github/`, `tools/check.sh`,
  `crates/*/AGENTS.md`, autres `research/**`, assets, captures, sauvegardes,
  secrets, projets Ghidra.
- **Critère de fin** : dossier complet et sourcé pour P=13, limites
  explicites, sorties brutes hors dépôt, `./dev agent check` vert, branche
  propre, SHA complet communiqué.
