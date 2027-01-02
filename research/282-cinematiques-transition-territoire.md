# 282 — Cinématiques de transition : décor (niveau 11), territoire (43), extension 2 (50)

Suite du lot « grands contenus ». Le propriétaire signale deux cinématiques
manquantes : **le bateau pirate qui arrive à côté du village** et **l'agrandis­
sement de la taille du territoire**. Les deux passent par le même aiguillage
`00505f54`, appelé depuis la chaîne de `004e7784` (research/278 §2).

Sources : dump `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr … --show`), cache privé
`/var/tmp/reborn-p55.qVWSpREh`, APK possédé (hors dépôt).

## 1. `00505f54(ui, cas)` — la porte commune

Gardes communes : `FUN_00642ca4()` rend une chaîne vide, `UI+0xf56 == 0`,
`UI+0xa24 == 0`, `UI+0x11fe8 == 0` (donc **hors Dino World**).

| cas | condition de niveau | drapeau | autre garde | appelle |
|---:|---|---|---|---|
| 2 | niveau **> 10** | `0x13` libre | `DAT_01986044 >= 0` | `00507fac` |
| 3 | niveau **> 42** (`0x2a`) | `0x14` libre | `DAT_01986044 >= 1` | `005094cc` |
| 4 | niveau **≥ 50** (`0x32`) | `0x15` libre | `DAT_019ac291 == 0` et (`FUN_00746500() & 1 == 0` ou `DAT_01986044 == 2`) | `0050a68c` |

Chaque cas pose `UI+0xa24 = 1` avant d'appeler la série : une seule passe.

## 2. Le « bateau pirate » = `Dialog_BGTransition_*`

Il n'existe **aucune** cinématique de navire : les 20 clés
`Dialog_Pirate_Gutt/Squint/Shira_*` n'ont aucune référence (research/280).
La cinématique qui accompagne l'arrivée du bateau est la **transition de
décor** du niveau 11 :

- `Dialog_BGTransition_Popup` (interjection) puis
  `Dialog_BGTransition_Dialog_01` … `_07` (sept répliques : Ellie, Peaches,
  Manny, Sid, « … on dérive ? », « On dérive ? Cool ! »).
- Mise en scène dans `00507fac` : `006f3e5c` panoramique vers la case
  `(-4, 7)` au zoom `0x400ccccd` (2,2), `006f3cec` cadre l'acteur 4, attentes
  `006f3c24` de `0x5dc` (1500 ms) puis 1000 ms, second panoramique vers
  `(-16, 21)` (hors grille : la mer).
- Le décor change ensuite : `amz/start_update.data` (chargé par `004bba68`
  dès que la clé 19 `FirstUpdateMap` est marquée) contient
  `spe_pirate -19 15 0 0 0 0`, absent de `start.data`. Les fonctions qui
  marquent cette clé (`0050b4b4`–`0050b4fc`) sont **hors dump** (trou
  `0x50a68c`→`0x50b708`) : le client ne bascule pas encore de carte (U105).

## 3. L'agrandissement du territoire = `Dialog_LandExpansion*`

`005094cc` (niveau > 42). Clés, dans l'ordre exact des appels `00457c9c` :

| # | clé | (portrait, côté) |
|---:|---|---|
| 1 | `Dialog_LandExpansionIntroDialogueSid` | (0, 1) |
| 2 | `Dialog_LandExpansionDialogueManny1` | (1, 1) |
| 3 | `Dialog_LandExpansionDialogueSid1` | (0, 0) |
| 4 | `Dialog_LandExpansionDialogueManny2` | (1, 1) |
| 5 | `Dialog_LandExpansionDialogueSid2` | (0, 0) |
| 6 | `Dialog_LandExpansionDialogueManny3` | (1, 1) |
| 7 | `Dialog_LandExpansionDialogueSid3` | (0, 0) |

Les sept appels `006f36cc` sont du type « 30 arguments » : l'indice de portrait
est l'argument 13, le côté l'argument 15, le fond `0x12e` (302).

## 4. `Dialog_Expansion2_01..05`

`0050a68c` (niveau ≥ 50) : `Dialog_Expansion2_01` … `_05`, fond `0x12e`,
côtés/portraits relevés `(4, 1)`, `(1, 1)`, `(2, 0)`, `(0, 1)`, `(4, 0)`.
Les deux derniers appels `006f36cc` de la fonction portent
`MessageCashConfirmCancel` / `MessageCashConfirmYes` : la série se termine par
une confirmation, non réimplémentée (U106).

## 5. Portraits de la transition de décor : argument absent

