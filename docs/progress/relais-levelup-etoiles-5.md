# Relais — `levelup-etoiles-5`

[Mesure et sources](../../research/208-levelup-etoiles-5.md).

Le lot -4 concluait « aucune capture ». Le propriétaire en a fourni une
(30 décembre) : **elle contredit le modèle**, et la capture prime.

## Mesure (zone utile 1863 × 1048, `x 25..1888`)

- panneau, bordure blanche comprise : `x 230..1684`, `y 364..1016` →
  **78,05 % × 62,21 %**, ancré en bas (haut à 34,73 %) — le modèle annonçait
  81,56 % × 92,34 % centré, soit **30 points de hauteur en trop** ;
- l'intérieur du panneau est **bleu `(65,162,223)`** sur 1424 × 605 : la table
  `19_011` n'en porte aucun, l'émetteur est une inconnue ;
- titre `LEVEL` + chiffre : `x 565..1127` / `x 1248..1349`, `y 217..335`,
  bloc centré à 50,03 % ;
- bouton vert `CONTINUE` : 396 × 105, centré à 49,89 % ; 5 cartes blanches de
  178 × 166 au pas de 202 px ;
- **2** étincelles blanches à quatre branches, pas onze.

## Changements

`crates/reborn-app/src/loading/level_up.rs` uniquement : paragraphe de mesure
en tête de module, constantes `MEASURED_PANEL`, `MEASURED_BLUE_FILL`,
`MEASURED_TITLE`, `MEASURED_CONTINUE`, `MEASURED_CARDS`, `MEASURED_SPARKLES`
(provenance « mesure, ± 0,3 % »), et deux tests déterministes
(`tests_mesure_capture`) qui figent la mesure et donc **cassent** si le modèle
revient à l'ancienne géométrie. Aucun dessin n'est modifié : la frame bleue
n'étant pas sourcée, on ne l'invente pas.

`cargo test --locked -p reborn-app level_up` : 26 passés, 0 échec.

## UNKNOWNS à ajouter

- **U-nouveau** — fond bleu `(65,162,223)` du panneau `0xb` : 1424 × 605 mesuré,
  aucun émetteur dans `19_011` ni dans le dump.
- **U-nouveau** — bordure blanche arrondie du panneau (1455 × 652 hors tout) :
  ni sprite ni fiche identifiés.
- **U-nouveau** — planche des cartes de déblocage (5 cartes de 178 × 166, pas de
  202 px) : `28_002` frame 183 reste non vérifiée sur la capture.
- **U-nouveau** — les étincelles visibles sont 2, pas les 11 fiches 62–72 ;
  origine des deux grosses étincelles blanches non trouvée.
