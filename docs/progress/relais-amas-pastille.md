# Relais — amas de neige : pastille « pièce + montant »

Demande du propriétaire (2 janvier 2027), point **U** : « Pour les amas de
neige, il faut voir les ressources qu'ils rapportent avec le logo de la pièce
et le montant. »

## Montant

`clutter::next_tap_coins(reward, level, size)` reprend la règle exacte de
`FUN_00712240` (`FUN_006ed1a8` : niveau × 0x126 × facteur 0,9 / 1,3 / 1,5 pour
la dernière tape ; la pièce unique de `004e15ac(amas, 0, 1, 1, …)` pour une
tape partielle). `apply_tap` **et** `render_list` l'appellent : la pastille ne
peut pas diverger du crédit (`badge_amount_is_the_amount_the_tap_credits`).

## Dessin

- bulle + pièce d'or `24_004`, animation `0x2e`, aframe `(0, −34)`,
  `quest::SCALE = 1,0` : la pastille de récolte (`0070fd9c`) ;
- posée au sommet de la frame courante de `46_001` (bornes × `clutter::SCALE`
  × zoom) moins `PILE_BADGE_GAP` ;
- montant en police `1_001`, blanc, ombre noire à +1 px alpha 85 (`00714b4c`),
  centré sur la pièce, à droite de la bulle (`PILE_BADGE_TEXT_GAP`).

**Hors source (composition)** : `PILE_BADGE_GAP = 8` px, `PILE_BADGE_TEXT_GAP`
= 35 px, et le fait que l'original n'accroche aucune pastille à un amas (il
annonce la récompense au tap par `0084cc10`, non modélisé → **U119**). La
taille des amas (1..3, planche `46_001` anims 0/1/2) est inchangée : c'est la
croissance normale de l'amas, pas un défaut.

## Tests

`cargo test --locked -p reborn-app` : 348 passés, 39 ignorés ;
`the_pile_badge_sits_above_the_pile_top`,
`badge_amount_is_the_amount_the_tap_credits`. Capture :
`REBORN_TEST_CAPTURE=/tmp/amas-pastille2.png`, test `snow_piles_capture`.
