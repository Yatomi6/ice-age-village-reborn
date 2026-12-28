# ANI02 — remise du lot village

Base du lot `492b872a0b85ec11d08c7b52f4d99d57666f349a`, branche
`agent/ui-lot-vil03-vil04-vil05-ani02-ani03`. Modification de
`crates/reborn-app/src/main.rs` et de cette note. Références communes, recherches 32, 37 et 75.

En mode village, VillageClocks::sync reçoit le temps monotone en ms et
l'état de pause. La boucle envoie à compose l'âge de chaque placement au
lieu du temps global ou de zéro. La clé nom et coordonnées provient du profil.
Le tableau est rapproché après retrait, sans dépendance à la projection.

resident_phases_survive_camera_pause_and_removal crée deux placements à
100 et 105 ms, mesure 5 et 0 ms, puis conserve 4 ms après pause et retrait.
La pose 1 donne (2,-1) puis (12,6) après translation et zoom, drapeau 1,
sans fin de boucle finie. Retour au rang 0 à 8 ms puis recréation à zéro.
Confiance élevée sur ce test. Limites à revoir avec ANI04, un déplacement
de cellule change la clé et des doublons exacts suivent leur rang. Aucun
identifiant persistant ou événement de pose supplémentaire dans le cœur.

Contrôle isolé sans cache requis, `bash tools/agent.sh env cargo test --locked -p reborn-app`.
279 réussis, un ignoré.
