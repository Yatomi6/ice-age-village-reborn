# R4 — Export SVG déterministe des scènes `reborn-render`

- **Identifiant** : R4 (worktree `agent/rendu-svg`)
- **Objectif** : ajouter à `reborn-render` un export SVG déterministe des scènes
  composées (calques, textes Unicode/glyphes, poses BSPRITE, HUD, transitions)
  pour faciliter les revues visuelles et les comparaisons sans lancer le client.
- **Priorité** : P1
- **Dépendances** : `reborn-render` (R2), D2, U1 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-render/src/` (nouveaux modules/exports),
  tests `reborn-render`, `research/42-rendu-svg.md`,
  `docs/progress/rendu-svg.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : sortie SVG valide et déterministe, tests unitaires,
  aucune dépendance lourde, aucun asset propriétaire dans Git.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-render` ;
  `./dev agent check`.
- **Livrables** : code/tests + doc + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
