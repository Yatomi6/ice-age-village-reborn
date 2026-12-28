# M1 — Mini-jeux et Dino World

- **Identifiant** : M1 (worktree `agent/mini-jeux`)
- **Objectif** : décompiler et documenter les mini-jeux originaux (Kung Fu Scrat,
  Sid's Egg Rescue) et le Dino World : déclenchement, règles, barèmes,
  récompenses, tables et écrans associés.
- **Priorité** : P1
- **Dépendances** : projet Ghidra (copie privée, lecture seule) ; tables
  `~/iav-cache/tables/` et `.LANG` en lecture seule.
- **Fichiers autorisés** : `research/28-mini-jeux-dino.md`,
  `docs/progress/mini-jeux.md`, `research/18-plan-decompilation-1to1.md`
  (mise à jour du plan uniquement).
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : fonctions et tables sourcées (adresse Ghidra +
  table), provenance et niveau de confiance indiqués, limites explicites.
- **Tests** : `./dev agent check` (documentation seule, pas de code).
- **Livrables** : `research/28-mini-jeux-dino.md`, note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
