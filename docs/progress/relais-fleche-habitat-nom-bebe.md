# Relais · fleche-habitat-nom-bebe (flèche orange + nom localisé)

Source : [225](../../research/225-fleche-habitat-nom-bebe.md).

## Fait

- **Flèche orange du pas 1** : `006f6d24(UI+0x3b8, cible +0x68, direction 1,
  0, 0, 0, 0)` (ELF 0x5fab30) et table `01673110` = `[49, 52, 51, 50]` →
  animation **52** de `24_004`, ancrée sur la projection de l'habitat
  (`00869888`). `village::guide_target_arrow` + `hud::draw_guide_pointer`,
  visible seulement à `guide6 == 1`.
- **Nom affiché** : `loc_key` de `21_001` (`ElementName_Ani_Sloth`) au lieu de
  `ani_sloth`. Tests : 154 `loading::` verts.

## Ouvert

1. Le propriétaire attend « bébé paresseux » : aucune clé de ce type dans
   `.LANG` FR/EN, aucun gabarit dans le binaire, fiches type 7 de `19_030`
   vides → U047. La seule chaîne voisine est la tâche de quête
   `Quest_Task_Breeding1_Task1` (« Achète un bébé paresseux ») : à confirmer
   par le propriétaire avant de l'utiliser.
2. Points de [relais -3](relais-tuto-achat-bebe-3.md) inchangés (P30 type 7,
   dialogue `004e2fc8`, états 6-10).
