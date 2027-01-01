# 272 — Une pastille sur l'habitat : le clic agit sur elle, pas sur la fiche

Retour du propriétaire : « quand on clique sur l'habitat avec une pastille,
pièce, pomme, ou œuf, il ne faut pas que ça ouvre l'interface, mais que ça
actionne la pastille ».

## Ce qui était déjà établi

- **Pièce** (production prête) et **pomme** (nourrissage) : la pastille de
  `24_004` (`0070fa8c`, `0070fd9c`, animation `0x2e` ou `0x2f` selon le
  drapeau `feeding`) n'existe que lorsque `0073dba0` / `0070f1f4` rendent 0
  (research [130](130-production-prete.md)). Le clic libre sur l'objet prêt
  donne la priorité à la récolte `00710a04` / `0070df88` sur l'ouverture de
  la fiche (research [256](256-selection-village.md)) : le client le faisait
  déjà (`Projection::pick`, `ready` → `harvest`).
- **Œuf** : la pastille du nid est dessinée par `0070dbb8` / `0070e2fc` pour
  les états 3 (prêt) et 4 (expiré) seulement, et le clic sur la pastille
  elle-même appelait `00670e74` (naissance) ou ouvrait P30 (research
  [268](268-achats-bebes.md)). En revanche, un clic sur le **corps** de
  l'habitat porteur de cette pastille ouvrait la fiche P6.

## La règle appliquée

Le corps d'un habitat qui porte la pastille d'œuf reçoit le même traitement
que la production prête : le clic déclenche l'action de la pastille avant
toute sélection.

- `Projection::egg_slot(index)` : nid de la pastille d'œuf de l'objet, états 3
  et 4 (`egg_badge` ne la dessine que là).
- `Projection::pick` : le corps de l'objet est prenable si `ready` **ou**
  `egg_slot` ; l'objet retenu avec un œuf appelle `press_egg(slot)` — état 3
  → `start_hatch` (`00670e74`), état 4 → P30 — et **ne pose pas**
  `Edit::Selected`, donc la fiche P6 ne s'ouvre pas.

## Vérification

- Tests déterministes inchangés : `cargo test --locked -p reborn-app`
  (259 réussites, 26 ignorés).
- `village_egg_lifecycle` (Xvnc privé) : après la pastille prête,
  `scene.pick` sur le **corps** de l'habitat met `guide6` à `GUIDE6_HATCH` et
  laisse `selected_habitat()` à `None`.
- `harvest_journey` (pièce), `market_repurchase_with_three_members`,
  `probe_nursery_opens_with_first_egg_and_charges_once`,
  `market_tabs_capture` : inchangés, réussis.

## Limites

- La priorité de l'œuf sur la récolte quand un habitat porte les deux
  pastilles suit l'ordre d'affichage de `production_badge` (l'œuf d'abord) ;
  aucun cas rencontré ne les superpose.
- Essai du propriétaire à faire.
