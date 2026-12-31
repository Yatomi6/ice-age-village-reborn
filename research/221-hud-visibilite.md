# 221 · HUD : visibilité de la barre supérieure (lot `hud-visibilite`)

1. `FUN_0055e500` (boucle de peinture P0, appelée par `005f68d0` via `005f4b2c`) ne peint une fiche que si `*(int *)(UI+0x240) - 4 == écran` et `UI+0x8f8 >= 0` : aucun prédicat de niveau, mais la pile d'écrans décide.
2. `FUN_004b4e48`/`FUN_004b4ba0` (lots 3/4) vident `UI+0x8e0`, ne retirent pas les fiches : la visibilité n'est donc pas portée par le niveau.
3. Pendant le tutoriel, les étapes `Tools`, `Shop` (avant `Stage::Market`, ouverture de la boutique) puis `Animal` (Sid demande d'appuyer sur l'habitat) et `AnimalPanel` (achat de l'ami du paresseux) recouvrent P0 : la barre du groupe 103 (mot 10 des fiches de 19_000) n'est pas peinte.
4. `bar_visible(stage: Stage)` remplace `bar_visible(level)` + `BAR_FIRST_LEVEL` : absente pour `Tools|Shop|Animal|AnimalPanel`, présente pour `Market`, `Placement`, `HabitatDelay`, `AnimalUpdate`, `AnimalDelay`, `OutsideCases`, `Exhausted` (niveau 2 inclus).
5. Test déterministe `the_top_bar_follows_the_tutorial_step` (4 cas demandés) ; agencement, panneau 0xb, réplique de Sid, marche, caméra et achat du bébé non touchés.
