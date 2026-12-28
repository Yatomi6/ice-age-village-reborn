# QST02 · agent/ui-lot-ecrans-monde

Base commune bdc80975bfdcb7a7863b254fca6d4e08b3fec800. Périmètre `crates/reborn-app/src/ui_quests.rs` et cette note.

Le journal `draw_goals` lit les définitions dans l’ordre du QuestLog et recalcule `quest_status` pour chaque icône (12, 38). Après `leave_for_village`, `open` réutilisait un index périmé. Il retrouve maintenant le nom interne exact, indépendant de la traduction, puis la quête active en cas de disparition. Test sur dernière ligne passée active et déplacée de 1 à 0, puis remplacée à longueur constante, repli sur 1. Tests existants pour liste vide, verrouillage, achèvement et géométrie. Confiance élevée sur le retour du panneau dans main. Signatures inchangées, structure interne Clone sans Copy pour posséder le nom. Aucun tri dynamique pendant le dessin. Prochain contrôle en session sur un retour après progression.

Vérification synthétique en profil isolé, sans cache ni capture, avec `bash tools/agent.sh env cargo test --locked -p reborn-app ui_quests::`. Contrôles communs du lot consignés dans la remise finale.
