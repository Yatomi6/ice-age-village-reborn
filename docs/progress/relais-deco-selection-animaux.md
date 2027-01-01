# Bonus de décoration, sélection au contour, interface de tous les animaux

Branche `agent/deco-selection-animaux`, 1er janvier 2027. Problèmes **J**,
**K** et **L** de
[`problemes-2027-01-01.md`](problemes-2027-01-01.md).

| Sujet | Note | Adresses |
|---|---|---|
| J — bonus d'une décoration dans sa fiche (P7) | [265](../../research/265-bonus-decoration-fiche.md) | `005f28ec`, `005e0850` cas 7, clé `MarketDecoration_Desc_Line2`, `21_001` `ints[7]` (`+0x104`) |
| K — sélectionner au contour visible | [263](../../research/263-selection-contour.md) | `0073beac–0073c094`, `0073cb08`, `0073c548`, `0055e1c8` |
| L — interface complète pour tous les animaux | [264](../../research/264-interface-tous-animaux.md) | `21_001` (`loc_key`), `21_002`, `21_000` 798..800, `Panel::load` |

## Ce qui est implémenté

- **J** : `companion::decoration_bonus` construit `BONUS +%s%%`
  (`MarketDecoration_Desc_Line2`) avec `ints[7]` du modèle ; `draw_other`
  peint la ligne sur la fiche 11 de `19_007` (police des libellés, centrée).
  `Projection::selected_element` donne le modèle sélectionné.
- **K** : `movement::object_hit` accepte le polygone au sol **ou** le rectangle
  de l'image courante ; `pick` et `hit_animal` l'utilisent. `close_hit` de P19
  passe du disque au rectangle de la fiche (`0055e1c8`). La bulle de quête
  (`0073cb08`) et les boutons du HUD ne changent pas.
- **L** : la fiche P6 se charge pour l'espèce de l'habitat sélectionné
  (`Habitat::set_panel_species`, appelée après un `pick` réussi), avec le prix
  d'un membre de famille recalculé (`species_price`). `Panel::price` et
  `Panel::picture` sont optionnels : un animal sans offre garde sa fiche sans
  prix, un animal dont la vignette n'est pas résolue garde sa fiche sans image.

## Vérifications

- `cargo test --locked -p reborn-app` : 238 tests, 0 échec.
- `REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh cargo test --locked -p
  reborn-app -- --ignored p6_se_charge_pour` (écran virtuel) : les 217
  animaux de `21_001` chargent leur fiche P6, dont `ani_sloth` (base),
  `ani_dlc11tiger_orange` (DLC) et `ani_up10archaeopteryx_blue` (UP).
- Jeu lancé sur écran virtuel 1280 × 720 (`REBORN_P55_LANG=1
  REBORN_SAVE_ON=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`) : dialogue P55,
  tutoriel, village, fiche P30 et HUD s'affichent comme avant.
- Non vérifié à l'écran : la ligne « BONUS +%… » sur une décoration posée
  (le profil neuf n'en contient aucune) et le clic sur un habitat d'une autre
  espèce.

## UNKNOWNS ajoutées

U077 (vignette de la fiche 14 non résolue pour 191 des 217 animaux : lecteur
bsprite incomplet), U078 (prix absent pour 8 animaux sans offre `21_002`),
U079 (bonus affiché : `ints[7]` entier contre /10 du binaire).
