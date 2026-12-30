# Relais · lot `hud-barre-haut-4` — HUD dès le niveau 1, agencement mesuré

## Fait

- **Étape 1 — barre visible au niveau 1.** `crates/reborn-app/src/loading/hud.rs` :
  `BAR_FIRST_LEVEL` passe de 2 à 1, la condition de niveau étant réfutée par le
  lot `hud-barre-haut-3` (`FUN_004b4e48`/`FUN_004b4ba0` vident `UI+0x8e0` et
  annulent des travaux asynchrones ; ils ne retirent aucune fiche de P0). Le
  commentaire qui justifiait `level >= 2` est remplacé par cette réfutation, et
  le bloc de peinture note que la visibilité vient du mot 10 du blob de
  `19_000` (`BAR_ROWS` porte les dix fiches visibles du groupe 103).
- **Test** : `the_top_bar_shows_from_level_two` devient
  `the_top_bar_shows_from_level_one` et vérifie `bar_visible(1)` puis
  `bar_visible(2)` ; les assertions de translation (`bar_position` racine 7,
  glissade `x·w/960 − x`) sont conservées.
- **Note** : `research/203-hud-barre-haut-4.md` (5 lignes).
- Commande de travail : `cargo test --locked -p reborn-app hud` →
  **58 passed, 0 failed, 2 ignored**.
- Aucun autre fichier du dépôt modifié ; aucune position, aucun texte inventé.

## Étape 2 — agencement : bloquée faute de capture

Aucune capture de l'original montrant la barre du village n'a été trouvée dans
les deux emplacements indiqués :

- `screenshots/` à la racine : quatre captures Waydroid du 30 décembre ; deux
  montrent l'écran boutique `SHOP` (`screenshot-2026-12-30_17-29-27-waydroid.png`
  et `..._18-15-39-waydroid.png`) avec la **barre de portefeuille de P19**
  (5 000 pièces, 20 glands, 0 cœur, trois boutons « + »), pas la barre de P0 ;
  `..._18-05-01` est l'écran titre, `..._21-10-22` est le dialogue de Sid.
- `~/Pictures/Screenshots/` : 280 fichiers, aucune capture de ce jeu.

Conséquence assumée : `bar_position`, `bar_amount_center` et l'ancre du groupe
(fiche 7) restent ceux du blob ; aucune correction d'ancre n'est faite sans
mesure. La comparaison pixel par pixel (plaque, étoile de niveau, deux montants,
bouton +, VIP, avatar) reste due sur une capture du village au niveau 2.

## Limites

- Le rendu réel n'est pas vérifié sous display (session graphique du
  propriétaire) : la barre dès le niveau 1 est prouvée par le test, pas par une
  capture du client.
- Le lecteur P0 de `FUN_0055e820` (bras type 7) reste non récupérable : les
  montants sont écrits au motif prouvé de P19 (research/98), U047.

## Entrées UNKNOWNS à ajouter (fichier partagé, non modifié par ce lot)

U041–U048 restent dues (lots précédents). Ce lot ajoute :

| id | Sujet | Contenu | Suite |
|---|---|---|---|
| U049 | HUD / barre, agencement mesuré | Aucune capture du village montrant la barre supérieure n'existe dans `screenshots/` (quatre captures du 30 décembre : écran titre, dialogue de Sid, et deux écrans `SHOP` dont la barre est celle de P19) ni dans `~/Pictures/Screenshots/`. Les positions relatives des six éléments (plaque `24_004` 269, étoile de niveau 92/229, montants 59/60, boutons +, plaque VIP `24_004` 159, avatar 93/94) ne sont donc pas mesurées contre le client, et l'écart d'agencement signalé par le propriétaire n'est pas localisé. | Faire une capture du village au niveau 2, mesurer chaque élément en px du canevas avec `magick`, comparer à `bar_position`/`bar_amount_center`. |
