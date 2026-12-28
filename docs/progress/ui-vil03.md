# VIL03 — remise du lot village

Base du lot `492b872a0b85ec11d08c7b52f4d99d57666f349a`, branche
`agent/ui-lot-vil03-vil04-vil05-ani02-ani03`. Modification de
`crates/reborn-app/src/main.rs` et de cette note. Références communes, recherches 32, 37 et 75.

Dans la boucle village, World::occupant_sprites résout désormais chaque nom
courant via World::resolve avant emprunt des atlas. Une clé nouvelle après
chargement pouvait manquer au cache prérempli. Le test
occupant_variants_follow_current_keys_and_survive_restore vérifie la jointure
FAU01 par nom avec 21_001 synthétique. Résultats attendus et obtenus sur la
même feuille, animation 2 puis 5, couple 5/5, restauration Game::from_save
5/5/absente/2. Confiance élevée pour les placements explicites.

Limite des recherches 26, 29 et de FAU01, Simulation::adopt alimente la
nurserie et le profil ne fournit aucun stade décodé par occupant. Le changement
de nom est simulé. Le coordinateur devra valider la source des membres d'un
même habitat avant de déduire une pose ou une apparition de ces octets.

Contrôle isolé sans cache requis, `bash tools/agent.sh env cargo test --locked -p reborn-app`.
277 réussis, un ignoré. ./dev build et ./dev smoke réussis en mode 0,
sans parcours d'adoption interactif.
