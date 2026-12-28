# EXT01 · agent/ui-lot-ecrans-monde

Base commune bdc80975bfdcb7a7863b254fca6d4e08b3fec800. Périmètre `crates/reborn-app/src/scene_ui.rs` et cette note.

`run_client` refuse zéro atlas via `needs_recovery`, puis monde ou session absents via `startup_ready` hors visionneuse (65). Test aux quatre formats de la fiche, boutons disjoints, clic Réessayer, priorité Échap puis chargement → titre → village après disponibilité. Confiance élevée sur ces fonctions. `recovery_empty_partial_ready_and_input` couvre aussi une chaîne longue. Limite réelle hors périmètre, `recovery_labels` renvoie trois points d’interrogation sans langue. Intégrateur, prévoir des libellés de secours dans `recovery_labels(&Path, bool) -> [String; 3]` avant `draw_recovery` et vérifier la compréhension sans cache. Pas de rechargement graphique automatisé.

Vérification synthétique en profil isolé, sans cache ni capture, avec `bash tools/agent.sh env cargo test --locked -p reborn-app ext01`. Contrôles communs du lot consignés dans la remise finale.
