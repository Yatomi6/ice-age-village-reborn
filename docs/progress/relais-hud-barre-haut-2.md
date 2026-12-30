# Relais — lot `hud-barre-haut-2` (écart V5, la barre du haut)

Branche `agent/hud-barre-haut-2`, base `main` = `42b9862`. Travail en français.
Détail : [188](../../research/188-hud-barre-haut-2.md). Suite de
[183](../../research/183-hud-barre-haut.md) et de
[relais-hud-barre-haut](relais-hud-barre-haut.md) (lot intégré).

## Constat du propriétaire (essai du 30 décembre, après `5c2d4e6`)

« Aucun HUD n'est visible toujours, il n'y a eu aucun changement. »

## Ce qui bloquait

La porte `draws_p0_layer` de `crates/reborn-app/src/loading/hud.rs` (l. 75)
n'acceptait que `Stage::Animal` ou le panneau 0xb ouvert. Or `Stage::Exhausted`
n'a pas d'entrée dans `Stage::expected()` (`reborn-core/src/tutorial.rs`, l. 31) :
une fois la file du tutoriel vidée — donc au niveau 2 — `draw` sortait à la
l. 612, **avant** les lignes de la barre (l. 635). La barre de 19_000 fiches
0, 1 et 3 était peinte mais jamais atteinte.

## Preuve binaire

`FUN_0055e500` (0x55e500, dump l. 308514–308602) est la seule routine qui peint
les fiches de P0 d'un écran ; son garde-fou (l. 308539–308540) est le sommet de
pile `*(int *)(UI+0x240) - 4 == écran` avec `UI+0x8f8 >= 0` : **aucune étape de
tutoriel n'y figure**. Unique appelant : `FUN_005f68d0` (l. 319512). Le retrait
des éléments du HUD est le mécanisme séparé `FUN_004b4e48` → `FUN_004b4ba0`
(bits `UI+0x8e0`), déjà modélisé par `bar_visible`.

## Fait

1. `draws_p0_layer` accepte `Stage::Exhausted` (`matches!(stage, Stage::Animal |
   Stage::Exhausted) || level_up`), commentaire source refait (0055e500, pas
   00497640).
2. Tests : `the_top_bar_is_reached_after_the_tutorial_queue` (nouveau) ; le
   `!draws_p0_layer(Stage::Exhausted, false)` de
   `level_up_panel_keeps_the_p0_layer_after_queue_exhausted` est retiré — il
   contredisait le binaire.
3. `cargo test --locked -p reborn-app hud` : 53 réussis, 0 échec, 1 ignoré.
4. Niveau au moment du dessin : `award_exit_xp` pose `(level, xp) = (2, 0)`
   (assertion du test existant), donc `bar_visible(2)` est vrai.

## Non-régression

- panneau 0xb : peint au-dessus de P0 (l. 701), la porte reste vraie quand
  `level_up_open()` ;
- panneau 0xb et dialogue de quête : chemins de `draw` inchangés ;
- niveau 1 : `bar_visible(1) == false` (prédicat 004b4e48, `+0x954 < 1`) ;
- `Stage::Placement`, `Stage::Market`, `Stage::Tools`, `Stage::Shop`,
  `Stage::AnimalPanel` restent hors de la porte.

## Limites

- Aucune capture d'écran produite (hors dépôt) : le rendu réel reste à l'essai
  du propriétaire ; `./dev check` et les tests font foi ici.
- Sonde temporaire retirée après essai : le client démarre bien au niveau 1
  (`U038 : aucune offre unique au niveau 1.`, journal du 12 s sous
  `REBORN_HUD_PREVIEW=market`) ; `Habitat::draw` ne dépasse pas la file P55
  sans clic, donc le niveau 2 n'a pas été observé à l'exécution ici — seul le
  test déterministe l'établit (`award_exit_xp` → `level == 2`).
- Les montants de la barre (fiches 1 et 3) restent non peints (U041) ; les zones
  tactiles 2 et 4 sans effet (U044).

## Entrées UNKNOWNS à ajouter (fichier partagé, non modifié par ce lot)

Les quatre entrées du lot précédent restent dues (U041 à U044, voir
`relais-hud-barre-haut.md`). Ce lot n'en ajoute qu'une :

| id | Sujet | Contenu | Suite |
|---|---|---|---|
| U045 | HUD / barre supérieure, porte de P0 | `0055e500` peint P0 dès que l'écran de l'habitat est au sommet de la pile `UI+0x240` ; le client réduit cette condition à l'étape du tutoriel (`Animal`, `Exhausted`) ou au panneau 0xb. Les cas `Tools`, `Shop`, `Market`, `Placement` (qui masquent P0 dans le client) ne sont pas vérifiés dans le dump. | Relever les écrans empilés (`00497640`, `UI+0x240`) pour chaque pas et comparer. |

## Commande de lancement

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
