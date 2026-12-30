# 192 — HUD de P0 au niveau 2 : présence et contenu de la barre

Note du lot `hud-barre-haut-3` (tranche 1, écran P0). Dump
`~/tmp/reborn-exports/all.txt`, cache local `/var/tmp/reborn-p55.qVWSpREh`
(hors dépôt). Suite de [183](183-hud-barre-haut.md),
[188](188-hud-barre-haut-2.md) et
[relais 2](../docs/progress/relais-hud-barre-haut-2.md).

## Symptômes (essai du propriétaire, 30 décembre, après `d51749c`)

« Les HUD ne sont toujours pas présents quand il faut », et « j'en ai vu un qui
ne ressemble à rien ». Le second est **la barre peinte par le client depuis le
lot 1** : le fond `24_004` frame 539 (bande blanche 869×57) et deux plaques
rouges `28_001` frame 35 (159×56) vides, aux emplacements de montants qui
n'étaient pas écrits.

## 1. Ce que peint `FUN_0055e500` (0x55e500, dump l. 308514–308603)

Boucle sur les fiches de la page courante (`UI+0x1190`), `switch` sur le type
(champ `[0]`) :

| type | condition de peinture | appel |
|---|---|---|
| 1 (image) | `puVar9[10] != 0` | `FUN_0054313c` |
| 2 | `puVar9[7] != 0` | `FUN_005df2ec` |
| 4 | toujours | `FUN_005df108` |
| 7 (texte + appui) | `puVar9[7] != 0` | `FUN_0055e820` (décompilation en échec dans le dump) |

Le mot 10 d'une fiche est donc **son drapeau de visibilité runtime**. Seul
écrivain de `word[10] = 1` par test explicite : `FUN_004e3c54` (0x4e3c54,
l. 264202), qui exige `type == 1 && word[9] != 0`. D'autres routines écrivent
`+0x14` (mot 10) directement sur des fiches désignées par leur index
(`FUN_004c92c4`, `FUN_0049d4c8`, `FUN_005e0850`).

## 2. `FUN_004b4ba0` : les bits de `UI+0x8e0` ne sont pas les éléments du HUD

Prédicat `FUN_004b4e48` (0x4b4e48, l. 241180) : vrai ⇒ **HUD retiré**.
Termes : `UI+0x11ffa == 0`, `UI+0xa33 == 0`, (`UI+0xa30 != 0` ou
`UI+0x3b8 != 0 && FUN_006f6844() & 1`), `profil+0x954 < 1`,
`profil+0x959 == 0`.

Sous ce prédicat, `FUN_004b4ba0` (0x4b4ba0, l. 240995) vide `UI+0x8e0` et
appelle une routine par bit. Ces routines (`0048d4fc` « IceAgePlayerVO »,
`004b4ebc` « IceAgeQuestStatuses », `004b5024` « IceAgeResource »,
`004b5114` « IceAgeMap », `004b53b0` « IceAgeInventory », `004b5494`
« IceAgePromos », `004b55e0` « IceAgeMarketPrices »…) prennent le mutex
`DAT_019ac42c` et empilent un travail asynchrone (`FUN_00739f04`,
`FUN_00457c9c`) : ce sont des **tâches en attente annulées** quand le HUD est
retiré, **pas** la liste des fiches de `19_000`. Le masque est reposé par
`FUN_004b4eac` (`UI+0x8e0 |= param`).

## 3. Qui allume les fiches de P0

- `FUN_004c92c4` (0x4c92c4, l. 252246) : **niveau 1 seulement**
  (`if (UI+0x17a0 == 0 || 0 < profil+0x954) return;`). Allume le sous-ensemble
  tutoriel : fiches 5, 6, 7, 11, 12, 9, 10, 16, 59, 60, 93, 94, 96, 97, 17, 19,
  71, 72 (+ 104/105 et 1..4 sous condition de fenêtre horaire
  `UI+0x12005`/`UI+0x12006` et `UI+0x1c90`).
- `FUN_0049d4c8` (0x49d4c8, l. 234215) : met à jour le HUD complet à chaque
  passe (`if (0 < profil+0x954) { … }` l. 234337) — gros aiguillage non
  dépouillé ici.
- `FUN_0055e500` ne consulte ni `0x954`, ni `0xa33`, ni `0x8e0` : il peint ce
  que les drapeaux des fiches disent, pour l'écran au sommet de la pile
  `UI+0x240`.

## 4. Fiches de 19_000 (groupe 103), visibles selon le blob

Le blob donne `word[10] != 0` (type 1) et `word[7] != 0` (type 7) :

