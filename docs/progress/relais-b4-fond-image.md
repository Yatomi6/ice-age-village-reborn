# Relais · lot `b4-fond-image` (écart B4)

Branche `agent/b4-fond-image`. Un seul écart : **B4** — l'image de fond
derrière la boutique P19. Périmètre écrit : `crates/reborn-app/src/loading/village.rs`,
`research/140-b4-fond-image.md`, ce fichier. `market.rs` non modifié.
Aucune capture ; tout vient de `libiceage.so` et du cache local.

## Réponse aux quatre questions

| Question | Réponse sourcée |
|---|---|
| 1. Qui rend la fiche 0 visible ? | **Personne.** Les 7 sites du dump qui écrivent `+0x14` sans indice visent `panneaux[0]` → fiche 19 de **P0** (`**(long **)(UI+0x1190)`). Ceux qui visent P19 n'écrivent que des indices ≥ 133. En plus `26_002` frame 4 n'a **qu'un module `MD_5_BYTES`** (repère 962 × 640, aucun bitmap) : même visible, elle ne peindrait rien. |
| 2. Une autre image ? | **Aucune dans `19_019`.** Les fonds plein écran réels du jeu (`30_009` f0, `36_000` f11, 960 × 640) ne servent qu'à `19_005` fiche 0 et `19_009` fiche 0. En boutique, l'original ne dessine pas le village : `0052adb0` prend son `else` (`UI+0x1204f` levé, `UI+0x11fe8` nul) et appelle `0052b70c`, qui **repète la frame 32 de `58_006`** (anim 2, aframe 0 : deux bandes d'eau 168 × 42) sur tout l'écran. |
| 3. L'ordre | l'eau (`0052b70c`) → `0052bde0`/`00551f60` (objets triés) → `005f68d0` (P0 puis P19). Le fond est donc **derrière** P19 et derrière les objets, à la place du sol. |
| 4. Le monde à 0,7 | exact pour la valeur (`DAT_019ac320 = 0x3f333333`, `00552ddc`), faux pour la couche : en boutique le village n'est plus dessiné, le 0,7 multiplie les tuiles d'eau (`param_1` de `0052b70c`) et la projection des objets (`00869bcc`). |

## Correctif

`crates/reborn-app/src/loading/village.rs` :
`SHOP_BACKDROP_SPRITE` 606, `SHOP_BACKDROP_FRAME` 32,
`SHOP_BACKDROP_TILE` 168 × 42 (fmodule `0x20`), `SHOP_BACKDROP_CORNERS`
(−48, 18) et (105, 18), `shop_backdrop_tiles()` (0052b70c), et dans `draw()`
l'étape `Market` remplace les tuiles du village + les parcelles (0052ba68)
par la grille d'eau. `sheets` charge 606 explicitement (004c8c90) et valide la
frame 32.

## Contrôles

```bash
cargo test --locked -p reborn-app the_shop       # 2 tests, ok
cargo test --locked -p reborn-app                # 88 tests, ok
cargo run --locked -p reborn-app -- /var/tmp/reborn-p55.qVWSpREh   # chargement, sans panique
```

Vérifié : la donnée se charge (`58_006`, frame 32) et les tests passent.
Non vérifié : le rendu à l'écran — la scène ne se dessine qu'après la
consigne d'introduction (clic), le propriétaire juge l'écran.

## Limite et `UNKNOWNS`

Rien d'inventé n'a été ajouté. Deux détails de `0052b70c`/`00551f60` ne sont
pas reproduits et n'ont pas d'effet visible ici : la borne `+3 × DAT_01986848`
en `y` de `00663794` (la grille s'arrête au coin projeté, déjà hors écran) et
l'exclusion des six familles de noms (`panorama`, `ld_fish*`, `ld_ice*`,
`dino_tree*`, `rocks*`, `river*`), absentes de `start.data`.

Entrée proposée pour `UNKNOWNS.md` (fichier réservé à l'intégrateur) :

> **U-B4 — fiche 0 de P19 sans bitmap.** `19_019` fiche 0 : `26_002` frame 4,
> `(469, 320)`, ancre 3, `visible = 0` ; aucun écrivain de `+0x14` pour cette
> fiche, et la frame 4 n'est qu'un module `MD_5_BYTES` (repère 962 × 640 sans
> image). Le fond de P19 est donc l'eau `58_006` frame 32 répétée par
> `0052b70c` à l'échelle 0,7, derrière les objets et la pile P0/P19.