Les huit appels `006f36cc` de `00507fac` n'ont que **neuf arguments** : ni
type, ni portrait, ni côté, ni fond. Le client pose donc `(0, 0)` pour les
sept répliques (leur valeur par défaut) — le portrait affiché est toujours
l'indice 0 (frame 8 de `26_003`, Sid), alors que la série fait parler Ellie,
Peaches, Manny et Sid. C'est une **limite**, notée U118 : sans les arguments,
l'affectation par réplique ne peut pas être déduite de cette version du dump.

## 6. Implémentation

`crates/reborn-app/src/loading/village_levels.rs` :

- `CHAIN_STORY` reçoit les trois branches, dans l'ordre de la source :
  `15@9 (0x10)`, `100@11 (0x13)`, `101@43 (0x14)`, `102@50 (0x15)`, puis
  `18@14`, `19@20`, `16@32`, `17@34` ;
- `intro::story_key` nomme les séries 100 (`Dialog_BGTransition_Dialog_%02`),
  101 (table `LAND_EXPANSION_KEYS`) et 102 (`Dialog_Expansion2_%02`).

Tests : `la_chaine_n_ouvre_qu_une_fois_par_drapeau` (huit lignes, drapeaux
distincts), `un_niveau_sans_histoire_n_ouvre_rien` (retire 11 et ajoute 45, 49)
et `les_series_de_transition_nomment_leurs_repliques`.

Vérifié en jeu (écran virtuel, captures hors dépôt) : niveau 13 → montée au
14 par le bouton `+1` du menu `F1` → `Dialog_BGTransition_Dialog_01` « Ellie !
Peaches ! Ca va ? » puis les sept répliques, portrait à gauche.

## 7. Limites

- U118 : portrait et côté des sept répliques de `00507fac` (arguments absents
  des appels `006f36cc`).
- U105 : bascule de carte `start.data` → `start_update.data` (clé 19
  `FirstUpdateMap`, fonctions `0050b4b4`..`0050b4fc` hors dump) : le bateau
  pirate n'apparaît donc pas encore dans l'eau du client.
- U106 : confirmation de fin de `Dialog_Expansion2_*`
  (`MessageCashConfirmYes/Cancel`).
- `Dialog_BGTransition_Popup` n'est pas joué : le client ne peint pas la file
  d'interjections seule.
- Les niveaux 43 et 50 n'ont pas été parcourus en jeu (seul le test unitaire
  couvre la chaîne).

## 8. Bascule de carte après la cinématique (U105 levée en partie)

`0050b494(ui, cas)` — atteinte par `LAB_0050b420` (cas 2), `LAB_0050b47c` (3),
`LAB_0050b48c` (4), désassemblées dans l'ELF (`0x40b494`) — marque la clé de
récit 19, 20 ou 21 (`00643b50` puis `006869b4`), puis appelle
`004bb754(ui, 1, 0)` : la carte est rechargée. La table `003c8280` donne
`UI+0xa10` → fichier (research/97 §1) : 1 `start.data`, 2 `start_update.data`,
3 `start_update2.data`, 4 `start_update3.data`, 6 `start_dino.data`.
`0050b5a0(ui, 3|4)` joue `sfx_large_iceberg_collision` (chaîne à `0x155df72`) :
le son du continent qui heurte le village.

Le client applique désormais la variante à la fermeture du récit
(`Levels::map_level` → `LoadingScreen::reload_map_if_needed`). Vérifié en jeu :
après les sept répliques de la transition, le décor est celui de
`start_update.data` (celui qui porte `spe_pirate`). Restent hors client le son
et le bercement du bateau (`00533d54`/`00533f2c`, `0065bfd0`/`008697e0`).

## 9. Chargement de `start_update.data` (U108)

`Projection::load_map(…, 2)` échoue ; trois refus successifs, levés un par un :

1. `spe_pirate` : type 3 **sous-type 3**, priorité de tri inconnue
   (`map_priority` ne traitait que (3,0|1)). Prise sur la famille type 3 → 3.
2. planche `52_000` (sprite 300) : `006e21f8` ne traite que les indices 2 à 7
   de `/52` ; 300 et 301 restent à l'échelle native.
3. `dino_iceportal_idle` : type 3 sous-type 5 (priorité prise sur la famille)
   puis **animation 8 absente de `58.pak_007`** tel que le client la lit —
   c'est ce dernier point qui bloque encore la carte.

