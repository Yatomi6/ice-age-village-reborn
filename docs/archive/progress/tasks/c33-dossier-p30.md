# C33 — Dossier Ghidra du panneau P=30 Collections

- **Identifiant** : C33 (worktree `agent/dossier-p30`) — attribuée à **FreePi**
  le 27 décembre 2026. Prompt : `docs/prompts/c33-dossier-p30.md`.
- **Objectif** : produire le dossier Ghidra complet du panneau **P=30
  Collections** (priorité 4 de `research/64-ui-panneaux.md` §5, après P=0,
  P=12 et P=13), pour préparer son implémentation 1:1 :
  - copie Ghidra privée neuve depuis `~/tmp/ghidra_proj_e7` ;
  - entrée `561f40`, ouverture `497640(ui,0x1e)` (callback HUD i=85 →
    `4cc148`), sous-table `165eb84` non résolue en C21 à traiter en
    priorité, fonction `3b80f0` ;
  - dossier `research/73-panneau-p30.md` : entrée, ordre de dessin,
    boîtes/formules, clips, visibilité, transitions, textes (indices, clés
    `.LANG`, polices, échelles, alignement, ombre), ressources IDs, boutons/
    hitboxes/états/callbacks, cibles, inconnues ;
  - chaque valeur avec adresse/provenance et confiance ; sorties brutes hors
    dépôt (`/home/yatomi/tmp/c33/`).
- **Priorité** : P0 (UI 1:1, suite P=13)
- **Dépendances** : C21/C23/C27/C31 intégrées ; **Ghidra exclusif** ; binaire
  et projet hors dépôt.
- **Fichiers autorisés** : `research/73-panneau-p30.md`,
  `docs/progress/dossier-p30.md`, `tools/ghidra/**` (nouveau script seulement
  si nécessaire).
- **Fichiers interdits** : `crates/**`, `docs/prompts/**`,
  `docs/progress/tasks/**`, `docs/progress/board.md`, `AGENTS.md`,
  `PROGRESS.md`, `ROADMAP.md`, `Cargo.*` racine, `.github/`, `tools/check.sh`,
  `crates/*/AGENTS.md`, autres `research/**`, assets, captures, sauvegardes,
  secrets, projets Ghidra.
- **Critère de fin** : dossier complet et sourcé pour P=30, sous-table
  `165eb84` traitée ou limite documentée, limites explicites, sorties brutes
  hors dépôt, `./dev agent check` vert, branche propre, SHA complet communiqué.
