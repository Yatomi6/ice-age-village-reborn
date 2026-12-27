# C27 — HUD du village 1:1 : dossier Ghidra complet (P=0)

- **Identifiant** : C27 (worktree `agent/hud-1to1`) — attribuée à **FreePi**
  le 27 décembre 2026. Prompt : `docs/prompts/c27-hud-1to1.md`.
- **Objectif** : produire le dossier Ghidra complet du HUD original (`P=0`)
  pour remplacer le HUD actuel, jugé non conforme par le propriétaire, par
  un rendu 1:1 : position absolue de chaque élément, ressources et frames
  exactes du cache, textes/polices/échelles/couleurs, états des boutons,
  zones cliquables, tiroirs GOALS/STUFF, sûrement pas de pourcentage non
  validé. Complète `research/63-hud-code.md` et
  `docs/progress/integration-hud.md`.
- **Priorité** : P0 — **prioritaire sur C23** (C23 est suspendue, ses scripts
  restent dans son worktree).
- **Dépendances** : C19/C20/C21 intégrées ; **Ghidra exclusif** (C23 ne
  tourne pas en parallèle) ; copies Ghidra privées uniquement.
- **Fichiers autorisés** : `research/68-hud-1to1.md`,
  `docs/progress/hud-1to1.md`, `tools/ghidra/**` (nouveau script seulement
  si nécessaire).
- **Fichiers interdits** : `crates/**`, `docs/prompts/**`,
  `docs/progress/tasks/**`, `docs/progress/board.md`, `AGENTS.md`,
  `PROGRESS.md`, `ROADMAP.md`, `Cargo.*` racine, `.github/`,
  `tools/check.sh`, `crates/*/AGENTS.md`, autres `research/**`, assets,
  captures, sauvegardes, secrets, projets Ghidra dans le dépôt.
- **Critère de fin** : dossier `research/68-hud-1to1.md` complet et sourcé
  (chaque valeur avec adresse/provenance et confiance ; sorties brutes hors
  dépôt dans `/home/yatomi/tmp/c27/`), liste des écarts par rapport à
  `ui_hud.rs`/`scene_ui.rs`, `./dev agent check` vert, branche propre,
  `./dev agent finish` et SHA complet.
