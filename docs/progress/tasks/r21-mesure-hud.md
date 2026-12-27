# R21 — Outil de mesure du HUD à partir des captures originales

- **Identifiant** : R21 (worktree `agent/mesure-hud`) — attribuée à **FreePi**
  le 27 décembre 2026.
- **Objectif** : fournir un outil local, sans dépendance externe, pour mesurer
  le HUD du village sur les captures originales et suivre l'alignement du HUD
  Reborn (C18) :
  - `tools/ui_hud_measure.py` (Python 3 standard uniquement) : lit un PNG
    original (captures locales ou futures captures adb passées en argument),
    décode les pixels, détecte/mesure les régions du HUD (barre supérieure,
    niveau/avatar, VIP, pastilles pièces/glands, boutons `+`, menu, GOALS,
    STUFF, colonne d'actions, zoom/plein écran, pied XP) et sort pixels, % de
    l'image, couleurs dominantes et boîtes ; accepte une capture Reborn pour
    produire un écart de géométrie ; ne copie aucune image ;
  - tests synthétiques `tools/test_infra_hud_measure.py` (PNG générés en
    mémoire/dossier temporaire privé : rectangles colorés, fond uni, image
    absente, taille invalide, déterminisme, absence de dépendance au cache) ;
  - document `docs/design/ui-reborn-hud-mesures.md` : mesures des captures
    #1/#5 (hiver) et #21 (jungle), comparaison avec le `HudLayout` actuel,
    valeurs candidates pour C18, limites et points à confirmer ;
  - note `docs/progress/mesure-hud.md` : résultat, commandes, tests, limites.
- **Priorité** : P2
- **Dépendances** : R20 intégrée, C17 intégrée, captures locales hors dépôt.
  **Sans Rust, sans lancement du jeu, sans adb, sans Ghidra.**
- **Fichiers autorisés** : `tools/ui_hud_measure.py`,
  `tools/test_infra_hud_measure.py`, `docs/design/ui-reborn-hud-mesures.md`,
  `docs/progress/mesure-hud.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.*` racine,
  `.github/`, `tools/check.sh`, `crates/**`, `docs/progress/board.md`, autres
  docs/tools, assets, captures, sauvegardes, secrets.
- **Critère de fin** : outil + tests verts, mesures reproductibles documentées,
  `./dev agent check` OK, `./dev agent finish` et SHA complet.
