# 175 — Bulle de quête sur Sid : ancrage, dialogue, texte de P24

Lot `quete-bulle-sid-3`, worktree sur `main` = `84acc3d`. ELF
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF +
0x100000), cache local `/var/tmp/reborn-p55.qVWSpREh`.

## 1. Pourquoi la bulle est trop basse (établi)

- Animation 48 de `24_004` : aframe **159**, `frame` 70, offset
  **`(0, 0)`**, `time` 1, bornes `(−42, −100, 85 × 104)`, un fmodule
  (285) → module 43, image 85 × 104 à (1392, 124). **Aucun offset
  d'aframe** : l'hypothèse « offset d'aframe manquant » est écartée.
- Le décalage manquant est dans le **dessin du QuestNPC**, `0071e6bc`
  (ELF `0x61e79c`–`0x61e7c4`) :

  ```text
  61e79c  bl 0078baac             ; corps, image courante, rectangle 0 → rect
  61e7b0  ldur s0, [x29, #-0x4c]  ; rect.y
  61e7b4  fmul s1, s10, s11       ; (DAT_019ac320+0x38) × (UI+0x11e50)
  61e7bc  scvtf s0, s0
  61e7c0  fmul s0, s1, s0
  61e7c4  fadd s9, s9, s0         ; s9 = y de 0073c1b0
  ```

  Le corps, lui, est peint à `× 0,75` (`0071c050`, ELF `0x61c0d4`
  `fmov s1, #0.75`). Le décalage de la bulle n'a donc **pas** ce 0,75 :
  c'est `rect.y × monde × zoom`. La valeur `s10 × s11` est exactement
  l'échelle du monde que notre `screen()` projette déjà (`world_zoom`).
- Chiffre pour Sid : acteur 0, `SLOTS[0] = (5, true)` → `46_005`, anim
  d'arrêt 5/6, frame **41**, rectangle 0 = `(−17, −74, 29, 79)` →
  `rect.y = −74`. Au zoom 1,884 : **−139,4 px**. Le client pose la bulle
  au seul point projeté : elle est trop basse de **139 px** (son bord
  haut tombe à `y − 100` au lieu de `y − 239`). Le rectangle de clic
  (`0073cb08`) et l'icône (`34_001` anim 36, aframe 93 offset `(0, 0)`,
  fmodule `(−26, −25)`, bornes `−26, −25, 52 × 48`, point
  `(x, y − 52)`) suivent la même origine, donc le même lift.
- `quest::marker_lift(body_rect_y, world)` (nouveau, testé) porte la
  formule ; le branchement est dans `village.rs` (fichier d'un autre lot,
  voir le relais).

## 2. Le dialogue de Sid (établi ; correction hors périmètre)

- `0071f160` (clic bulle) → `006c89b0(..., 1, 0)` → `006f36cc` avec
  `loc_intro` et `MessageCashConfirmYes/Cancel` → `006f4ae8` ouvre P24.
  C'est le panneau P24 (19_024 / 19_008) que le client affiche déjà.
- `006c7be0` (lancé depuis `006c750c`, lui-même appelé par le niveau)
  appelle **aussi** `006c89b0` : le dialogue de la quête peut donc être
  ouvert par le jeu au moment de l'offre, sans clic. `006c9af0` garde
  `+0x52 = 1` (bulle armée) pendant ce temps (`006ca48c`).
- Le porteur ne doit plus bouger : `00499958` fait `0071ed54(acteur, 2)`
  puis `(0)` et `0071b7fc`, ce que le client fait (`focus_story_actor`),
  **mais** `village.rs` réactive ensuite tout porteur inactif dès que
  `quest_marker` est posé (`herd.activate(offer.actor, now)`), ce qui
  annule l'arrêt. À décrire pour l'intégrateur.

## 3. Le texte de P24 mal lisible (établi et corrigé)

- Géométrie vérifiée conforme : `0058997c` centre le bloc
  `titre + 32 + corps` avec `block = ligne × n + interligne × (n − 1)`
  (`0078f380`/`0078f350` = `+0x288`/`+0x274` de la police), soit 36 pour
  le titre (1 ligne, 1_003) et 77 pour le corps (3 lignes, 1_000) ; la
  zone centrée (608, 287) et l'intervalle de 32 sont ceux du client.
- Ce qui manquait : **l'ombre**. Titre (ELF `0x489a4c`) →
  `00542d64`, corps (ELF `0x489a78`) → `00543028`, bouton d'acceptation
  → `005e0050` : tous trois appellent `0078e550(0,0,0, police)` puis
  `0053f500` à `(x+1, y+1)` avec `alpha × 0,3333` avant la palette 0 et
  le texte à `(x, y)`. Le client peignait titre et corps sans ombre
  blanc sur le panneau bleu clair (`28_002` frame 48, rectangle plein
  `0xFF29ACFF` = (41, 172, 255)).
- Correctif : `Caption::paint` trace l'ombre pour `Plain` et `Button`
  (seule la variante `Task` de 006ce860 reste sans ombre).

## Limites

- Pas de capture de l'original : le chiffre du lift vient de l'assembleur
  et des données du cache, pas d'une mesure d'écran.
- Le moment exact où le jeu ouvre le dialogue de quête (`006c750c` /
  `006c7be0`) n'est pas daté (ordre avec `004e7784`).
