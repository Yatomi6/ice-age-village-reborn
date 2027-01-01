# 265 · Bonus d'une décoration dans sa fiche (problème J)

Sources : `~/tmp/reborn-exports/all.txt` (hors dépôt), `tables/21_001.bin`,
`lang/22.pak_000.bin` et `22.pak_001.bin`, capture de l'original
`/tmp/ref-deco-bonus.png` (hors dépôt), `research/238`.

## Source

- `FUN_005f28ec @ 0x005f28ec` (ligne 317524 du dump) remplit les textes du
  widget de panneau ; `005e0850` l'appelle pour les panneaux **6, 7, 0x2f, 0x55
  et 0x56** — donc aussi pour P7, la fiche d'un objet posé.
- `lVar7 = FUN_00683f84(lang, nom)` résout le modèle `21_001` de l'objet
  sélectionné (`param_1 + 0x710`) ; `sVar4 = *(short *)(lVar7 + 0x30)` est son
  `type`. La branche `sVar4 == 2` (décoration) construit la ligne :
  - clé `.LANG` `MarketDecoration_Desc_Line2` (ligne 317930) :
    `BONUS +%s%%` (anglais), `BONUS + %s %%` (français) ;
  - valeur : `*(int *)(lVar7 + 0x104)`, soit `21_001` `ints[7]` — le bonus de
    la décoration, le même que celui des auras de `FUN_00499c54`
    (`research/238`).
  - Le binaire passe par `FUN_00730200(..., (float)ints[7] / 10.0, lang,
    "%1.1f")` puis remplace le point décimal par le séparateur localisé.
- La capture de l'original montre le panneau de `Dirt Path`
  (`ElementName_Env_Road_Dirt`, modèle `env_road`, `ints[7] = 1`) avec
  « **BONUS +1%** », sans décimale : c'est la valeur entière du bonus. La
  division par dix de `005f28ec` n'est donc pas celle de cet écran
  (UNKNOWNS U079).

## Fiche et placement

- La ligne est portée par la **fiche 11** de `19_007` : type 7 (texte),
  `x = 336, y = 600, w = 270, h = 26`, style `9` comme les fiches 9 et 10 et
  les légendes 12/13 (`research/261` : « la fiche 11 est réservée au type 2 »).
- Peinte par `0055e820` → `005627dc` → `0056ee60` (table `0165a560` index
  fiche − 7) avec `00542f48(UI, 0x51a, 1, texte, centre, 3, 255)` : police
  **`0x51a` = `1_000`** et palette **1** (`LABEL_TINT`), alignement 3,
  opacité 255. Corrigé dans le lot `deco-pct-bleu` et détaillé dans
  [275](275-bonus-decoration-teinte.md) (la première version peignait la ligne
  en blanc avec `hud.labels`, police `0x51f`).

## Ce qui est implémenté

- `companion::decoration_bonus(lang, element)` : type 2 seulement, clé
  `MarketDecoration_Desc_Line2`, `%%` dé-échappé, `%s` remplacé par
  `ints[7]` ; aucun repli si la clé manque.
- `companion::Panel::draw_other` (P7) peint cette ligne à la fiche 11 quand
  l'élément sélectionné est une décoration, à partir de
  `Projection::selected_element()` (nouveau, `movement.rs`), en police `1_000`
  et palette `LABEL_TINT` ([275](275-bonus-decoration-teinte.md)).
- Aucun autre écran n'affiche ce bonus : la fiche du marché (P19) garde son
  texte de description, hors de ce lot.

## Test

`companion::tests::decoration_bonus_is_the_localized_percentage_line` :
`env_road` (`ints[7] = 1`) → `BONUS +1%`, `ints[7] = 30` → `BONUS +30%`,
gabarit français `BONUS + 30 %`, et aucun texte pour un habitat (type 0).
