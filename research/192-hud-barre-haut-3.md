# 192 — HUD de P0 au niveau 2 : présence et contenu de la barre

Note du lot `hud-barre-haut-3` (tranche 1, écran P0). Dump
`~/tmp/reborn-exports/all.txt`, cache local `/var/tmp/reborn-p55.qVWSpREh`
(hors dépôt). Suite de [183](183-hud-barre-haut.md),
[188](188-hud-barre-haut-2.md) et
[relais 2](../docs/progress/relais-hud-barre-haut-2.md).

## Symptômes (essai du propriétaire, 30 décembre, après `d51749c`)

« Les HUD ne sont toujours pas présents quand il faut », et « j'en ai vu un qui
ne ressemble à rien ». Le second est probablement la barre réduite à un fond
(`24_004` frame 539) et deux cadres vides (`28_001` frame 35) : aucun montant
n'est écrit (U041).

## 1. `FUN_004b4ba0` : les bits de `UI+0x8e0` ne sont pas les éléments du HUD

Prédicat `FUN_004b4e48` (0x4b4e48, l. 241180) : vrai ⇒ **HUD retiré**.
Termes : `UI+0x11ffa == 0`, `UI+0xa33 == 0`, (`UI+0xa30 != 0` ou
`UI+0x3b8 != 0 && FUN_006f6844() & 1`), `profil+0x954 < 1`,
`profil+0x959 == 0`.

Sous ce prédicat, `FUN_004b4ba0` (0x4b4ba0, l. 240995) vide `UI+0x8e0` et
appelle une routine par bit. Les premières routines lues
(`0048d4fc` « IceAgePlayerVO », `004b4ebc` « IceAgeQuestStatuses »,
`004b5024` « IceAgeResource ») lancent des **travaux asynchrones** (mutex
`DAT_019ac42c`, `FUN_00739f04`) : ce sont des **tâches en attente** annulées
quand le HUD est retiré, pas la liste des fiches de `19_000`. À confirmer
pour les autres bits.

## Relevé direct de `19_000.bin` (137 fiches)

| Fiche | Type | élément | x, y | sprite, frame | parent |
|---|---|---|---|---|---|
| 0 | 1 | 178 | 441, 0 | `24_004` 539 | 103 |
| 1 | 1 | 189 | 619, 35 | `28_001` 35 | 103 |
| 2 | 7 | 190 | 543, 61 | 149×20 | 103 |
| 3 | 1 | 191 | 802, 35 | `28_001` 35 | 103 |
| 4 | 7 | 192 | 726, 61 | 149×20 | 103 |

38 fiches portent le parent 103 (groupe HUD), le reste est réparti sur
d'autres parents (79, 80, 110, 144, 155, 175, -1…).
