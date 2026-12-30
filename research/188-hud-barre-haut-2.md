# 188 — La barre supérieure n'apparaît pas : la porte de P0 (`draws_p0_layer`)

Note du lot `hud-barre-haut-2` (écart V5, tranche 1). Dump
`~/tmp/reborn-exports/all.txt`, cache local `/var/tmp/reborn-p55.qVWSpREh`
(hors dépôt).

## Symptôme (essai du propriétaire après `5c2d4e6`)

« Aucun HUD n'est visible toujours, il n'y a eu aucun changement. »
La barre de 19_000 fiches 0, 1 et 3 était peinte **après** une porte qui la
rendait inatteignable : `crates/reborn-app/src/loading/hud.rs`, `draw` :

```
if let Some(family) = self.family.get() {
    if family.stage == Stage::AnimalPanel && !family.busy() { … return; }
    if !draws_p0_layer(family.stage, self.level_up_open()) { return; }
}
```

et la porte ne laissait passer que `Stage::Animal` ou le panneau 0xb.
Au niveau 2, la file du tutoriel est vidée : `Stage::Expected()` n'a pas d'entrée
pour `Exhausted` (`crates/reborn-core/src/tutorial.rs`, l. 31) — la porte
sortait donc **avant** les lignes de la barre. La barre était peinte mais jamais
atteinte, et avec elle tout le reste de P0.

## Ce que dit le binaire

`FUN_0055e500` (0x55e500, dump l. 308514, 89 lignes) est **la seule** routine
qui peint les fiches de la couche P0 d'un écran. Son garde-fou (l. 308539–308540) :

```
if ((*(int *)(*(long *)(UI + 0x240) - 4) == écran && -1 < *(int *)(UI + 0x8f8))
    && *(int *)(UI + 0x8f4) == 1)   → param_4 = 0 et param_5 = DAT_0198695c
                                      + DAT_0198695c * UI+0x8f8 / -300.0
```

puis la boucle sur les fiches de l'écran (`UI+0x11b0`, `UI+0x1190`) :
`if (0 < compte[écran])` et `case 1: if (fiche[10] != 0)` ⇒ peinture.
**Aucune étape de tutoriel n'est consultée** : le seul critère est que l'écran
de l'habitat soit celui du sommet de la pile `UI+0x240`.

Son unique appelant est `FUN_005f68d0` (0x5f68d0, l. 319217), qui termine par
`FUN_0055e500(param_1, uVar7, 0, 0, 0)` en l. 319512 — après le cas `0x4e`
seulement, donc pour l'écran courant, sans test de pas.

Le retrait des **éléments** du HUD est un mécanisme distinct :
`FUN_004b4e48` (0x4b4e48, l. 241181, cf. [183](183-hud-barre-haut.md)) rend
vrai quand `*(int *)(profil + 0x954) < 1` ; `FUN_004b4ba0` (l. 240996) vide
ensuite les bits de `UI+0x8e0`. Le client modélise ce terme par `bar_visible`
(niveau ≥ 2), pas par la porte de P0.

## Correctif

`draws_p0_layer` accepte `Stage::Exhausted` en plus de `Stage::Animal` :

```rust
matches!(stage, Stage::Animal | Stage::Exhausted) || level_up
```

Rien d'autre ne bouge : le panneau 0xb reste peint au-dessus de P0 (il est
dessiné plus loin dans `draw`, l. 701), `Stage::Placement` / `Stage::Market`
restent hors de la porte, et la barre reste absente au niveau 1 par
`bar_visible(1) == false` (prédicat 004b4e48).

Tests (`cargo test --locked -p reborn-app hud`, 53 réussis, 1 ignoré) :
`the_top_bar_is_reached_after_the_tutorial_queue` (nouveau : la porte laisse
passer à `Exhausted`, `bar_visible(2)` vrai) et
`level_up_panel_keeps_the_p0_layer_after_queue_exhausted` (corrigé : l'assertion
`!draws_p0_layer(Exhausted, false)` contredisait le binaire).

## Niveau atteint au moment du dessin

`TutorialExit::award_exit_xp` pose `(game.level, game.xp) = (2, 0)` — c'est
l'assertion du test `exit_award_follows_the_cd0_pulse_after_queue_exhausted`
(hud.rs). Le `draw` lit `self.game.borrow().level`, donc 2 : la condition
`bar_visible` est vraie en même temps que la porte laisse passer.

## Ordre de dessin

La barre est peinte avant `self.labels.font()` (donc avant le tiroir, la
colonne d'actions et la boîte de message) : rien de P0 ne la recouvre, les
seules fiches sous y = 60 sont celles de la barre (19_000 fiches 0, 1, 3).

## Reste ouvert (inchangé de 183)

- lecteurs de montants des fiches 1 et 3 et des zones tactiles de la barre : U041, U043, U044 ;
- terme `UI+0xa33 == 0` du prédicat : U042 ;
- non vérifié visuellement par capture dans ce lot (aucune capture hors dépôt produite).
