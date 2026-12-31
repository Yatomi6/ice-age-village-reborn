# Relais · lot `hud-visibilite` — HUD absent aux mauvais moments

## Fait
- `bar_visible(stage: Stage)` remplace `bar_visible(level)` et `BAR_FIRST_LEVEL` : la boucle `FUN_0055e500` ne consulte aucun niveau, elle exige que P0 soit au sommet de la pile `UI+0x240` (`*(int*)(UI+0x240)-4 == écran`, `UI+0x8f8 >= 0`).
- Absente avant `Stage::Market` (`Tools`, `Shop`) et pendant la demande d'habitat / l'achat du paresseux (`Animal`, `AnimalPanel`) ; présente ensuite (`AnimalUpdate`, `AnimalDelay`, `Exhausted`, niveau 2) et pendant `Market`/`Placement`/`HabitatDelay`.
- Test `the_top_bar_follows_the_tutorial_step` (4 cas demandés) ; note `research/221-hud-visibilite.md`.
