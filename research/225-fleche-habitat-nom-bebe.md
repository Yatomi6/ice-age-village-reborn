# 225 · flèche de l'habitat et nom du bébé (lot `fleche-habitat-nom-bebe`)

- **Nom du bébé (fait)** : `21_001` porte pour chaque élément une clé localisée
  `loc_key` (`crates/reborn-formats/src/tables.rs:300`). La clé du modèle
  `ani_sloth` est `ElementName_Ani_Sloth`, présente dans
  `lang/22.pak_000.bin` (valeur « Sloth » ; clés voisines `ElementName_Ani_Sloth2`
  à `Sloth6`). `companion.rs` affichait `model.name` brut → corrigé par
  `species_label(lang, &model.loc_key)`, sans repli (clé absente = panneau non
  construit, comme `title`). Test `species_label_is_the_localized_element_name`.
- **Flèche orange (NON fait, relais)** : `0x006fab30` n'existe pas comme fonction
  dans le dump (`grep -n 6fab30 ~/tmp/reborn-exports/all.txt` → rien, `cases.py`
  → « aucune fonction à 0x006fab30 »). Pistes établies : la flèche animée du
  tutoriel est une animation de `24_004` (anims 50/52 pour les pas 0/1 de P0,
  anim 51 pour P6 fiche 3, research/80) dessinée par `hud::draw_consigne` avec
  `source: Option<Vec2>` (pas Animal = `006faf54`). Il reste à décider, captures
  en main, si la flèche de l'étape `guide6 == 1` est cette animation ancrée sur
  la position écran de l'habitat (`Projection::guide_to_habitat`) ou une flèche
  distincte non encore trouvée : aucun ancrage n'est inventé ici.
