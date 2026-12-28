# VIL05 — remise du lot village

Base du lot `492b872a0b85ec11d08c7b52f4d99d57666f349a`, branche
`agent/ui-lot-vil03-vil04-vil05-ani02-ani03`. Modification de
`crates/reborn-app/src/main.rs` et de cette note. Références communes, recherches 32, 37 et 75.

La sélection était dessinée en dernier et le clic privilégiait la distance.
Dans la boucle village, village_order trie les placements (habitants,
arbres et habitats inclus) par somme des coordonnées, abscisse et clé.
Le rang devient profondeur et la teinte est appliquée sur place. Les deux
extrémités du clic appellent front_object_hit en ordre inverse dans le rayon
existant. Les bulles gardent leur priorité.

overlapping_anchors_pick_the_last_drawn_in_both_orders confirme six cas
synthétiques, diagonale, profondeur distincte et même ancre, chacun inversé.
La clé b arrive en dernier et gagne le clic dans les six cas. Confiance
élevée sur le classement client. Convention locale pour les égalités, sans
preuve native (recherche 26). Le coordinateur pourra vérifier les masques
opaques et les ressources absentes, hors du test par rayon. Deux objets de
même nom au même point restent indiscernables.

Contrôle isolé sans cache requis, `bash tools/agent.sh env cargo test --locked -p reborn-app`.
278 réussis, un ignoré.
