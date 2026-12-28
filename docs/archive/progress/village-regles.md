# V1 — Remise du 26 décembre 2026

Branche `agent/village-regles`, base `0a72ff6a70f115f7880e5b26f9ac8a830934c88f`.

- [Règles ARM64](../../../research/26-village-rules.md) et correction de
  `research/07-amz-data.md`. Grille 98 × 98, parcelles 7 × 7, masques,
  recherche par colonne et deux clés de tri pour cinq classes. Le cache
  local déclenche le repli du lecteur de tuiles dans le chemin analysé.
- `crates/reborn-core/src/village.rs` reçoit dimensions, mots de grille,
  masques, limite résolue et paramètres de projection. Aucun appel au temps,
  au rendu ou au cache. Le classement des candidats borne le parcours
  à la grille et reproduit les priorités des sondes natives.
- `crates/reborn-core/tests/village.rs` importe le module par chemin car
  `lib.rs` est hors périmètre. Huit tests synthétiques dont une comparaison
  sur 64 occupations × 24 origines × 4 limites, les bords, le recouvrement,
  les surcharges, les clés signées et les égalités.

## Commandes et résultats

- `./dev agent status`, `./dev agent conflicts --mine` (aucun chevauchement).
- `cp -a /tmp/ghidra_proj "$privé/proj"` dans un dossier temporaire unique.
  Seuls les verrous copiés ont été retirés. `bash tools/agent.sh env`
  puis `analyzeHeadless "$privé/proj" iav -process -noanalysis -readOnly`
  avec `-scriptPath "$PWD/tools/ghidra"` et les scripts Info, FindStr,
  ListFns, DecompAt, DecompXrefs. Contrôle ELF par llvm-objdump et
  lecture des relocations. Aucun extrait binaire ni journal versionné.
- `bash tools/agent.sh env cargo test --locked -p reborn-core` réussi
  (10 tests existants et 8 nouveaux). `./dev agent check` réussi,
  17 tests Python inclus. Avertissements Cargo et Clippy hors lot.
- Remise via `./dev agent finish`, SHA communiqué au coordinateur.

## Intégration et limites

Exporter `pub mod village;` dans la racine de la crate lors de l'intégration
et remplacer l'import par chemin par celui de la bibliothèque. Aucun
branchement client dans ce lot. Le contrôle des cases est distinct des
préconditions propres à chaque objet. Pour la suite, confronter les
placements aux captures Android, tracer l'ordre entre couches et vérifier
la conversion des coordonnées des anciens fichiers. La graine du repli
terrain et les autres méthodes virtuelles n'ont pas été validées.
