# C23 — Dossier Ghidra complet d'un panneau UI

- **Identifiant** : C23 (worktree `agent/dossier-panneau-ui`) — attribuée à
  **FreePi** le 27 décembre 2026. Prompt :
  `docs/prompts/c23-dossier-panneau-ui.md`.
- **Objectif** : après la carte C21, produire le dossier Ghidra complet du
  **premier panneau non-HUD** de la liste de priorité C21, **P=12 Menu/pause**
  (recommandation C21 ; repli justifié sur le premier non-HUD si C21 est
  contredit), pour permettre son implémentation 1:1 :
  - copie Ghidra privée neuve depuis `~/tmp/ghidra_proj_e7` ; aucune
    modification des projets d'origine ;
  - découpage ciblé de la branche d'entrée et des callbacks du panneau ;
  - dossier détaillé dans `research/66-panneau-ui.md` : entrée, ordre de
    dessin, boîtes/formules, clips, visibilité, transitions, textes (indices,
    clés `.LANG`, polices, échelles, alignement, ombre), ressources IDs,
    boutons/hitboxes/états/callbacks, cibles, inconnues ;
  - chaque valeur avec adresse/provenance et confiance ; sorties brutes hors
    dépôt (`/home/yatomi/tmp/c23/`).
- **Priorité** : P0 (alimente directement l'implémentation UI 1:1)
- **Dépendances** : C21 intégrée (`research/64-ui-panneaux.md`), C22 de
  préférence intégrée ; Ghidra exclusif ; binaire et projet hors dépôt.
- **Fichiers autorisés** : `research/66-panneau-ui.md`,
  `docs/progress/dossier-panneau-ui.md`, `tools/ghidra/**` (nouveau script
  seulement si nécessaire).
- **Fichiers interdits** : `crates/**` (dossier Ghidra seulement, aucun
  Rust), `docs/prompts/**`, `docs/progress/tasks/**`,
  `docs/progress/board.md`, `AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`,
  `Cargo.*` racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  autres `research/**`, assets, captures, sauvegardes, secrets, projets
  Ghidra.
- **Hors périmètre** : implémentation Rust (C24), décodage de plusieurs
  panneaux, modification de `main.rs`.
- **Critère de fin** : dossier complet et sourcé pour un panneau, limites
  explicites, sorties brutes hors dépôt, `./dev agent check` vert, branche
  propre, `./dev agent finish` et SHA complet.
