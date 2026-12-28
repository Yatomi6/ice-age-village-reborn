# C20 — Intégration du HUD, 27 décembre 2026

Branche `agent/integration-hud`, base `79e9ae5abed1af6eee773434da209ed38fae5fe2`.
Prompt et fiche lus sur main. Aucun changement de main.rs, du moteur ou du cache.
Sources dans [C19](../../../research/63-hud-code.md), adresses et confiance dans le code.

## Réalisation

- `crates/reborn-app/src/ui_reborn.rs` centralise l’ombre logique noire (+1,+1) à un tiers de l’intensité, avant le texte centré. Repli MessageHUD_Name puis sept scalaires Unicode et trois points si nécessaire. Police existante 1_000 pour les indices internes non appariés 0x51b/51d/51e/51f. Fondu UI[a00] non câblé.
- Le pied conserve sa position, à confirmer pour les fiches 9/8. Le rapport fourni par la progression reste borné dans la barre. Largeur et pourcentage tronqués avant projection, texte décalé de (+5,+2) depuis les demi-dimensions tronquées, masqué au niveau 1 et au niveau 2 à 0 %.
- GOALS et STUFF utilisent les clés HUD. Échelle 0,7 de GOALS selon la consigne C20. Le code accepte les ajustements de largeur C=12 et de plafond C=6, sans déduire C de la langue. Compteur de quêtes conservé (association M). Les deux + ouvrent la boutique sans attribuer de mode par devise (M).
- `crates/reborn-app/src/scene_ui.rs` partage les cinq clés et destinations avec le dessin. Ordre confirmé sur #5, après consultation de #1, #5 et #21 dans le dossier screenshots du dépôt principal. Boutique, nurserie, collections, succès, options. **Social non implémenté (C12)**, le quatrième bouton conserve les succès.
- La boîte visuelle remplace la fiche 57 pour le découpage. Focus et infobulle externes après restauration. Les marges ±2 et l’extension horizontale de 10 de chaque côté (branche statique non vérifiée sur l’original) sont communes au survol, au clic et à l’exclusion du monde. Partage à mi-distance lorsque les marges verticales se croisent. Priorité inverse et activation sur appui du client conservées.
- Six tests ajoutés dans les deux fichiers. Seul autre fichier modifié, cette note.

## Vérification

Commandes sous `bash tools/agent.sh env` dans le worktree isolé.

- `cargo test --locked -p reborn-app hud_` puis `cargo test -p reborn-app --locked` (100 réussis sur la version finale).
- `rustfmt --edition 2021 --check` sur les deux modules, `./dev build`, `./dev build --release`, `./dev smoke` (120 images synthétiques), `./dev agent check` (bash tools/check.sh, tests workspace, Clippy avec avertissements, 142 tests infra) réussis.
- Client release sur écran virtuel Xvnc, rendu logiciel, REBORN_MODE=2, audio coupé, ~/iav-cache en lecture seule. Captures dans `/home/yatomi/tmp/c20/` hors Git, `avant.png` et `apres.png` à 1280×720, `avant938.png` et `apres938.png` à 938×522. Comparaison du pseudo de repli tronqué, ombres, boutons, badge et pied. Correction du centrage des infobulles après inspection. `actions.png` montre les cinq survols. Les cinq clics à x=859 à 938×522 dans la marge gauche ouvrent les destinations attendues (`clic*.png`). Au niveau 1, pourcentage absent comme prévu. Remplissage non nul, pourcentage visible et focus clavier vérifiés par tests uniquement.
- `./dev agent conflicts --mine` signale main.rs avec agent/menu-pause depuis l’ancêtre d29b0b0 (préexistant, hors diff C20). Vérifier le diff depuis 79e9ae5 et coordonner cette branche avant remise si le signalement persiste. Prochaine vérification visuelle avec un profil isolé au niveau supérieur et XP partielle.
