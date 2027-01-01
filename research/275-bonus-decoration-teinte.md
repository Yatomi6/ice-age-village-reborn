# 275 · Pourcentage d'une décoration : police et couleur (problème N)

Retour du propriétaire du 1er janvier 2027 : dans la fiche d'une décoration
(P7), la ligne « BONUS +N% » s'affichait **blanche** au lieu d'être **bleue**.
Sources : dump `~/tmp/reborn-exports/all.txt` (hors dépôt), désassemblage ARM64
de `~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse ELF = Ghidra −
`0x100000`), capture privée `/tmp/deco-5.png` (écran virtuel, hors dépôt).

## Couleur et police relevées

La fiche 11 de `19_007` (`type 7`, 336 × 600, 270 × 26) est peinte par la
chaîne de peinture des fiches texte, `0055e500` cas 7 → `0055e820` :

1. `0055e820` (ELF `0x45e820`) dispatche par identifiant de panneau : table
   relative `01559640` (ELF `0x1559640`), entrée 7 → `005627dc`.
2. `005627dc` retranche 7 à la fiche et indexe la table `0165a560`
   (ELF `0x155a560`, `cmp w8, #0x8` → fiches 7 à 15) : entrée 4 → `0056ee60`.
3. `0056ee60` (ELF `0x46ee60`) sort si le type de l'élément (`+0x30`) n'est
   pas 2, reconstruit `MarketDecoration_Desc_Line2` + `ints[7]` (`+0x104`,
   formaté par `00730534`, sans division par dix), puis appelle
   `00542f48` (ELF `0x442f48`) en fin de bloc :

```asm
46f280: mov  w1, #0x51a        ; police 0x51a
46f264: csel w2, w10, w9, ne   ; palette 1 (w9), 10 (w10) si UI+0x11fe8 ≠ 0
46f284: orr  w7, wzr, #0x3     ; alignement 3 (centré)
46f270: orr  w8, wzr, #0xff    ; opacité 255
```

- **Police `0x51a`** = atlas **`1_000`** (`0053f910`) : celle des fiches 8/9 de
  la réunion de famille (`research/271`) et des fiches 9/10 de P7
  (`research/261-production-attractions`), et non `0x51f` (`1_005`), la police
  des libellés `hud.labels` utilisée jusque-là pour cette ligne.
- **Palette 1** = `LABEL_TINT` `[34/255, 150/255, 201/255]`, la teinte bleue
  des fiches 9/10 de P7 et des libellés de P6 (`0053f910` cas 1). Le `csel`
  sur l'octet `UI+0x11fe8` (monde dino) est la même convention que `005733e4`
  et `005ae9dc` : palette 10 dans le monde dino, hors client (U090).
- Alignement 3 (centré) et opacité 255 : identiques aux autres libellés.

`00542f48(param_1, police, palette, texte, x, y, …, alignement, opacité)`
déduit la même disposition que pour les fiches 12/13 de P7 : centre de la
fiche, `baseline` de la police portée.

## Ce qui est corrigé

- `companion.rs` : `Panel::bonus_face` charge l'atlas `1_000`
  (`DECO_BONUS_FONT`, `load_labels`) et la fiche 11 est peinte par
  `text_layer_tinted(..., DECO_BONUS_TINT)` — chemin teinté des libellés
  bleus — en `LABEL_TINT`, avec le `baseline` de l'en-tête `1_000`.
- `decoration_bonus()` (texte `.LANG` + `ints[7]`) est inchangée.

## Rien d'autre n'est concerné

`MarketDecoration_Desc_Line2` n'apparaît qu'une fois dans tout le dump :
`005f28ec` (ligne 317930), appelée par `005e0850` pour les panneaux 6, 7,
`0x2f`, `0x55` et `0x56`. La fiche 11 appartient à `19_007` (panneau 7) : ni
P6 (fiches d'un habitat), ni la carte d'un article en boutique (P19, qui garde
son texte de description) ne portent cette ligne. Les fiches 12/13 de P7
gardent `hud.labels` (`0x51f`).

## Contrôles

- `cargo test --locked -p reborn-app decoration` :
  `decoration_bonus_is_the_localized_percentage_line` (inchangé) et
  `decoration_bonus_uses_the_blue_palette_and_the_51a_face` (teinte = `LABEL_TINT`
  ≠ blanc, police `1_000` ≠ `1_005`).
- Capture de la fiche « Piste » (`env_road`, `ints[7] = 1`) sur l'écran
  virtuel `:97` : « BONUS + 1 % » en bleu ; pixels dominants du texte
  `#2697C9` = `LABEL_TINT` (34, 150, 201) composé sur le blanc de la fiche
  (anti-aliasing). Capture hors dépôt : `/tmp/deco-5.png`.
