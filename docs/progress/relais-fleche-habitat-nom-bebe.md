# Relais · fleche-habitat-nom-bebe (nom du bébé fait, flèche en relais)

Source : [225](../../research/225-fleche-habitat-nom-bebe.md).

## Fait

- **Nom du bébé** : le libellé d'action des états 2/3 de P6 (fiches 8/9) et de
  P30 n'est plus le nom brut du modèle (`ani_sloth`) mais la chaîne localisée
  de la clé `loc_key` de la table `21_001` — `ElementName_Ani_Sloth` pour
  `ani_sloth` (présente dans `lang/22.pak_000.bin`). Helper
  `companion::species_label`, aucun repli. Tests `loading::companion` : 153 ok.

## Reste à faire (budget épuisé)

1. **Flèche orange de l'habitat** (`guide6 == 1`) : `0x006fab30` n'est pas une
   fonction du dump. À trancher : réutiliser l'animation de flèche déjà dessinée
   par `hud::draw_consigne` (anim 51/52 de `24_004`, ancrage écran par
   `Projection::guide_to_habitat`) ou trouver l'animation propre au pas 6.
   N'ajouter la flèche qu'avec une source.
2. Les points ouverts de [relais -3](relais-tuto-achat-bebe-3.md) sont inchangés
   (fiches type 7 de P30, dialogue `004e2fc8`, états 6-10 du guidage).

## UNKNOWNS à ajouter (fichier partagé, non modifié ici)

- **U046** — flèche du pas `guide6 == 1` pointant l'habitat : planche,
  animation et ancrage non établis (`0x006fab30` absent du dump).
