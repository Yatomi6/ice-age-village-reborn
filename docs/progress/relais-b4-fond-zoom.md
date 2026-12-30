# Relais · lot `b4-fond-zoom` (écart B4)

Branche `agent/b4-fond-zoom`. Un seul écart : **B4** — le fond derrière la
boutique P19 et les acteurs de la liste triée. Périmètre écrit :
`crates/reborn-app/src/loading/village.rs`, `research/143-b4-fond-zoom.md`,
ce fichier. Aucune capture ; tout vient de `libiceage.so` et du cache local.

## Réponse aux trois questions du relais

| Question | Réponse sourcée |
|---|---|
| 1. Quelle échelle pour le pavage ? | Ni 0,7 seul ni 0,5 : `0052b70c` reçoit `DAT_019ac320 × UI+0x11e50` = **0,7** et l'applique au pas **et** au dessin. Le pas sort de `0078b830/0078b868(0x20)`, qui multiplient déjà la taille du fmodule par le facteur `+0x254` de la feuille, **2,0** pour `/58` entrée 6 (`006e21f8`, `004bfba0`) : 168 × 2,0 × 0,7 = **235,2** et 42 × 2,0 × 0,7 = **58,8**. `004c78b8` (0,5) n'est appelé nulle part dans ce bras. |
| 2. Une garde pour les acteurs ? | **Aucune dans l'APK.** L'immédiat `#0x1204f` n'apparaît que dans 7 instructions du `.text`, dans quatre fonctions (`004c52f0`, `0052adb0`, `00551f60`, `00552ddc`, `0073be30`). Dans `00551f60` le drapeau ne commande qu'un filtre **par nom** (`panorama`, `ld_fish*`, `ld_ice*`, `dino_tree*`, `rocks*`, `river*`) que le nom vide d'un acteur ne rencontre jamais. Le dessin du marcheur (`0071c050`) et du critter (`00713b44`) ne lisent pas ce drapeau, et `00497fc8` (asm 498010) les insère bien en **couche 0**, parcourue par `0052bde0` dans les deux bras de `0052adb0`. |
| 3. Le village à la fermeture | Inchangé : `world_zoom` ne vaut 0,7 qu'à l'étape `Market`, `00552ddc(UI, 0)` rend la valeur mémorisée (`UI+0x11e6c`) et abaisse le drapeau. Le test `the_shop_scales_the_world_and_the_close_restores_it` couvre `Tools`, `Shop`, `Placement`, `HabitatDelay`, `Animal`, `Exhausted`. |

## Correctif livré

`crates/reborn-app/src/loading/village.rs`, étape `Market` :

```rust
let scale = zoom * sheet.factor;   // 0,7 × 2,0 = 1,4 ; le 0,5 de 004c78b8 sort
```

La tuile peinte et le pas valent donc 235,2 × 58,8 (la frame 32 empile deux
bandes de 42 à 42 d'écart, soit 58,8 après facteur : un pas par bande). Les
commentaires de `SHOP_BACKDROP_TILE`, `shop_backdrop_tiles` et du bloc
`0052adb0` portent la chaîne complète `0078b830(0x20) → × 2,0 (+0x254) →
× 0,7`.

## Ce qui n'est pas corrigé, et pourquoi

- **Les marcheurs et les oiseaux restent dessinés en boutique.** C'est le
  comportement de l'APK : il n'existe aucune ligne à recopier pour les
  retirer (point 2 ci-dessus, relevé exhaustif). Écrire une garde
  « en attendant » serait une invention, interdite par `AGENTS.md`.
- **La caméra reste `CENTER` (−56, 147).** `00552ddc(UI, 1)` pose
  (−159 × `DAT_019860d0`, −370 × `DAT_019860d0`) = (−79,5, −185) et la rend
  à la fermeture, mais avec cette origine `0052b70c` ne couvre plus que
  `y ≥ 197,5` (il part du coin projeté, sans tuile au-dessus) : le haut du
  canevas ne serait plus peint. La source d'un recentrage postérieur manque.

## Contrôles

```bash
cargo test --locked -p reborn-app the_shop              # 2 tests, ok
cargo test --locked -p reborn-app                       # 89 tests, ok
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```

Vérifié : la donnée se charge (`58_006`, frame 32, fmodule `0x20` 168 × 42,
facteur 2,0), le pas et la couverture 960 × 640 / 1170 × 640 sont testés, le
village revient à son échelle hors de `Market`.
Non vérifié : le rendu à l'écran — le propriétaire juge l'écran.

## Entrées proposées pour `UNKNOWNS.md` (fichier de l'intégrateur)

> **U-B4-2 — acteurs visibles en boutique.** `UI+0x1204f` n'est lu que par
> `0052adb0`, `00551f60` (filtre par nom), `00552ddc` et `0073be30` (modèle
> `0x10063`). Aucune garde ne retire les marcheurs (`0071c050`) ni les
> critters (`00713b44`) de la couche 0 : le client est conforme à l'APK.
>
> **U-B4-3 — caméra de la boutique.** `00552ddc(UI, 1)` pose (−79,5, −185)
> (`DAT_019860d0` = 0,5), mais le pavage de `0052b70c` ne couvre alors plus
> que `y ≥ 197,5`. Le client garde `CENTER` (−56, 147) ; il manque l'écrivain
> postérieur de la caméra.

## Commande de lancement et ce que le propriétaire doit voir

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Boutique ouverte : **le motif d'eau est deux fois plus grand** qu'au lot
précédent (taches d'eau de 235 × 59 au lieu de 118 × 29, sans vide entre les
pavés), il couvre tout l'écran derrière le panneau, et le reste de la scène
(panneau P19, textes, onglets) est inchangé. Les marcheurs et les oiseaux
restent visibles derrière le panneau : c'est l'état de l'APK, pas un oubli.
