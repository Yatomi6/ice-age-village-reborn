> **Retiré le 1er janvier 2027** : la sélection au contour (problème K) a été annulée à la demande du propriétaire — seul le bonus de décoration (J) est conservé. Note gardée comme référence.

# 263 · Sélectionner au contour visible (problème K)

Sources : `~/tmp/reborn-exports/all.txt` (hors dépôt), `research/137`, `research/256`.
Aucune capture de l'original n'a été produite pour ce lot ; la règle vient du binaire.

## Ce que fait le binaire

- `0073c548` (ligne 511647 du dump) construit un **polygone au sol** avec les
  quatre coins de l'empreinte (`+0x13a` / `+0x13c` du modèle, largeur et
  hauteur en tuiles) puis appelle `007399fc` pour le test point-dans-polygone.
  C'était le seul test repris par le client (`guide_target_polygon`,
  `hit_animal`, `pick`).
- `0073beac–0073c094` donne le **rectangle écran d'une image d'élément** :
  point de pose projeté par `00869bcc`, plus les bornes de l'image (`0071c050`)
  multipliées par l'échelle de dessin (`zoom × 0,5 × facteur de feuille`).
  C'est l'empreinte **visible** de l'entité : le sprite tel qu'il est peint.
- `0073cb08` (ligne 511871) teste le clic sur « position du sprite + bornes de
  l'image », bornes comprises : `local_58 <= x <= local_50 && local_54 <= y <=
  local_4c`. Son seul appelant est `005522d0` (choix de l'élément sous le
  curseur), branche `+0x2ab != 0 && 0073cb08(...) != 0` — c'est la bulle de
  quête, mais la règle de test est la même que pour un corps.
- `0055e1c8` reste la règle de la **zone tactile d'une fiche bouton** : le
  rectangle 0 quand la frame porte des sous-rectangles (`0078bbfc` > 0), sinon
  ses bornes (`0078b830` / `0078b784`). Le client appliquait un **disque** à la
  croix de P19 (`disc_hit`) : c'est ce test qui est remplacé par le rectangle.

## Ce qui est implémenté

- `movement.rs::object_hit(polygon, visible, p)` : le clic sélectionne si le
  point tombe dans le polygone au sol (`0073c548`) **ou** dans le rectangle de
  l'image courante (`0073beac`). Utilisé par `pick` (habitat, décor, attraction)
  et par `hit_animal` (cible du tutoriel 6).
- `village.rs::visible_rect` calcule ce rectangle pour un `Placement` :
  `element_rect(pivot, bounds, zoom × obj.scale × sheet.factor)`, avec le même
  point de pose et la même échelle que `pick`.
- Dans `pick`, `ready` ne conditionne plus le test du corps : il ne décide plus
  que de la récolte (`00710a04` garde sa priorité quand la production est
  prête).
- `market.rs::close_hit` passe du disque au rectangle de la frame
  (`fiche_rect`), soit la zone tactile de `0055e1c8`. Vérifié sur le cache : la
  croix de P19 (fiche 82 de `19_019`, planche `202` → `28_002`, frame 102) a
  `rect_count = 0` et `bounds = (-31, -32, 63, 65)` — la règle rend donc les
  bornes, comme avant, mais sur tout le carré.
- La **bulle de quête** (`0073cb08`, `marker_rect`) et les boutons du HUD
  (`fiche_hit`, `0055e1c8`) ne changent pas : leurs tests restent identiques.

## Tests

- `movement::tests::le_clic_selectionne_sur_l_empreinte_visible` : habitat (sol
  en losange + sprite haut), décor 1 × 1, animal (rectangle de la bulle sans
  polygone) ; un point hors des deux empreintes ne sélectionne rien.
- `market::tests::la_zone_de_la_croix_est_le_rectangle_de_la_fiche` : bornes si
  la frame n'a pas de sous-rectangle, rectangle 0 sinon, décalage des
  rectangles entre frames, coin du rectangle cliquable.

## Limites

- Les marcheurs (animaux du village) n'ont pas encore de fiche : seul leur
  rectangle de bulle est testé, par `0073cb08` (`hud.quest_rect`).
- Le clic sur un objet en cours de déplacement garde la règle du geste
  (`0073d0ec` / `00497444`), inchangée.
