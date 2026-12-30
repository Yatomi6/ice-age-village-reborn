# Relais · lot `b4-fond-boutique` (écart B4)

Branche : `agent/b4-fond-boutique`. Un seul écart : **B4** — le fond derrière
la boutique diffère du village seul.

Périmètre écrit : `crates/reborn-app/src/loading/village.rs`,
`research/133-b4-fond-boutique.md`, ce fichier. `market.rs` n'a pas été
modifié. Aucune capture, aucune valeur de portefeuille : tout vient de
`libiceage.so` (dump `~/tmp/reborn-exports/all.txt`) et du cache local.

## Réponse aux quatre questions

| Question | Réponse sourcée |
|---|---|
| 1. Quelle image fixe ? | **Aucune n'est peinte.** La racine de `19_019` (fiche 0, `parent = -1`) porte bien le sprite `102` = `26_002` frame `4`, bornes `(-480,-320,962,640)`, ancrée en `(469,320)` — un fond plein écran — mais son mot `+0x14` (visible) vaut **0** : `0055e500` n'appelle `0054313c` que si `fiche[+0x14] != 0`. Aucun écrivain de `+0x14` pour la fiche 0 de P19. Même constat que pour P13 ([71](../../research/71-panneau-p13.md) §2). Les seules fiches `26_002` visibles de P19 sont les bandeaux de bas de décor 2 et 231, déjà dessinés. |
| 2. Le moment et la couche | **Drapeau `UI+0x1204f`**, posé par `00552ddc(UI, 1)`, première instruction du cas `0x13` de `005e0850` (appelée par `00497640` au premier empilement de P19). Le même appel pose `DAT_019ac320 = 0x3f333333` (**0,7**) et mémorise l'ancienne valeur en `UI+0x11e6c`. La couche qui la porte est le **dessin du monde** : `0052adb0` (tuiles par `0052b70c`, décors par `0078bf54`, objets `0073beac–0073c094`) et `00551f60` (liste triée). Ce n'est pas « le panneau au sommet » : c'est un compteur/drapeau. |
| 3. L'ordre | Le monde (`0052adb0`) **avant** le parcours de la pile `UI+0x238…+0x240` par `005f68d0` (P0 puis P19). Dans un panneau, `0055e500` dessine par indice croissant, donc un fond irait devant le monde. **Aucun voile** pour `0x13` : `005f68d0` ne pose de rectangle plein écran que pour `0x1e`, `0x2c`, `0x39` (et un voile `0xaf110000` si `00496fc4`). |
| 4. La fermeture | `004bcc38` cas `0x13` appelle `FUN_00552ddc(param_1, 0)` : `DAT_019ac320` est rendu depuis `UI+0x11e6c`, `UI+0x1204f` retombe à 0. La bascule est réversible par construction. |

## Correctif

`crates/reborn-app/src/loading/village.rs` :

- constante `SHOP_WORLD_SCALE = 0.7` (`0x3f333333`, `00552ddc`), documentée
  avec la chaîne d'appels ;
- `world_zoom(stage, zoom)` : le zoom du passage est multiplié par 0,7
  pendant `Stage::Market` seule (étape où P19 est ouvert), puis rendu tel
  quel dès que l'étape change (fermeture).

Non implémenté, sans effet sur `start.data` : l'exclusion des noms
`panorama`, `ld_fish*`, `ld_ice*`, `dino_tree*`, `rocks*`, `river*` dans
`00551f60`, et le saut de `0052ba68` (décor `type 99`).

## Contrôles

```bash
cargo test --locked -p reborn-app the_shop_scales   # 1 test, ok
cargo test --locked -p reborn-app                   # 78 tests, ok
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```

Le test déterministe `the_shop_scales_the_world_and_the_close_restores_it`
vérifie qu'à l'étape `Market` l'échelle vaut `zoom × 0,7` (2,2 → 1,54) et
qu'aux étapes précédentes et suivantes (dont `Placement`, juste après la
fermeture) elle est inchangée.

## Limite et proposition `UNKNOWNS`

La donnée porte un fond plein écran de boutique (`26_002` frame 4, fiche 0 de
`19_019`) que **aucune branche relue ne peint** : son mot visible vaut 0 et
rien ne l'écrit. Le propriétaire parle d'« une image fixe derrière » : soit
c'est le village à 0,7 (monde dézoomé, décor `type 99` masqué) que ce
lot rétablit, soit il attend cette image, auquel cas c'est un **écart de
donnée** à trancher par lui, pas une valeur à inventer.

Entrée proposée pour `UNKNOWNS.md` (fichier réservé à l'intégrateur) :

> **U-B4 — fond plein écran de P19 masqué.** `19_019` fiche 0 :
> `26_002` frame 4, `(469,320)`, ancre 3, `visible = 0` ; aucun écrivain de
> `+0x14` dans le dump. Le fond derrière P19 est donc le monde à l'échelle
> 0,7 (`00552ddc`, `DAT_019ac320`, drapeau `UI+0x1204f`). Décider si l'image
> doit rester masquée (comportement du binaire relu) ou non.
