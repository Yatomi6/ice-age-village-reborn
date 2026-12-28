# S3 — Sauvegardes

Base `96a20df171b4a8cd19a2289e598e6b3cf5b5a3e0`, branche
`agent/sauvegardes-robustesse`. Contrat et limites dans
[research/47](../../../research/47-sauvegardes-robustesse.md).
Lecture initiale de S1, des codecs et de la reprise de simulation.

Les lecteurs bornent les compteurs avant allocation et refusent les entrées
incomplètes. Le checkpoint utilise les écritures contrôlées de carte et
quêtes pour éviter la troncature des longueurs et la perte d'éditions.
Tests ciblés isolés `cargo test --locked -p reborn-core -p reborn-formats`
réussis. Le test optionnel des captures a été relancé après le corpus.

## Remise

Fichiers de production dans `crates/reborn-formats/src/{save,collections,shop}.rs`
(parties sauvegarde) et `crates/reborn-core/src/simulation.rs` (checkpoint).
Corpus en mémoire dans `crates/reborn-formats/tests/save_robustness.rs`.
Aucune donnée locale ajoutée. Deux campagnes sur les mêmes 100 000 entrées,
quatre tests fixes, dont toutes les coupures des exemples obligatoires.

Commandes réussies avec le profil de branche (`bash tools/agent.sh env`
devant Cargo) :

- `REBORN_FUZZ_RUNS=100000 cargo test --locked -p reborn-formats --test save_robustness` (6 tests).
- `cargo test --locked -p reborn-formats --test save_captures -- --ignored`
  avec REBORN_CAPTURE_DIR sur cap1 puis cap2, en lecture seule (deux succès).
- `cargo test --workspace` (201 réussis, seul le test des captures ignoré).
- `REBORN_FUZZ_RUNS=100000 cargo test -p reborn-app fuzz_` (2 tests).
- `./dev agent check` (build, tests, Clippy avec avertissements préexistants,
  44 tests Python). Aucun chemin partagé selon `./dev agent conflicts --mine`.

Prochaine vérification pour l'intégrateur avant une écriture sur profil réel :
le démarrage dans `reborn-app/src/main.rs` utilise une liste vide si les
quêtes sont illisibles. Distinguer absence et rejet de version pour éviter
un écrasement ultérieur. Ce fichier est hors périmètre S3. Les captures
confirment uniquement les variantes observées, pas toutes les versions.
