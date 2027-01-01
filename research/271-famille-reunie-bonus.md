# 268 · Ligne de bonus du panneau « famille réunie » (problème M)

Sources : `~/tmp/reborn-exports/all.txt` (hors dépôt), décompilation de
tranches par `tools/ghidra/UiSlice.java` sur le projet privé
`~/tmp/ghidra_proj_shop` (copie en lecture seule, sorties hors dépôt
`/tmp/slice-famille*.txt`), `blobs/19_002.bin`, `tables/21_001.bin`,
`lang/22.pak_001.bin` et `22.pak_000.bin` du cache
`/var/tmp/reborn-p55.qVWSpREh`, capture du client
(`.freepi/screenshots/reunion.png`, hors dépôt).

## Ce que le binaire dessine

Le panneau « famille complète » est **P2** (`00497640(ui, 2, 0, 1)`), ouvert par
`00709b84` quand le quatrième membre arrive (`research/229`). Le corps du
panneau n'est pas dans le dump texte : il vit dans la FDE fusionnée
`0x43ed74..0x47242c` (ELF), décompilée par tranches (`UiSlice.java`).

### Aiguillage des fiches

En `00462030` (ELF), le corps fait `sub w8, w25, #5` puis `cmp w8, #0xa` et
lit la cible relative dans la table `0165ac88` (17 entrées i32 relatives, une
par fiche de `19_002`). **`w25` est l'indice de fiche** : mêmes décalages que
P6 (`sub w25,#0xa`, `0165a6a0`, `research/98`). Table reconstruite :

| fiche | cible (ELF) | contenu |
|---|---|---|
| 0 | `462058` | image / gadget (branche commune) |
| 1..4 | `470388`… | traitements d'images |
| 5 | `4cc1dc` | pas de dessin propre |
| **6** | `470388` | `MessageFamilyComplete_Title`, police `0x51d` (1_003) |
| **7** | `470660` | `MessageFamilyComplete_Desc` (`%s`), police `0x51d` |
| **8** | `470768` | `MarketCollectionReward_Reward` (« Récompense »), police `0x51a` |
| **9** | `470958` | `MessageFamilyComplete_Info` (`+\[22]%d/%s`), police `0x51a` |
| 10, 11, 12 | `4cc1dc` | pas de dessin propre (ce sont des images de bouton) |
| **13** | `470290` | `MainContinue` |
| **14** | `470470` | `MainContinue` |
| **15** | `470568` | `MessageFamilyComplete_Button_Share` |
| 16 | `4efeb8` | autre aiguillage (indice hors `w25-5`) |

Les fiches 8 et 9 sont donc les deux lignes de la récompense : le libellé
« Récompense » puis la valeur, toutes deux dans la partie basse du panneau
(`19_002` : fiche 8 = `x 560, y 494, 220 × 33` ; fiche 9 = `x 561, y 516,
220 × 33`).

### Fiche 9 — texte composé (`/tmp/slice-famille.txt`)

```
FUN_0053f910(ui, 0x51a, palette)         ; police 0x51a = 1_000, palette 1
                                         ; (10 si ui+0x11fe8, cf. 005ae9dc)
FUN_0072cb8c(durée, lang, *(int*)(modèle+0xe8), 1,1,1,1,1)
FUN_00475988(durée, "1 day") == 0  →  FUN_00458174(durée, "day", 3)
FUN_0072ea74(info, lang, "MessageFamilyComplete_Info", 0, "")
FUN_0070d970(modèle, 4)                  ; montant, cf. ci-dessous
FUN_00733498(out, lang, info, args…)     ; substitution %d / %s
FUN_00791230(couleur, atlas, ui+0xb60, texte, x, y, 3, 1, 0xff)
```

- clé `.LANG` `MessageFamilyComplete_Info` = `+\[22]%d/%s` (FR et EN,
  `22.pak_000` / `22.pak_001`) ;
- `\[22]` est l'icône inline (`frame 22` de l'atlas `/24`, `006e1844`), même
  mécanique que `\[182]` / `\[183]` de P6 (`research/98`, `icon_text`) ;
- **`%s`** = durée localisée de `*(int*)(modèle + 0xe8)` = `ints[0]` de
  `21_001` (`0xe8` est le premier des huit `ints`, `ints[7]` est à `+0x104`,
  cf. `research/265`) — le **temps de production** de l'habitat, le même que la
  fiche 15 de P6 (`timer_duration_ms`, `companion.rs`) ;
