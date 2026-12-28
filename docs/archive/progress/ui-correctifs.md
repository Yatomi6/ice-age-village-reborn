# Corrections UI du 28 décembre 2026

Base `9b7beec0a5e4438f81996ca5ba4cbd94f3645c29`, code `38a5763b7d964308db1c15c7ea63488d2a37b0b4`. Lot coordonné sur `agent/ui-correctifs`. Les autres worktrees restent inchangés. Pour les lots C54, C55 et monde, reprendre les changements ci-dessous lors de la prochaine intégration.

## R01 et R02 — HUD

- `ui_hud.rs`, `textures.rs`, `scene_ui.rs`, `main.rs`. Groupe haut centré sur la largeur excédentaire, menu ancré à droite, boutons et colonne alignés en bas même à 1024×768. Le calcul de hauteur minimale est une adaptation aux fenêtres étroites. Références [C27](../../../research/68-hud-1to1.md) et [C29](../../../research/69-hud-mesures-captures.md). Confiance moyenne sur les ancrages.
- Observation à 1168×730, précision approximative ±3 px. Les bords de la barre sont vers 45 et 1054 px (référence 46 et 1052). Centres des deux boutons de monnaie vers 831 et 1030 px (référence 830 et 1029). Le menu est encore quelques pixels plus à droite. La référence a une progression et une langue différentes.
- La plaque de substitution qui couvrait le compteur est retirée. La silhouette et la plaque VIP utilisent les modules 32 et 472 de l’atlas local 24_004 identifiés par inspection visuelle (M). La couronne est dessinée par le client. Le portrait personnalisé et le badge sous le portrait restent non vérifiés.
- F2 active les aides et leurs zones cliquables. Les touches moins, égal, F11, F9 et F10 restent accessibles dans le village. Le volet gauche affiche le titre actif et ouvre le journal. Ce raccourci provisoire remplace les répétitions sans destination. La liste illustrée des objectifs reste ouverte.

## R03 et R04 — Progression et fenêtres

- Le temps est injecté dans le fondu après gain. Le pas en millisecondes est une hypothèse du client. Vérification unitaire de deux gains, changement de niveau et retour au nom. Rejouer sur une progression réelle et vérifier la durée. Le nom localisé de repli bénéficie de la largeur disponible.
- La fenêtre initiale est celle de `ui_tutorial.rs`. Le premier diagnostic l’attribuait à tort aux quêtes. Les textes mesurés et la croix restent dans le cadre. Le tutoriel garde un fond assombri, les écrans complets masquent le HUD. `ui_text.rs` mesure les paragraphes pour le tutoriel, les quêtes, la nurserie et les détails de boutique. Revoir séparément les variantes de C54/C55/C59/C75.

## R05 et R06 — Recette

Voir [la matrice Linux](../validation/revue-parcours.md). `ui_menu.rs` enlève du dessin et de la navigation les actions sans libellé et compacte les rangées. `ui_shop.rs` et `ui_nursery.rs` réservent la largeur réelle des icônes de prix. L’inventaire vide affiche un compteur. Les écrans de statut et options utilisent des lignes centrées.

## RG1 — État des preuves

Aucune nouvelle décompilation. Le projet c27 est présent localement. Les correspondances de ressources 200–202, 500–501 et 903, la fiche 92, l’origine du portrait et le pas du fondu restent à confirmer. Les défauts de cadrage corrigés ici se reproduisaient dans le client seul. Dans le cache local, une prévisualisation de décoration référence un module hors limites sur son unique image. Le client signale désormais un aperçu manquant. Ne pas déduire une autre image à partir d’un index voisin.

## Vérifications

`cargo test --locked -p reborn-app` (265 réussites, un audit facultatif ignoré), `./dev build`, `./dev smoke` (120 images synthétiques), rustfmt sur les fichiers modifiés et contrôles Git. Des avertissements de compilation restent présents. Captures et profils hors Git. Prochaine vérification sur un profil de test peuplé, puis sur Android.
