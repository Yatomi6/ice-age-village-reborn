# R14 — Compléments de spécification UI Reborn (écrans secondaires)

- **Identifiant** : R14 (worktree `agent/spec-ui-ecrans`)
- **Objectif** : préciser, à partir des captures originales (lecture seule,
  `screenshots/` hors dépôt) et de `docs/design/ui-reborn.md`, la géométrie
  et les états des écrans secondaires que C10–C13 et C5–C7 devront construire :
  - boutique (onglets, grille, détail, confirmation d'achat) ; inventaire ;
    collections ; nurserie/élevage ; carte du monde/social ; mini-jeux et
    écran de résultat ; menu pause/options/langue/aide ; VIP/IAP/bonus
    quotidien ; statut/nom du village/dialogue ;
  - pour chaque zone : positions en % de la zone utile, tailles relatives,
    palette (tokens de `ui-reborn.md`), états (normal/survol/appui/focus/
    inactif), z-order, clavier/souris ;
  - écrans ou états non couverts par les captures : dits « à confirmer »,
    aucune valeur inventée.
- **Priorité** : P2 (aide les lots UI, ne les bloque pas).
- **Dépendances** : R12 intégrée.
- **Fichiers autorisés** : `docs/design/ui-reborn-ecrans.md` (nouveau),
  `docs/progress/spec-ui-ecrans.md` (nouveau).
- **Fichiers interdits** : code Rust, `crates/`, `Cargo.*`, `AGENTS.md`,
  `PROGRESS.md`, `docs/progress/board.md`, `.github/`, `tools/check.sh`,
  assets, sauvegardes, secrets.
- **Critère de fin** : note documentée, `bash tools/agent.sh env ./dev agent
  check` vert, `./dev agent finish` et SHA complet.