Conséquence : après la cinématique de transition, le décor reste celui de
`start.data` et **le bateau n'apparaît pas**. Le reste (ordre des clés, bascule
`UI+0xa10`, sons `sfx_large_iceberg_collision`, bercement `00533d54`) est prêt.

## 10. Planches absentes (U109)

Le décor mis à jour se charge : 453 des 454 objets, seul `dino_iceportal_idle`
(animation 8 absente de `58.pak_007`) est sauté et signalé. Mais les planches
du bateau et du Dino World sont des **stubs** dans le cache :

| planche | méta | texture | rôle |
|---|---:|---:|---|
| `52.pak_000` | 75 o (1 anim, 1 frame) | 288 o | `spe_pirate` |
| `58.pak_007` | 75 o | 288 o | portail Dino, décor Dino |
| `60_000`… | 75 o | 288 o | décor Dino |
| `58.pak_006` (référence réelle) | 21 089 o | 518 850 o | eau de `start.data` |

Les packs `52`, `58`, `60` ne sont pas dans l'APK extrait (seul `60`, 1 166 o,
y figure) : ces contenus sont téléchargés par le jeu. Le bateau est donc placé
à `(-19, 15)` mais **aucune texture** ne permet de le peindre : rien n'est
dessiné à sa place.

## 11. Les vraies planches sont dans les packs `.amz` téléchargés (U109 levé)

Le cache p55 avait des **stubs** (75 o) pour `52.pak_000`, `58.pak_007` et
`60_*` parce que l'APK ne contient que ces stubs : le contenu lourd est dans
les packs `.amz` que le jeu télécharge (`~/Downloads/IceAgeVillage_*_ETC_*.amz`,
même conteneur que `iav_data.amz` : en-tête `00 00 1C D4` + `version: 101`).

Extraction reproductible (hors dépôt) :

```bash
# 1. les packs 52 / 58 / 60 d'un .amz téléchargé
REBORN_TEST_AMZ=~/Downloads/IceAgeVillage_SamsungI9000_ETC_350i_003.amz \
  REBORN_TEST_OUT=/tmp/pack/assets \
  cargo test --locked -p reborn-app extraire_les_packs -- --ignored --nocapture
# 2. AuroraX -> blobs .bin
python3 tools/aurora_extract.py /tmp/blob52 /tmp/blob52out
# 3. blobs -> meta + textures (dans un cache jetable)
cargo run -p reborn-import -- /tmp/blob52out /tmp/cachetest
# 4. copie des 30 planches réelles dans le cache du jeu
#    meta/52.pak_00N.bin, textures/52.pak_00N.png, 58.pak_00N, 60_00N
```

Résultat dans le cache p55 : `52.pak_000` = 13 050 o / 4 236 061 o de texture
(contre 75 o / 288 o), `58.pak_007` = 3 265 o / 1 647 560 o, `60_000` = 1,6 Mo.

`carte 2` (`start_update.data`) se charge alors **en entier** : 454 objets
au lieu de 453, plus aucun objet sauté. Le bateau `spe_pirate` est peint à la
position monde `(-816, 48)` (case `(-19, 15)`), visible en déplaçant la caméra
vers l'ouest depuis le village.

Capture de contrôle : test `carte2_capture` (`REBORN_TEST_MAP`, `REBORN_TEST_OBJ`).

## 12. Décor du monde des dinosaures (`start_dino.data`)

Même cause : `meta/56_000.bin` (et donc la planche 500, `deco_up7crystal_*`)
était un stub de 75 o dans le cache. Le pack `56` du `.amz`
`ETC_350i_003` (2 939 073 o → 10 planches) a été converti et copié dans le
cache. `sprite_archive(500)` donne `56_000` (46 + 2 × 5), et la branche `/56`
de `006e21f8` laisse l'indice 0 à `0x3faa3d71` = 1.33.

`carte 6` (`start_dino.data`) charge alors ses **869 objets** et se peint :
palmiers, rochers et crystal-`deco_up7crystal_*`.

## 13. Les quatre cartes chargent

`start_update3.data` (carte 4, niveau 50) se lit maintenant : la liste
d'objets annonce 1072 lignes pour 1071 objets, la dernière étant un `0` seul
(comme `start_dino.data`, 869 objets + un `0`). Le parseur ferme la liste sur
cette ligne (`parse_village`, test `ignore_la_ligne_zero_terminale`).

Les animaux (type 0) de la carte ne sont plus des refus : `walkers::load` les
prend déjà (`ani_sloth` (1, 8) dans la carte 3), le décor les saute pour ne pas
les peindre deux fois. `spe_pp_snowman` (type 3, sous-type 9) est classé comme
la famille attractions (U108).

