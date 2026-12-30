# Tiroir P0 du tutoriel : cadenas Amis et nid vide

Sources : décompilation Ghidra de `004954b4`, `005e0850`, `00675070`
(`/var/tmp/reborn-out.txt`), table `19_000`, atlas `24_004`.

## Nid vide de la Nurserie (M2)

- `FUN_00675070` compte les trois emplacements de nurserie (`UI+0xc0..0xc8`)
  dont la valeur est `< 2` et renvoie `3` quand les trois sont `< 2`.
- `004954b4`, branche d'ouverture (lignes 229-275 du décompilé) :
  `FUN_00675070() == 3`, `UI+1200c == 0` (hors événement) et `UI+12002 == 0`
  → fiche 78 (`UI+0x270`) animation `0xe = 0x8e` (142) si `UI+11fe8 == 0`,
  sinon `0x91` (145).
- L'animation 142 de `24_004` (aframes 521..526) se termine sur la frame 605,
  qui contient le module 240 (nid vide `98x88 @831:439`) à la place du module
  243 (nid avec œuf, frame 50). C'est la frame affichée par le tiroir ouvert
  d'un profil neuf.
- La fiche 85 (Nurserie) reçoit aussi frame `0x146` (326) et variante `0x147`
  (327) ; 327 ajoute le module 42 (petit élément `12x33 @1644:284`).
- L'animation 144 (`0x90`) est la fermeture (retrait), pas l'ouverture.
- Implémenté : `DRAWER = 0x8e` dans `crates/reborn-app/src/loading/hud.rs`.

## Cadenas sur Amis (M1)

- Fiche 102 de `19_000` : `x=902, y=406`, frame 280, au-dessus de la fiche 99
  (Amis). La fiche 101 (`y=319`) est le même cadenas au-dessus de Collection.
- Frame 280 de `24_004` : un FModule `module=7`, `flags=0x40`. L'index compact
  (`fmodule_index`, research/05 et 32) vaut `7 | ((0x40 >> 6) << 8) = 263`,
  soit le module 263 : image du cadenas `70x80 @1133:439`.
- La visibilité des fiches 101/102 (`+0x14`) n'est pas posée dans la branche
  d'ouverture de `004954b4` (elle est remise à 0 à la fermeture). Le palier de
  déblocage connu est `SOCIAL` = niveau 6 dans `21_018` (`FUN_00526f88`,
  research/28 §5.1) : l'écran est verrouillé tant que le niveau du profil est
  inférieur à ce palier. Sur un profil neuf (niveau 1), Amis est verrouillé.
  La condition exacte (niveau ou autre indicateur) reste à confirmer par
  l'écriture native de `+0x14` ; confiance moyenne.
- Implémenté : lecture de `21_018` (`SOCIAL`) dans `Habitat::load`, dessin de
  la frame 280 sur la ligne 102 quand `niveau 1 < palier`.

## Position

- Les fiches 101/102 suivent le décalage horizontal de la colonne droite
  (`width - 960`), comme les fiches 78/79/82/87/90/86/84/100/98 ; vérifié à
  1280×720 : le cadenas est centré sur les skunks d'Amis.

## Limites

- La condition d'affichage du cadenas de la fiche 101 (Collection) n'est pas
  décodée ; elle reste masquée, comme sur la capture de référence du tutoriel.
- Les variantes appuyées des fiches 83/85/87/99/91 et la fiche 85 frame 326/327
  ne sont pas encore dessinées séparément : le tiroir reste composé par
  l'animation de la fiche 78.
