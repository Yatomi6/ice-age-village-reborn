# 216 — Réplique de Sid : agencement mesuré et pointe de la flèche (lot `quete-dialogue-sid-9`)

1. **Mesure de la capture de l'original** (Waydroid, 1305 × 662 ; jeu à 640 de haut, facteur 1,034) : cadre blanc de la bulle 400..1299 × 50..439 ; bleu intérieur 427..1287 × 84..411 ; portrait de Sid 22..399 × 66..375 ; texte blanc 494..1184 × 160..274, trois lignes de 27 px de haut espacées de 44 px (`160..186`, `204..230`, `256..274`) ; bulle de quête 815..934 × 454..661 (corps ~170 px, la queue descend hors cadre) ; flèche jaune 818..935 × 454..599.
2. **La flèche** : elle ne se pose **pas** au-dessus de la bulle de quête. Sa pointe entre dans la bulle et tombe sur l'icône du nid, à 53 % de la hauteur de la bulle depuis le bord haut ; son sommet dépasse ce bord de ~16 px (454 contre 470). Planche `28_000`, animation 0 (inchangée, `UI+0x1758`), centre horizontal de la bulle (874,5 contre 876 mesuré).
3. **Correction** : `intro.rs` remplace `QUEST_ARROW_GAP = 0` par `QUEST_ARROW_TIP_RATIO = 0.53` et une fonction pure `quest_arrow_origin(anchor, height)` : pointe = `anchor.y + anchor.h * 0,53`, sommet = pointe − hauteur de l'image. Test déterministe `loading::intro::fleche_de_quete_tests::la_pointe_de_la_fleche_tombe_sur_le_nid` (ancrage, ratio et appartenance de la pointe à la bulle).
4. **Agencement du panneau** : le cadre, la bulle, la queue, le portrait et le bloc de texte P55 sortent déjà des enregistrements bsprite (`rows[1..10]`) et de la police `.LANG` ; la mesure ci-dessus les confirme (texte centré, interligne 44 px pour 27 px de glyphe) et ne donne **aucune** constante à corriger. Seule la flèche était hors source.
5. **Ordre d'affichage** : `hud.rs` n'ouvre la réplique qu'une fois la file P55 du second dialogue sans lignes (`SecondScreen::shows_lines`), mais `loading.rs` redessine la **première** file P55 (`self.intro.dialogue.draw`) **après** `hud.draw` : tant que cette file est ouverte, elle recouvre la réplique. Correction impossible ici (`loading.rs` interdit) — voir le relais.

## Correction du 1er janvier 2027 (lot `sid-dialogue-haut`)

La capture 1305 × 662 est un **recadrage** de la même résolution que la
capture complète 1914 × 1048 (`screenshot-2026-12-31_19-05-13-waydroid.png`,
décalage 79, 153) : le bleu strict du recadrage (`428..1251 × 85..353`) est
exactement celui de la complète (`507..1330 × 238..506`). Les boîtes §1
convertis avec 640/662 étaient donc fausses en bas (`bleu 84..411` au lieu de
84..353 ; `cadre 50..439` au lieu de 63..375). Mesures sur la complète,
unité 1048/640 = 1,6375 :

- cadre blanc `483..1354 × 216..528` px = `295..827 × 132..322` u, centre
  **227 u** (372 px) ;
- bleu `500..1336 × 230..514` px = `305..816 × 140..314` u, largeur 836 px
  = **510 u** : c'est le **remplissage** de la frame 58/60 (488 u à k = 1),
  pas le cadre (511 u) → `k = 0,436·w / 488`, et non `/ 511` ;
- texte `608..1232 × 313..427` px (3 lignes, interligne 44 px) ;
- portrait `101..478 × 219..528` px ; bulle de quête `~890..1010 × 653..815`
  px (haut ~399 u), flèche orange `~885..983 × 605..714` px (sommet ~369 u,
  soit 30 u au-dessus du haut de la bulle).
