# W1 — Mini-jeux et Dino World dans `reborn-core`

- Base : `9c1705d` (`agent/mini-jeux-core`)
- Périmètre : `reborn-core/src/minigames.rs`, export dans `lib.rs`, règles
  d'implémentation ajoutées à `research/28-mini-jeux-dino.md`.
- Modèle : niveaux et barèmes fournis avec provenance/confiance, phases
  documentées de Kung Fu Scrat et bonus jackpot temporisé, plongée/résultats
  abstraits de Sid, scores/records déterministes, état de déblocage et visites
  de Dino World.
- Incertitudes préservées : réglages distants de Kung Fu Scrat inconnus ;
  physique/score/récompenses de Sid's Egg Rescue non étudiés ; prix anticipé de
  Dino World non confirmé (valeur wiki de confiance moyenne non encodée).
- Vérifications : `bash tools/agent.sh env cargo test --locked -p reborn-core`
  (39 tests, succès) ; `./dev agent check` (succès, dont 24 tests Python) ;
  `rustfmt --edition 2021 --check crates/reborn-core/src/minigames.rs` et
  `git diff --check` (succès).
- Note de formatage : `cargo fmt --all -- --check` relève aussi un formatage
  déjà différent dans `crates/reborn-app/src/main.rs`, hors périmètre ; aucun
  fichier hors liste autorisée n'a été modifié.
- Limites : le parseur de `21_018` et l'intégration aux sauvegardes n'entrent
  pas dans ce lot ; l'appelant doit transmettre les niveaux et les paiements
  résolus.
