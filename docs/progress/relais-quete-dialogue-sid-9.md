# Relais · `quete-dialogue-sid-9` — flèche de la réplique de Sid, ancrage mesuré

## Fait
- **Mesure** de la capture de l'original (Waydroid 1305 × 662) : cadre de la bulle
  400..1299 × 50..439, bleu intérieur 427..1287 × 84..411, portrait 22..399 × 66..375,
  texte 494..1184 × 160..274 (3 lignes de 27 px, interligne 44 px), bulle de quête
  815..934 × 454..661, flèche 818..935 × 454..599. Table complète : `research/216`.
- **La flèche était mal ancrée** : elle se posait au-dessus de la bulle de quête
  (`QUEST_ARROW_GAP = 0`, pointe sur le bord haut). L'original la pose **dans** la bulle,
  pointe sur l'icône du nid, à **53 %** de sa hauteur ; son sommet dépasse le bord haut de
  ~16 px. `intro.rs` : `QUEST_ARROW_GAP` remplacé par `QUEST_ARROW_TIP_RATIO = 0.53` et
  `Dialogue::quest_arrow_origin(anchor, height)` (fonction pure, pointe =
  `anchor.y + anchor.h × 0,53`, sommet = pointe − hauteur de l'image).
- Planche et animation inchangées : `28_000`, animation 0 (`UI+0x1758`), centre horizontal
  de la bulle (874,5 mesuré 876).
- Test déterministe : `loading::intro::fleche_de_quete_tests::la_pointe_de_la_fleche_tombe_sur_le_nid`.

## Reste à faire (fichiers interdits à ce lot)
- **Ordre d'affichage, non résolu** : `hud.rs` n'ouvre la réplique qu'une fois la file P55
  du **second** dialogue sans lignes, mais `loading.rs` redessine la **première** file P55
  (`self.intro.dialogue.draw`, `loading.rs` fin de `draw`) **après** `hud.draw` : tant que
  cette file est ouverte, elle recouvre la réplique et la flèche. Deux corrections
  possibles, à trancher par une source : (a) `loading.rs` dessine la file P55 **avant**
  `hud.draw` ; (b) `loading.rs` ne dessine pas la première file pendant que la réplique
  `QuestGiver` est ouverte. Aucune adresse ne dit encore lequel des deux est l'original.
- `QUEST_ARROW_TIP_RATIO` est une **mesure, ± 8 px**, pas une source : l'adresse qui pose
  la flèche de quête (annotation `28_000` hors widget P55) n'est pas identifiée.
