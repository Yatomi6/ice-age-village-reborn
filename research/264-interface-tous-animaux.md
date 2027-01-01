# 264 · Interface complète pour tous les animaux (problème L)

Sources : `~/tmp/reborn-exports/all.txt` (hors dépôt), cache
`/var/tmp/reborn-p55.qVWSpREh` (`tables/21_001.bin`, `tables/21_002.bin`,
`lang/22.pak_000.bin`), `research/98-compagnon-p6.md`, `research/204`,
`research/238`.

## État constaté

`hud.rs::load` cherchait le modèle de la fiche P6 par son nom en dur
(`models.iter().find(|m| m.name == "ani_sloth")`) : la fiche de l'habitat
(nom localisé, vignette, rendement, boutons) n'existait donc que pour le
paresseux du tutoriel, et restait la fiche du paresseux pour tout autre
habitat sélectionné.

## Source de la fiche

- `Panel::load` (`19_006` panneau 6, `19_007` panneau 7) est déjà générique :
  titre = `loc_key` du modèle (`species_label`, `getLangString`), vignette
  fiche 14 = archive `v12c` et animation `v12e` (recherche 98 §P1), rendement
  fiche 16 = `ints[4]` + bonus de décoration (`FUN_00572dbc`), prix fiche 13 =
  membre de famille (`FirstFamily::prices()[1]`, soit `family_member_price`
  sur `21_002`).
- `21_001` porte les 217 animaux (`type 0`), dont 32 noms `ani_dlc*` et 127
  `ani_up*` ; `loc_key` vaut `ElementName_Ani_*` pour chacun (vérifié dans
  `lang/22.pak_000.bin` et `22.pak_001.bin`).
- `21_002` donne une offre pour 209 des 217 animaux (monnaie `flags` 0, 1 ou
  3). Les 8 autres (`ani_rattlersaurus`, `ani_longdan_tiger`,
  `ani_stagmoose`, `ani_up19*`…) n'ont aucune offre : aucun prix n'est
  affiché pour eux (UNKNOWNS U078).

## Ce qui est implémenté

- `FirstFamily::species()` remplace la chaîne en dur : l'espèce du tutoriel
  reste celle de l'offre `21_002` que `FirstFamily::from_market` accepte.
- `Habitat::set_panel_species(species)` (appelée après un `pick` réussi)
  recharge la fiche P6 pour l'espèce de l'habitat sélectionné, à partir du
  modèle `21_001` de ce nom. Le prix de la fiche 13 est recalculé par
  `species_price` : `effective_shop_price` + `family_member_price` avec les
  remises `21_000` 798..800 — la formule exacte de
  `FirstFamily::prices()[1]` (le prix du paresseux est inchangé).
- `Panel::price` devient optionnel : un animal sans offre garde sa fiche, sans
  prix.
- `Panel::picture` devient optionnel : quand l'archive `v12c` du modèle ne
  résout pas ses frames (voir ci-dessous), la fiche garde nom, rendement et
  boutons au lieu de disparaître.

## Vignette : limites du lecteur de sprites

Sur les 217 animaux, `picture_frame_and_rect` ne résout l'animation `v12e`
que pour 26 d'entre eux. Pour les autres, les fmodules des frames visées
portent un indice de module hors table (`fmodule_index` = 1023 alors que
l'archive n'en compte que 5 à 66) : les meta `48_001`, `54_003`, `56_002` du
cache rendent par exemple `modules 6` et des `Module` absents
(`Option::None` dans `parse_bsprite_header`). Le lecteur de bsprite de
`reborn-formats` reste donc incomplet pour ces archives ; c'est un travail de
format, hors de ce lot (UNKNOWNS U077).

## Tests

- `companion::tests::p6_se_charge_pour_une_base_une_dlc_et_une_up`
  (`#[ignore]`, cache privé) : `ani_sloth` (base), `ani_dlc11tiger_orange`
  (DLC), `ani_up10archaeopteryx_blue` (UP) — espèce, titre localisé, rendement,
  fiche P7 ; puis les **217** animaux de `21_001` chargent tous leur fiche.
  Exécution : `REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh cargo test
  --locked -p reborn-app -- --ignored p6_se_charge_pour` sur un écran virtuel.

## Limites

- La nurserie (`NurseryPanel`) garde le titre de la première espèce chargée.
- Les 191 vignettes non résolues restent vides tant que le lecteur bsprite
  n'est pas complété.
