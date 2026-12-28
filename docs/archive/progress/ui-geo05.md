# GEO05 · agent/ui-lot-ecrans-monde

Base commune bdc80975bfdcb7a7863b254fca6d4e08b3fec800. Périmètre `crates/reborn-app/src/ui_reborn.rs` et cette note.

`Navigation` (65) réinitialisait aussi le focus du parent. Chaque fenêtre conserve désormais ses détails et chaque niveau sa sélection. Test boutique → fiche → confirmation, retours vers 1 puis 4 puis aucun focus, deux relâchements consommés et village bloqué jusqu’au dernier retour. Confiance élevée sur le modèle. Pas de changement géométrique. La boucle principale conserve ses gardes propres. Intégrateur, appeler `Navigation::back(&mut self) -> Back` sur Échap avant routage monde et vérifier le même parcours en session, avec validation des indices si la liste change.

Vérification synthétique en profil isolé, sans cache ni capture, avec `bash tools/agent.sh env cargo test --locked -p reborn-app ui_reborn::`. Contrôles communs du lot consignés dans la remise finale.
