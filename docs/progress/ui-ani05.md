# ANI05 · agent/ui-lot-ecrans-monde

Base commune bdc80975bfdcb7a7863b254fca6d4e08b3fec800. Périmètre `crates/reborn-app/src/main.rs` et cette note.

Boucle village après VillageClocks::sync, données de Nursery et placements courants (22, 32, 37). NurseryArrival observe le détail, libération du même nid et croissance de la même espèce avec une seule nouvelle position. La variante déclarée joue un cycle puis close_panel rend le village. Convention client, confiance limitée sur le lien espèce et animation. Aucune écriture de gameplay. Test synthétique à horloge injectée, un ajout fourni par la simulation de test, pose 1 et déplacement (4,0) avec inversion, fin après trois ticks ou interruption, retour en boucle puis deux occupants après rechargement sans répétition. Confiance élevée sur ce scénario. Le cœur ne publie pas encore de placement depuis le nid, donc parcours réel non démontré. Prochain contrôle NUR06 avec événement de placement identifié et variante confirmée. Aucun délai déduit du champ opaque.

Vérification synthétique en profil isolé, sans cache ni capture, avec `bash tools/agent.sh env cargo test --locked -p reborn-app ani05`. Contrôles communs du lot consignés dans la remise finale.

Le cas négatif vérifie aussi qu’une autre espèce ou une arrivée tardive ne déclenche rien. Bilan commun des six fiches sur le code livré, avant commit final, avec profil isolé. `cargo test --locked -p reborn-app` via agent.sh env a réussi (352 réussis, un ignoré), ainsi que `./dev build`, `./dev smoke` (atlas synthétique, mode 0, 120 images) et `./dev agent check` (tools/check.sh, tests Rust et 143 tests Python, avertissements Clippy). Le smoke ne parcourt pas les panneaux. Aucune capture ni session Ghidra.
