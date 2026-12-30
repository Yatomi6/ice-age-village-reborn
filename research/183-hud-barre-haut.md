# 183 — La barre supérieure du HUD (écart V5)

Note du lot `hud-barre-haut`. Dump `~/tmp/reborn-exports/all.txt`, cache local
`/var/tmp/reborn-p55.qVWSpREh` (hors dépôt).

## Ce qui allume la barre : `FUN_004b4e48` (0x4b4e48, dump l. 241181–241201)

Prédicat unique, vrai ⇒ **éléments de HUD retirés** par `FUN_004b4ba0`
(0x4b4ba0, l. 240996–241030) : il vide les bits de `UI+0x8e0` et appelle la
routine de retrait de chaque bit (`0048d4fc`, `004b4ebc`, `004b5024`,
`004b5114` sous `UI+0xf56==0`, `004b53b0`, `004b5494`, `004b55e0`).

```
if (UI+0x11ffa == 0 && UI+0xa33 == 0
 && (UI+0xa30 != 0 || (UI+0x3b8 != 0 && FUN_006f6844() & 1))
 && *(int *)(FUN_006430a0() + 0x954) < 1      // l. 241194
 && *(char *)(FUN_006430a0() + 0x959) == 0)   // l. 241195
   → retourne vrai
```

**La comparaison qui compte** : `*(int *)(profil + 0x954) < 1`. Le champ est
**0-basé** (niveau affiché − 1) : au niveau 1 affiché (`+0x954 == 0`) le
prédicat est vrai et le HUD est retiré ; au niveau 2 (`+0x954 == 1`) il est
faux et la barre reste. Recoupement avec l'essai du propriétaire : « après
l'achat du paresseux, après la montée au niveau deux » — l'achat donne l'XP
de sortie de tutoriel (`005269b8`/`004aca24`, test `exit_award…` de `hud.rs`)
et la montée au niveau 2 est exactement le franchissement de `+0x954 = 1`.

Second verrou, non modélisé dans le client : `UI+0xa33 == 0`. Ce drapeau du
tutoriel vaut `1` dès `FUN_0048c6b4` (l. 223850) et n'est remis à `0` que par
`FUN_00499b44` (0x499b44, l. 232125) quand `(param_2 & 1) != 0` (appelants avec
`1` : `00493de0` l. 228527, `004dcfd0` l. 261105, `004e2bd0` l. 263729,
`0050f44c` l. 273415, `00510870` l. 274106). Le terme reste ouvert (U029).
`UI+0xa36` n'a **aucune** écriture à 0 dans le dump : `1` en l. 223854, lu
seulement en négatif (l. 265901, 265949, 271583).

## Ce qu'elle contient : 19_000 fiches 0..4, parent 103

Relevé direct du blob (`19_000.bin`, 137 fiches, lecture des mots i16) :

| Fiche | Type | x, y | sprite, frame | rôle |
|---|---|---|---|---|
| 0 | 1 | 441, 0 | `24_004` frame 539 | fond de la barre |
| 1 | 1 | 619, 35 | `28_001` frame 35 | champ de montant 1 |
| 2 | 7 | 543, 61 | 149×20 | zone tactile sous le champ 1 |
| 3 | 1 | 802, 35 | `28_001` frame 35 | champ de montant 2 |
| 4 | 7 | 726, 61 | 149×20 | zone tactile sous le champ 2 |

Les cinq fiches portent le mot 27 = 103 (parent commun du groupe HUD).
Les **lecteurs de texte** des fiches 1 et 3 ne sont pas établis : `00730534`
(formateur de montant) est prouvé pour 19_019 fiches 150..152
([98](98-soldes.md)) mais aucun appelant n'est relié à ces deux champs.
Aucun nombre n'est donc écrit : la barre est peinte avec ses seuls sprites
sourcés (fond + deux champs).

## Ce que le client dessine désormais

`crates/reborn-app/src/loading/hud.rs` : `bar_visible(level)` (`level >= 2`),
`bar_position` (racine = fiche 0, X glissant `x·w/960 − x`, comme la racine
134 de P19), sprites `24_004` frame 539 et `28_001` frame 35 chargés dans
`Habitat::load`, peints avant le reste de P0 (0055e500 parcourt par indice
croissant). Test : `the_top_bar_shows_from_level_two`.

La barre de la **boutique** (19_019 fiches 134..137, `24_004` frame 444,
bornes `(-316, 0, 637, 57)`) est déjà peinte par `market.rs`
(`STATIC_ROWS` + `pos` racine 134, `balances` 150..152) : [95](95-boutique-cartes.md).

## Reste ouvert

- lecteurs des montants des fiches 1 et 3 (19_000) ;
- terme `UI+0xa33 == 0` du prédicat ;
- appui sur les zones 2 et 4 (ouverture de boutique depuis le HUD) ;
- XP / niveau / nom / VIP / avatar dans la barre : aucune source reliée.