- `0072cb8c(out, lang, ms, 1, 1, 1, 1, 1)` : cinq drapeaux à 1 → arrondi des
  secondes, heures ramenées à moins de 24 par jour, libellés longs
  (`GameTimeHour(s)`, `GameTimeDay(s)`…), secondes affichées, libellé court
  pour les secondes seules ;
- la comparaison `durée == "1 day"` → `"day"` (constantes `01660096` /
  `01660098`) est un cas particulier **anglais** : en français la chaîne est
  « 24 heures » et le remplacement ne s'applique jamais. Reproduit tel quel.
- **`%d`** = `FUN_0070d970(modèle, 4)` : `ints[4]` (rendement de base du
  modèle, le même que la fiche 16 de P6) multiplié par le palier
  (`2` → ×1,25 ; `3` → ×1,5 ; `4` → ×2), puis majoré du pourcentage de
  conception `Coin_AnimalsAndBuildings` (`0049af88`, table VIP, 0 sans
  progression VIP). Le montant de la fiche vaut donc 2 × `ints[4]` quand la
  famille est réunie (4 membres).

### Dessin et position

`00791230(…, alignement 3, 1, 0xff)` est centré ; la couleur est blanche
(`0x3f800000`) sauf langue 5, et la teinte de palette 1 est celle de P6
(`LABEL_TINT` = 34/150/201). Les deux fiches sont peintes à leur centre
(`x + w/2`, `y + h/2`) **plus la ligne de base** `baseline(header, 1.)`, comme
les légendes 15/16 de P6 (`production_center`) : sans elle la ligne débordait
du cadre blanc de la fiche 9 et touchait celle de la fiche 8.

Le montant est écrit **tel quel** (`10500`), sans séparateur de milliers : la
capture de l'original (version anglaise, `MainNumberSeperator1000` = `,`)
montre « Reward: + 10500/10 hours ». Le formateur `007337a0` substitue donc
l'entier brut (piste de capture `/tmp/pi-clipboard-8ce6214e…png`, hors dépôt).

## Ce qui est implémenté

- `companion::bonus_amount(base, tier, vip_pct)` : `0070d970` (palier 2/3/4) ;
- `companion::game_time_text(lang, ms)` : `0072cb8c` pour les drapeaux
  `1,1,1,1,1` (arrondi des secondes, fenêtre 1–2 jours en heures, libellés
  longs, secondes seules avec zéro de tête) ;
- `companion::family_bonus(lang, modèle)` : icône `\[nn]`, préfixe du gabarit
  (`+`), montant brut (sans séparateur) et durée, sans repli si la clé ou un
  libellé de durée manque ;
- `Reunion` charge `1_000` (`0053f910`), l'atlas `/24` frame 22 et le libellé
  `MarketCollectionReward_Reward` ; `Reunion::draw` peint la fiche 8
  (`text_layer_tinted`) et la fiche 9 (`inline_icon_text`, préfixe + icône +
  texte, ombre noire à 1 px, alpha 85/255).

## Tests

- `family_bonus_amount_follows_the_tier_multiplier` : paliers 4/3/2/1 et bonus
  de conception ;
- `game_time_text_keeps_the_two_day_window_in_hours` : 24 h pour une journée
  pile, 2 et 3 jours, secondes seules (`05 s`), valeur négative vide ;
- `family_bonus_line_uses_the_lang_template` : `ani_sloth` (`ints[0] = 30239`,
  `ints[4] = 50`) → icône 22, préfixe `+`, texte `100/30 s` ; version anglaise
  d'un parent (`ints[0] = 86 400 000`, `ints[4] = 50`) → `100/24 hours`.
- `reunion_bonus_capture` (ignoré) : capture `reunion.png`.

## Ce qui reste ouvert

- le montant `%d` : dans la branche `00570958`, la liste d'arguments passée à
  `00733498` (six emplacements `sp+0x680…0x6d8`) ne reçoit que la durée ; la
  valeur `0070d970(modèle, 4)` est calculée puis écrite dans un champ
  (`x19+0x1d8`) qui n'est relu nulle part dans la tranche. Le client affiche
  donc le montant que le binaire calcule, mais le chemin exact de sa
  substitution n'est pas établi → **U086** ;
- la table des libellés de durée n'est implantée que pour les cinq drapeaux à
  1 (le cas d'appel de la fiche 9) ; les autres combinaisons de `0072cb8c`
  restent à faire (`GameTimeSomeSeconds`, séparateur `:`, langues CJK) → **U087** ;
- le bonus de conception `Coin_AnimalsAndBuildings` est pris à 0 : le client
  n'a pas de niveau VIP dans le profil, comme pour `DecoBonus_Increase`
  (`research/238`).
