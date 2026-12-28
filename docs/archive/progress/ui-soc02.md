# SOC02 · agent/ui-lot-ecrans-monde

Base commune bdc80975bfdcb7a7863b254fca6d4e08b3fec800. Périmètre `crates/reborn-app/src/scene_ui.rs` et cette note.

SOC01 et notes 64–65, confiance élevée côté client. Aucun appelant social dans le catalogue. Le HUD continue d’ouvrir les succès. `friends::page(&[Profile], usize, NonZeroUsize)` conserve ordre, rang, avatar et dernier état connu sans inférer une présence. Trois profils fictifs donnent 2 puis 1 ligne, hors plage et vide donnent zéro. `Profile::label` borne le nom allemand à 80 px synthétiques et accepte un substitut localisé. Aucun format persistant supposé. À intégrer par C65 après définition de la route, appeler page dans le rendu du panneau social et vérifier changement de page, retour et avatar absent. Aucun écran accessible ni service testé.

Vérification synthétique en profil isolé, sans cache ni capture, avec `bash tools/agent.sh env cargo test --locked -p reborn-app soc02`. Contrôles communs du lot consignés dans la remise finale.
