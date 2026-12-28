# C19 — Décodage Ghidra des fonctions du HUD original

- **Identifiant** : C19 (worktree `agent/decodage-hud`) — attribuée à **Codex**
  le 27 décembre 2026.
- **Objectif** : décoder dans `libiceage.so` les fonctions du HUD du village
  pour produire une spécification exacte, avant toute modification du client :
  - copier un projet Ghidra existant (ex. `/home/yatomi/tmp/ghidra_proj_e7`)
    vers une copie privée **modifiable** hors dépôt (ex.
    `/home/yatomi/tmp/ghidra_proj_c19`) ; ne jamais modifier les projets
    d'origine ;
  - recréer les fonctions du bloc UI fusionné par Ghidra (FDE unique
    `0x45e820..0x4de9fc` ELF, `0x55e820..0x5de9fc` Ghidra, base `0x100000`)
    aux cibles des appels et des xréfs de chaînes, puis décompiler ;
  - identifier et documenter les fonctions du HUD : barre supérieure, badge
    niveau/avatar, VIP, pastilles pièces/glands, boutons `+`, bouton menu,
    GOALS + badge, STUFF, colonne d'actions droite, zoom ±/plein écran, pied
    XP, et gestion des états/entrées/clics associée ;
  - extraire les valeurs exactes : rectangles et ancrages, couleurs, IDs de
    textures/BSPRITE, tailles de police, marges, ordre de dessin (z-order),
    hitboxes, callbacks et conditions d'affichage ; consigner chaque valeur
    avec adresse Ghidra, provenance et confiance dans `research/63-hud-code.md` ;
  - lister explicitement les fonctions/zones non attribuées et pourquoi.
- **Priorité** : P0
- **Dépendances** : C17 intégrée ; R20/R21 disponibles ; **Ghidra exclusif**
  (aucun autre agent n'utilise Ghidra) ; `libiceage.so` dans
  `/home/yatomi/apks/iav_work/lib/arm64-v8a/` et projets privés dans
  `/home/yatomi/tmp/ghidra_proj_*` (hors dépôt).
- **Fichiers autorisés** : `research/63-hud-code.md`,
  `docs/progress/decodage-hud.md`, `tools/ghidra/**` (nouveaux scripts Ghidra
  uniquement si nécessaires).
- **Fichiers interdits** : `crates/**`, `AGENTS.md`, `PROGRESS.md`,
  `Cargo.*` racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, autres docs, assets, captures, sauvegardes,
  secrets, fichiers `.gpr`/projets Ghidra.
- **Critère de fin** : spécification HUD sourcée avec adresses et valeurs,
  limites explicites, branche propre, `./dev agent check` OK, `./dev agent
  finish` et SHA complet. **Aucune modification du client Rust dans cette
  tâche** : l'implémentation fera l'objet d'une tâche séparée.
