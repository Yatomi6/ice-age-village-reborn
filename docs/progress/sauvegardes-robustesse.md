# S3 — Sauvegardes

Base `96a20df171b4a8cd19a2289e598e6b3cf5b5a3e0`, branche
`agent/sauvegardes-robustesse`. Contrat et limites dans
[research/47](../../research/47-sauvegardes-robustesse.md).
Lecture initiale de S1, des codecs et de la reprise de simulation.

Les lecteurs bornent les compteurs avant allocation et refusent les entrées
incomplètes. Le checkpoint utilise les écritures contrôlées de carte et
quêtes pour éviter la troncature des longueurs et la perte d'éditions.
Tests ciblés isolés `cargo test --locked -p reborn-core -p reborn-formats`
réussis. Le test optionnel des captures sera relancé après le corpus.
