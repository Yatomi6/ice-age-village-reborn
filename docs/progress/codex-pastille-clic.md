# Un clic sur un habitat à pastille agit sur la pastille

Voir [272](../../research/272-pastille-clic.md).

## Ce qui change

`Projection::pick` traite le corps d'un habitat porteur de la **pastille
d'œuf** (états 3 et 4, `0070dbb8`) comme la pastille elle-même : le clic
lance la naissance (`00670e74`) ou ouvre P30 pour un œuf expiré, sans
sélectionner l'habitat — donc sans ouvrir la fiche P6. Les pastilles de
**pièce** et de **pomme** gardaient déjà cette priorité (`ready` → récolte,
`00710a04`, research 256).

Fichiers : `loading/movement.rs` (`egg_slot`, corps prenable, `press_egg`),
`loading/eggs.rs` (`egg_slot`, `habitat_body_for_test`),
`loading/free_nursery.rs` (assertion dans `village_egg_lifecycle`),
`loading/harvest.rs` (appels `pick` avec `&mut hud`).

## Vérifications

- `cargo test --locked -p reborn-app` : 259 réussites, 26 ignorés.
- `village_egg_lifecycle` (Xvnc privé, `REBORN_P55_LANG=1`,
  `REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh`,
  `REBORN_TEST_CAPTURE=/tmp/oeuf.jV2uM1vN`) : `scene.pick` au centre du corps
  de l'habitat passé à l'état prêt met `guide6` à `GUIDE6_HATCH` et laisse
  `selected_habitat()` à `None`.
- `harvest_journey` (pastille pièce), `market_repurchase_with_three_members`,
  `probe_nursery_opens_with_first_egg_and_charges_once`,
  `market_tabs_capture` : réussis.

## Limites

- Aucun cas ne superpose une pastille d'œuf et une pastille de production ;
  l'ordre retenu (œuf d'abord) suit `production_badge`.
- Essai du propriétaire à faire. Aucune inconnue nouvelle.

Après intégration, lancer `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
