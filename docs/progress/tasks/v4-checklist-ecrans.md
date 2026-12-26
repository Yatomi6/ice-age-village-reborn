# V4 — Référentiel de conformité des écrans et checklist de validation

- **Identifiant** : V4 (worktree `agent/checklist-ecrans`)
- **Objectif** : produire un référentiel de validation écran par écran :
  inventaire des écrans attendus, éléments d'interface, transitions, textes,
  sons associés, méthode de capture/comparaison et checklist utilisable après
  R3.
- **Priorité** : P1
- **Dépendances** : captures V3, harnais H2, I1/U1 (fusionnés).
- **Fichiers autorisés** : `docs/validation/` (nouveaux fichiers),
  `research/44-checklist-ecrans.md`, `docs/progress/checklist-ecrans.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : checklist actionnable et sourcée, aucun asset
  propriétaire dans Git.
- **Tests** : `./dev agent check`.
- **Livrables** : docs + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
