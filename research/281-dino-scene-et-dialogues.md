# 281 — Dino World : bascule, scène et dialogues (état des sources)

Premier volet du lot « grands contenus » pour le Dino World ; complète
[277](277-dino-world.md) et [278](278-cinematiques-dialogues.md). Sources :
dump `~/tmp/reborn-exports/all.txt`, cache privé
`/var/tmp/reborn-p55.qVWSpREh` (`amz/start_dino.data`, `tables/21_001.bin`,
`meta/60_0xx.bin`), `tools/cases.py`.

## 1. La données de carte se lit avec le même décodeur

`amz/start_dino.data` (28 563 octets) et `amz/start.data` (24 078 octets) ont
la même structure texte : bornes `0 0 11000 11000`, nombre de parcelles, la
liste des parcelles, le nombre de placements, puis une ligne de **7 jetons**
par placement.

| | `start.data` | `start_dino.data` |
|---|---:|---:|
| parcelles | 2 : `(0,0)`, `(7,0)` | 4 : `(0,0)`, `(0,7)`, `(7,0)`, `(7,7)` |
| placements | 759 | 869 |
| 7e jeton | `-1` | `0` |
| noms distincts | 62 | 62, tous présents dans `21_001` |

Le décodeur `parse_village` suffit donc. Ce qui bloque, c'est le chargement de
la **scène** : `Projection::load` lit `amz/start.data` en dur, et surtout
`Sheet::load` refuse (renvoie `None`) les planches du décor Dino.

## 2. Décor : archives `58_007` et `60_000`…`60_008`

Les 100 éléments `dino_*` de `21_001` portent `sprite_id ∈ {607, 700…704,
706…708}`. `sprite_archive` (déjà décodée) les envoie sur `58_007` et
`60_000…60_008`, tous présents dans le cache (`meta/` + `textures/`).

Échelles, `FUN_006e21f8` (appelée par `006e1f58` avec l'archive et l'indice) :

- `/58` : indice 6 (sprite `606`) → `2.0`, les autres indices admis → `1.33` ;
- `/60` : garde `i == 11 || i|1 == 13 || i == 10 || (i|7) == 7`, donc seuls
  `{0, 7, 10, 11, 12, 13}` sont traités ; parmi eux `{0, 10, 12, 13}` → `2.0`
  et `{7, 11}` → `1.33`.

Point délicat : la fonction **retourne sans rien écrire** pour les autres
indices, et c'est l'appelant (`FUN_006e1f58`, via `FUN_0079523c` /
`FUN_0079521c`) qui garde son échelle. Cette échelle par défaut n'est pas
lue → U102. Le client ne charge donc pas encore ces planches.

## 3. Bascule (U091) : la moitié décodée, la moitié manquante

| Adresse | Rôle |
|---|---|
| `008b7e00` | gestionnaire d'événement ; appelle `008184a0` |
| `008184a0` | construit la confirmation : titres `MainIce_World` / `MainHelp_Gameplay_DinoWorld_Title`, élément `MainItem_World`, textes `MessageToDinoWorld` / `MessageToIceWorld`, boutons `MessageCashConfirmYes/Cancel`, puis `006f36cc(0,0,&019ac3a8,1,0,…,FUN_004d0e30,0)` |
| `004d0e30` | réponse : `UI+0x11fe8 == 0` → `004a5b58(p, 8)`, sinon `004a5b58(p, 9)` |
| `004a5b58` | `*(int *)(p+0xd10) = résultat`, `*(char *)(p+0xd14) = 1` |
| `00495fd0` | consomme : 8 → `00746020(2, …)`, 9 → `00746020(1, …)` (transition), puis déplace le résultat dans `UI+0xd0c` |
| `004cab74` | masque `0x340` = {6, 8, 9} : états bloquants de la boucle |

Le drapeau de monde `UI+0x11fe8` : écrivains connus `004878e8` (init = 0),
`0050e170`, `00525ff0` (= 0, avec `0x11fe9 = 1` et `land_lock`). **Aucune
écriture à 1 dans le dump.** Le seul candidat est le callback `LAB_00525008`
de `00620ddc`, situé dans le trou non décompilé `0x523f1c–0x5250d4`. C'est
cette écriture qui manque pour entrer dans le monde : U091 reste **ouvert**.

## 4. Dialogues

### `Dialog_DinoWorldDialog1_*` — `00501ca8`

Garde : `0x14 < *(int *)(*(long *)(ui+0x4c0) + 0x280)` (niveau ≥ 21),
drapeau `0x19` lu par `00834544` (nul), `UI+0xb34` nul. Douze répliques, le
fond vaut `0x131` (305) et les couples (portrait, côté) donnés en arguments 14
et 16 des appels `006f36cc` sont :

`(0,0) (11,1) (0,0) (0,0) (11,1) (0,0) (11,1) (0,0) (11,1) (0,0) (11,1) (0,0)`

Chaque réplique reçoit **deux boutons** : `MessageCashConfirmCancel` et
`MessageCashConfirmYes` (arguments 24 et 25). C'est donc une série de
confirmations, pas une file linéaire comme les séries de niveau déjà livrées.
Le client n'a pas de widget P55 à deux boutons : **non implémenté** (U103).

Portrait 11 = frame 20 de `26_003` (table `0165b5e0`), hors de
`PORTRAIT_FRAMES` du client (indices 0 à 7 seulement, les indices 8 à 10
rendant la frame 0, vide).

### `Dialog_DinoWorldDialog0_*` — `005060c8`

Garde `UI+0xd14 == 0 && UI+0xf56 == 0` et (`niveau > 0x22` (34) **ou**
drapeau `+0x350`), puis `FUN_00642ca4` nul et `FUN_006420..(+0x954) < 1` :
cinq répliques, une seule fois (`+0xb34`, `+0xa25`). `005060c8` est appelée
par `0052e4cc`, elle-même sans appelant dans le dump (tick indirect).

### `Dialog_DinoWorldUnlockPrompt` et `Dialog_BuckIce_Level%i` — `00620ddc`

Au-delà du niveau `0x18` (24), avec `00642ca4` nul, la fonction construit
`Dialog_DinoWorldUnlockPrompt` ; sinon `Dialog_BuckIce_Level%i` avec le niveau
courant. `00620ddc` **n'a aucun appelant** dans le dump : appel indirect, et
le callback positif `LAB_00525008` est hors export.

## 5. Ce que le client fait maintenant

Rien de nouveau pour le Dino World : `market_catalog_for_world()` (filtre
`list_a`), les parcelles par monde (`World::Dino` → `IceAgeDinoMap`) et
`DinoWorldProgress` restent ceux du lot précédent. Aucune scène, aucun
dialogue, aucun choix de monde n'est ajouté tant que la source manque —
conformément à la règle « ce qui n'est pas décodé n'est pas présenté comme le
jeu ».

## 6. Limites

- U091 : écriture `UI+0x11fe8 = 1` (callback `LAB_00525008`, trou
  `0x523f1c–0x5250d4`).
- U102 : échelle par défaut des planches `/60` et `/58` hors table de
  `006e21f8` (valeur laissée par l'appelant).
- U103 : `Dialog_DinoWorldDialog1_*` (confirmation à deux boutons) et
  `Dialog_DinoWorldDialog0_*` (garde niveau > 34 ou drapeau `+0x350`).
- Aucune capture de l'original du Dino World n'a été comparée.