| carte | fichier | objets | marcheurs |
|---|---|---:|---:|
| 1 | `start.data` | 759 | 2 |
| 2 | `start_update.data` | 454 | 2 |
| 3 | `start_update2.data` | 491 (492 − animal) | 2 |
| 4 | `start_update3.data` | 1070 (1071 − animal) | 2 |
| 6 | `start_dino.data` | 869 | 2 |

Aucun objet « non peint » sur les cinq cartes.

## 14. Rectification du 2 janvier — ordre des événements

La lecture ARM64 de la bibliothèque locale (ELF + 0x100000) complète le
dump. Aux appels 005080fc, 005083f0, 005085a4, 00508758, 0050890c,
00508ac4, 00508c78 et 00508e30, les écritures SP+18 et SP+28 donnent
respectivement (1,1), (1,1), (5,0), (0,1), (5,0), (2,1), (1,0), (4,1).
Le premier est le popup. La fin 0050b428 libère le verrou, sans changer
de carte. 0050b420, 0050b47c et 0050b48c appellent 0050b494 **entre**
l'introduction et la suite. Cette fonction marque le drapeau, recharge,
règle le zoom minimal et place la caméra en (−6,−6) à 0050b528–564.

006f45e4 et 006f46c4 séparent la durée de déplacement (+40, 00869888)
de la secousse (+3c, 008699e0). 008699fc utilise 1000 ms si la durée
est nulle et applique 15 × 0072ac1c par axe pendant la secousse.
Bornes 0,7 et 1,7 du profil de 004a5bb0 (recherche 107).

- 00507fac après validation du popup, cadrage (−4,7), Scrat et secousse
  de 2500 ms, carte 2, pause 1500 ms, trajet de 2500 ms vers (−16,21),
  pause 1000 ms et sept répliques.
- 005094cc et 0050a68c après leur première réplique, 0050b5a0 lance
  une secousse de 900 ms. La file demande la carte 3 ou 4, attend
  1500 ms puis vise (64,64) ou successivement (0,85), (105,105),
  (77,−6), à raison de 2500 ms par trajet. Pause finale de 1000 ms.
  Le chevauchement de la secousse de 900 ms avec la pause reste à mesurer.
- 00505f54 cas 4 exige isHDPlusData (00746500) **ou** profil 2.
  Les clés Cancel/Yes apparaissent aussi dans les appels intermédiaires
  de type 4. Elles ne prouvent pas un panneau de confirmation distinct.

Ces conclusions remplacent les hypothèses des §1 à 7. Le temps exact de
traitement inter-image et le son restent à comparer sur appareil.

## 15. P3 et fonds des répliques

006f4858 puis 006f4ae8 distinguent le type 0 (P3, côté 1, bloc court
17–21, sans titre) du type 4 (P55). Les trois premières interventions
sont de type 0. Le champ +88 remplace la planche de la rangée 0 de P55.
Relevé de SP+30 dans 004e7784, 004fdbac, 004fed2c, 005008a0 et les
trois transitions, avec les couples du §14 pour le niveau 11.

| Fond | Séries |
|---|---|
| 302 | 18, 100, 101, 102 |
| 303 | 3, 5, 6, 7, 9, 11, 15, 17, 19 |
| 305 | 8, 10, 12, 14, 16 |
| 306 | 4, 13 |

Les packs 26 et 30 de ETC_350i_002 donnent les portraits complets
26_003 et les fonds 30_002, 30_005 et 30_006. Le blob 30_003 de cette
variante est identique octet par octet à celui du cache P55. Procédure
du §11 avec REBORN_TEST_NAMES=26,30 et ces quatre paires meta/textures
dans le dossier voisin nommé comme le cache suivi de `.story`.

## 16. Rechargement en jeu

La carte 3 annonce zéro parcelle. La recherche d'une case pour l'aperçu
initial du tutoriel y échoue, comme sur la carte 4. Le test hors écran
sans boutique ne passait pas par cette branche. 0050b494 rappelle
004c743c après 004bb754. On garde les parcelles et les placements du
joueur en mémoire, avec leur production et leurs occupants, et on recharge
le décor sans recalculer la case de départ du tutoriel.

## 17. Portrait du popup

005e1844 cas 3 écrit dans la rangée 18 (+90, champ +0c) la frame de
0165b580 indexée par UI+b1c. Les trois indices employés 1, 0, 4 donnent
1, 0, 4 de 24_002. La flèche de la rangée 20 et la palette 0 du texte 21
suivent 00576124–00576174 (recherche 258).