| Fiche | Élément | x, y | sprite, frame | rôle (vérifié sur l'image composée) |
|---|---|---|---|---|
| 5 | 93 | 683, 0 | `24_004` 3 | barre pièces + glands (icônes + 2 champs blancs), 428×57 |
| 6 | 2 | 696, 28 | `24_004` 45 | bouton « + » vert des pièces |
| 7 | 113 | 7, 0 | `24_004` 269 | plaque gauche (nom), 232×57 |
| 11 | 3 | 870, 28 | `24_004` 45 | bouton « + » vert des glands |
| 12 | 92 | 31, 26 | `24_004` 1 | étoile de niveau bleue 50×48 |
| 13 | 227 | 87, 51 | `24_004` 57 | bulle blanche 117×30 |
| 15 | 229 | 130, 51 | `24_004` 356 | petite étoile 25×26 |
| 67 | 210 | 335, 27 | `24_004` 159 | plaque VIP 132×32 |
| 93 | 230 | 466, 32 | `24_004` 464 | fond d'avatar 66×66 |
| 94 | 226 | 465, 28 | `42_003` 0 | image d'avatar 72×72 |

Boîtes de texte (type 7, `word[7] = 1`, centre `x+w/2, y+h/2`) :
9 (31, 9, 200×36), 10 (59, 13, 170×28), 14 (48, 40, 71×23), 16 (17, 17, 30×23),
**59 (558, 18, 122×20)**, **60 (745, 18, 110×20)**, 69 (272, 12, 132×32),
73 (288, 18, 102×20). Centres : (619, 28) et (800, 28) tombent dans les deux
champs blancs de la fiche 5.

**Fiches 0, 1, 2, 3, 4 (parent 103) : masquées dans le blob**
(`word[10] = 0`, `word[7] = 0`). Leur contenu : fond `24_004` 539 (bande blanche
869×57), deux plaques rouges `28_001` 35 (159×56) et deux zones 149×20. Elles
sont le **bandeau d'événement** allumé par `FUN_004c92c4` sous condition
horaire au niveau 1 — le lot 1 les avait prises pour la barre (U046).

## 5. Les deux montants

- Format : `FUN_00730534` mode sans signe, `coin_price::amount(lang, valeur)`
  (`MainNumberSeperator1000`, research/90).
- Valeurs : `00808580(0)` et `00808580(1)`, soit `UI+0x4d8 → +0x18 → +0 / +4`.
  `0080834c` initialise un profil neuf à **5000** et **20** (research/98).
- Dessin : police slot `0x51b` = `1_001`, palette 0, alignement 3, opacité
  255, largeur de la fiche, profil latin (research/98). `FUN_0055e820` calcule
  `x + w/2, y + h/2` pour une fiche type 7.
- La liaison `00808580 → 00730534 → 00542f48` est prouvée sur P19
  (`005fa804`, `005faa78`, `006099bc`). Le lecteur **des fiches 1 et 3 de
  19_000** reste non établi (U041) : c'est le bras P0 de `0055e820`, table de
  dispatch illisible dans le dump. Mais l'emplacement et la valeur sont ceux
  des boîtes 59 et 60.

## 6. Autres éléments du HUD

- Zones tactiles 190 et 192 (fiches 2 et 4, 149×20, `word[7] = 0`) :
  `FUN_00553e64` n'appelle `FUN_005540c4` que si `type == 7 && word[7] != 0`,
  et `FUN_005540c4` ne traite que les fiches 0x12, 0x15, 0x51, 0x59, 0x6a,
  0x6c. Aucun écrivain de `word[7] = 1` sur ces deux fiches dans le dump
  (U044 confirmée : zones inertes dans le binaire).
- `UI+0xa33` : mis à 1 par `FUN_0048c6b4` et remis à 0 par `FUN_00499b44`
  (`param_2 & 1`, U029/U042).
- Niveau, XP, nom, VIP, avatar : aucune fiche de 19_000 ne porte de valeur de
  texte sourcée (ni nom de profil, ni chaîne VIP) → U047.

## 7. Correctif du client (`crates/reborn-app/src/loading/hud.rs`)

- `BAR_ROWS` = [5, 6, 7, 11, 12, 13, 15, 67, 93, 94] (fiches visibles du blob,
  ordre croissant, comme `0055e500`), racine 7 (plaque gauche, x = 7).
  `bar_plate` (atlas `24_004`) et `bar_avatar` (`42_003` 0) optionnels.
- Les deux montants sont peints dans les fiches 59 et 60
  (`bar_amount_center`, `bar_wallet`) avec la police `1_001` et
  `coin_price::amount`, depuis `FirstFamily::market_balances()` (5000 / 20 sur
  profil neuf).
- Les fiches 0, 1, 3 (bandeau d'événement) ne sont plus peintes.

Tests (`cargo test --locked -p reborn-app hud`) : 55 réussis, 1 ignoré.
