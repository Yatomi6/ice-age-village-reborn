# C29 — Mesures exactes du HUD original sur les captures de référence (sans Ghidra)

- **Identifiant** : C29 (worktree `agent/mesures-hud-captures`) — attribuée à
  **FreeBuff** le 27 décembre 2026, en attendant C27. Prompt :
  `docs/prompts/c29-mesures-hud-captures.md`.
- **Objectif** : mesurer pixel par pixel le HUD du village sur les captures
  locales hors dépôt (`screenshots/`, #1/#3/#5/#21/#26) et lister les écarts
  exacts avec le HUD actuel (`ui_hud.rs`, `HudLayout::new`) avant C28 :
  - boîtes, centres, tailles, couleurs de chaque élément visible ;
  - coordonnées normalisées et report à 938×522 / 1280×720 ;
  - écarts vs client actuel (manquant, position, taille, sprite, ordre) ;
  - rapprochement avec les fiches/branches C19 et points pour C27/C28 ;
  - livrables `research/69-hud-mesures-captures.md` et
    `docs/progress/mesures-hud-captures.md`, sorties brutes dans
    `/home/yatomi/tmp/c29/` (hors dépôt).
- **Priorité** : P0 (HUD 1:1)
- **Dépendances** : aucune session Ghidra ; C26 intégrée (`0df2704`) ;
  indépendant de C27 mais complémentaire.
- **Fichiers autorisés** : `research/69-hud-mesures-captures.md`,
  `docs/progress/mesures-hud-captures.md`.
- **Fichiers interdits** : tout le reste (code `crates/**`, `tools/**`,
  `docs/prompts/**`, `docs/progress/tasks/**`, `docs/progress/board.md`,
  `AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`, `Cargo.*`, `.github/`, autres
  `research/**`, assets, captures, sauvegardes, secrets). Aucun texte
  `.LANG` ni image recopiés dans Git.
- **Critère de fin** : mesures documentées avec provenance et confiance,
  écarts client listés, `./dev agent check` vert, branche propre,
  `./dev agent finish` et SHA complet.
