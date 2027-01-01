# Lot `extraction-cdn` — dépouillement de l'archive CDN d'Ice Age Village

> Lot du 1er janvier 2027, branche `agent/extraction-cdn`.
> Travail en français. Aucune valeur inventée : chaque chiffre a une source
> (fichier, table, clé `.LANG`, format décodé). Toutes les données
> propriétaires restent **hors dépôt** : `~/iav-cache-cdn/`.

## 0. Ce qui a été livré

| Livrable | Emplacement |
|---|---|
| Notes de format (conteneur DLC, `iris-config`, packs `.amz`) | [`research/263-dlc-gamecontent.md`](../../research/263-dlc-gamecontent.md) |
| Outil d'extraction des DLC | [`tools/iadlc_extract.py`](../../tools/iadlc_extract.py) |
| Blobs DLC extraits (359, 457 Mo) | `~/iav-cache-cdn/dlc/` + `index.json` |
| Tables `21_001` 2015 décodées | `~/iav-cache-cdn/tables-2015/` |
| Packs `.amz` concaténés | `~/iav-cache-cdn/packs/` |
| Listes d'objets serveur | `~/iav-cache-cdn/iris-config/` |
| Tableaux de travail (animaux, objets) | `~/iav-cache-cdn/rapport-animaux-2015.tsv`, `rapport-objets-iris.tsv` |

**Résultat principal : les 36 animaux qui manquaient à notre `21_001` sont
retrouvés avec leur enregistrement complet** (libellé EN/FR, planche, anim,
habitats, `sfx`). La source est la table `21_001` des packs de version
`3.5.0i` / `3.5.2p` (2015). Le rapport détaillé est au §7.

## 1. Inventaire de l'archive CDN

Fichiers relevés dans `~/Downloads` (tous hors dépôt) :

| Famille | Fichiers | Taille |
|---|---|---|
| Packs de version `IceAgeVillage_*_ETC_<version>_NNN.amz` | 108 | 8,632 Go |
| Archives DLC `IADLC*.zip` | 30 | 2,218 Go |
| Miroirs CDN `Ice_Age_Village_Iris_{beta,extra,gold}_1.zip` | 3 | 2,049 Go |
| `iris-config.zip` | 1 | 132 Ko |
| Divers `device_high.zip`, `extra.zip` | 2 | 2,4 Ko |
| **Total** | **144** | **12,898 Go** |

Les `.amz` de version sont découpés en trois morceaux `_001` / `_002` /
`_003` qu'il faut **concaténer dans l'ordre** avant lecture (même famille que
`iav_data.amz`, [07](../../research/07-amz-data.md)).

### 1.1 Versions présentes (nom de fichier → version)

Le nom porte la version : `340j` = `3.4.0j`, `352p` = `3.5.2p`, `369a` = `3.6.9a`.

| Série Samsung I9000 (`ETC_<version>`) | Morceaux | Taille |
|---|---|---|
| 2.5.0i / 2.5.0j / 2.5.0L | 1 / 1 / 1 | 93–219 Mo |
| 2.6.0f | 6 | 223 Mo |
| 2.8.0m | 3 | 224 Mo |
| 2.9.0o / 2.9.0r / 2.9.1a | 3 / 1 / 3 | 110–251 Mo |
| 3.0.0g / 3.1.0j | 3 / 3 | 257–266 Mo |
| 3.2.0c / 3.2.0l / 3.2.1a | 1 / 3 / 3 | 123–276 Mo |
| 3.3.0j / 3.3.1c / 3.3.1g / 3.3.2e | 3 / 1 / 3 / 1 | 124–278 Mo |
| **3.4.0j** / 3.4.0l / 3.4.2a / **3.4.2b** | 3 / 1 / 1 / 3 | 128–288 Mo |
| **3.5.0i** | 3 | 306 Mo |
| 3.5.2f / **3.5.2p** / **3.5.3a** | 1 / 3 / 1 | 68–307 Mo |
| 3.5.6d / 3.5.7a | 1 / 1 | 102 Mo |
| 3.6.1a … 3.6.9a | 8 fichiers `_002` seuls | 105 Mo chacun |

Autres familles présentes : `HD+`, `HD-`, `HD+-`, `DLC11`–`DLC17v3`,
`backgroundInstall_{low,med}`, `LG_P999`, `iphone`, `NexusPlayer`, `GAND`,
`Samsung_i9000`, `IAV_ANMP_v017`, plus des variantes numérotées
(`HD+-6725810`, …).

Les fichiers `_002` isolés (3.6.1a → 3.6.9a) ne peuvent pas être lus : le
morceau `_001` (en-tête) n'est pas dans l'archive.

### 1.2 Correspondance version ↔ date

Source : dossier `…/<id jeu>:<id app>:<version>:<plateforme>:<store>/` des
miroirs Iris, dont les noms de fichiers portent l'epoch de publication.

| Version | Première date observée | Dernière |
|---|---|---|
| 2.2.0f | 2013-11-07 | 2013-11-07 |
| 2.4.0e | 2014-01-15 | 2014-01-15 |
| 2.5.0a → 2.5.0j | 2014-02-18 | 2014-03-13 |
| 2.6.0c → 2.6.0h | 2014-03-28 | 2014-04-17 |
| 2.7.0f → 2.7.1e | 2014-05-17 | 2014-06-14 |
| 2.8.0a → 2.8.0k | 2014-06-24 | 2014-07-20 |
| 2.9.0a → 2.9.0m | 2014-07-31 | 2014-10-13 |
| 3.0.0d → 3.0.0m | 2014-11-24 | 2014-12-19 |
| 3.1.0j | 2015-02-09 | — |
| 3.4.0i | 2015-07-13 | — |
| 3.5.9a | 2019-11-14 | — |

Les autres versions (3.2.0l, 3.3.0j, 3.5.0i, 3.5.2p…) n'ont **pas** de date
sourcée dans l'archive : elles restent sans date (UNKNOWN U077).

## 2. `iris-config.zip` — la liste d'objets du serveur

Vrai ZIP (`store`), deux entrées JSON (format en
[263 §2](../../research/263-dlc-gamecontent.md)) :

| Date | Objets | `ANIMAL_FAMILY` |
|---|---|---|
| 2014-03-11 | 464 | 160 |
| **2015-08-24** | **758** | **253** |

### 2.1 Comparaison aux 217 animaux de notre `21_001` (3.6.9a)

Les 217 animaux de notre table sont **tous** dans la liste serveur. Il en
manque **36** :

`ani_brownhorse`, `ani_camel`, `ani_cassowary`, `ani_walrus`,
`ani_wildboar`, `ani_zebra`, `ani_volcanosaurus`, et les 29 `ani_upNN…` :

- **up20** (5) : `ani_up20candycanepenguin`, `ani_up20festiveseal`,
  `ani_up20holiday_allosaurus`, `ani_up20holiday_giganotosaurus`,
  `ani_up20holiday_parasaurolophus` ;
- **up21** (7) : `ani_up21bacchusaurus`, `ani_up21bonykiss`,
  `ani_up21gravel_king`, `ani_up21reveler_sloth`, `ani_up21secret_seagull`,
  `ani_up21true_love`, `ani_up21valentapir` ;
- **up22** (5) : `ani_up22candysaurus`, `ani_up22easter_rat`,
  `ani_up22eggolosaurus`, `ani_up22egguanadon`, `ani_up22nesting_rhino` ;
- **up24** (5) : `ani_up24cherry_blossom_elk`, `ani_up24flower_fox`,
  `ani_up24rosegator`, `ani_up24summer_llama`, `ani_up24summersaurus` ;
- **up25** (7) : `ani_up25circus_camel`, `ani_up25circus_giraffe`,
  `ani_up25circus_mammoth`, `ani_up25circus_pony`, `ani_up25circus_seal`,
  `ani_up25circus_zebra`, `ani_up25clownosaurus`.

### 2.2 Objets hors animaux : ce qui manque à nos tables

Comparaison des 748 objets non-monnaie de la liste du 24 août 2015 aux tables
`21_001`, `21_003`, `21_009`, `21_016`, `21_017` (3.6.9a) : **96 objets**
n'existent pas chez nous. Tableau complet :
`~/iav-cache-cdn/rapport-objets-iris.tsv`.

- **Habitats (2)** : `hab_dino_up25circus`, `hab_ice_up25circus`.
- **Bâtiments fun (14)** : `fun_up20carolers`, `fun_up20uglysweaterparty`,
  `fun_up21celebration_new`, `fun_up21second_line`,
  `fun_up21secretsweethearts`, `fun_up22carrot_patch`, `fun_up22easter_slide`,
  `fun_up22egg_hunt`, `fun_up24festival_float`, `fun_up24hedge_maze`,
  `fun_up24junepole`, `fun_up25circus_cannon`, `fun_up25circus_tightrope`,
  `fun_up25tiger_jump`.
- **Spéciaux (1)** : `vip_mystery_box`.
- **Décorations (43)** : `deco_up20…` (6), `deco_up21…` (16),
  `deco_up22…` (6), `deco_up24…` (8), `deco_up25…` (7) — liste complète dans
  le TSV.
- **Animaux (36)** : voir §7.

Il n'y a **aucun** objet `BUSINESS` dans la liste de 2015 (la catégorie a été
renommée `FUN_BUILDING` entre-temps).

## 3. Les archives DLC `IADLC-*.zip`

Format décodé et documenté en [263 §1](../../research/263-dlc-gamecontent.md) :
en-tête « GameContent » (records de 108 octets terminés par la signature
`a1 d9 53 51 00 00 00 8c` et deux `u64` d'intervalle), blobs **zlib**, puis
flux **LZMA « alone »** précédés de `0x7f`.

Extraction complète avec `python3 tools/iadlc_extract.py --input ~/Downloads
--pattern 'IADLC*.zip' --output ~/iav-cache-cdn/dlc` :

- **30 fichiers**, **1 046 flux LZMA**, **359 blobs uniques** (dédoublonnés par
  SHA-256), **457 Mo** décompressés ;
- **356 blobs sur 359** commencent par la signature BSPRITE `df 05…` : ce sont
  des **planches de textures ETC1** ([05](../../research/05-bsprite-v5.md)) ;
  les 3 restants font 4 octets chacun ;
- **aucune table** (pas de `21_0xx`), et **aucun nom** dans les blobs
  (recherche de chaînes imprimables : 0 résultat).

Conclusion : les DLC contiennent bien les **sprites** d'événement, mais le
conteneur ne porte **pas** la correspondance blob ↔ numéro d'archive. Un
animé d'événement ne peut donc pas être relié à sa planche par les seules
données DLC : c'est l'objet de l'UNKNOWN U078. Ce que les DLC apportent
réellement ici, c'est la **preuve que les planches existent** et leur volume.

## 4. Packs de version 2015 : comparaison des `21_001`

Après concaténation des morceaux et extraction des archives AuroraX internes,
la table `21_001` (chiffrée XTEA, clé `0x7FA1E9`) se lit avec le schéma
`ElementDef` de `crates/reborn-formats/src/tables.rs`.

| Pack | Enregistrements `21_001` | Noms d'animaux | Parseur `3.6.9a` |
|---|---|---|---|
| `3.4.0j` | 239 noms lisibles | 239 | **échoue** (schéma différent) |
| `3.4.2b` | 239 noms lisibles | 239 | **échoue** (schéma différent) |
| `3.5.0i` | **875** | 875 | OK |
| `3.5.2p` | **875** | 875 | OK |
| `3.5.3a` | = `3.5.2p` (MD5 identique) | — | — |
| `3.6.9a` (APK) | 768 | 217 animaux | OK |

- `3.5.0i` et `3.5.2p` ont la **même table** (fichier identique, MD5
  `3dbadb689dc0c2ea14987b3fa7a4bd2b`) : 875 enregistrements, dont **les 36
  animaux manquants** et 658 autres éléments (décorations, bâtiments…).
- `3.4.0j` / `3.4.2b` : 25 des 36 animaux sont présents (il manque les 4
  non-`up` restants et les 7 `up25…`). En revanche il contient 3 animaux que
  `3.6.9a` n'a plus : `ani_longdan_tiger`, `ani_rattlersaurus`,
  `ani_stagmoose`. Le schéma d'enregistrement de la branche 3.4.0 diffère
  (U079).
- `3.5.2p` contient **la totalité des 36 animaux** de la liste serveur — y
  compris les `up25` du cirque, absents du 3.4.0.

## 5. Les arts de promotion

Les trois miroirs `Ice_Age_Village_Iris_{beta,extra,gold}_1.zip` contiennent
les visuels de campagnes du CDN : **4 437 fichiers `PPMT_*`** répartis en
**341 campagnes**, sur 16 langues (`AR DE EN ES FR ID IT JA KO PT RU TH TR VI
ZH ZT`) et un seul format, `LANDSCAPE`.

Répartition par période/événement (échantillon, liste complète extractible par
`PPMT_*`) :

| Thème | Campagnes |
|---|---|
| Cirque | `PPMT_IAV_IG_CIRCUSEVENTITEMSV1…V10`, `IAPCIRCUSEVENTV1…V3` |
| Pâques | `EASTEREVENTV1…V14(+US)`, `EASTERANIMALSV1…V7`, `EASTERPROMOV1`, `EASTERIAP2XMOREALL` |
| Halloween | `HALLOWEENEVENTCOLLECTPUMPKINS`, `NEWHALLOWEENANIMALS50POFF`, `LASTCHANCEPUMPKINS`, `PUMPKINCARVINGEXTRATOKENS` |
| Fête des fleurs | `FLOWERFESTIVALCOLLECTDAISIESV1…V3`, `FLOWERFESTIVALSECRETGARDEN(+50OFF/70OFF)`, `FLOWERRESALEV1…V4` |
| Saint-Valentin | `VALENTINESDAYEVENTV1…V7`, `VALENTINESEVENT` |
| Hiver / fêtes | `HAPPYHOLIDAYS`, `HOHOHO`, `HOLIDAYPARTYV1…V7`, `HOLIDAYTREE`, `SANTAHATS` |
| Nouvel an chinois | `CNY11`, `CNY12`, `CNY21`, `CNY22`, `CNY31`, `CNY32`, `HAPPYCHINESENEWYEAR` |
| Offres IAP | `*ACORNSOFFER`, `BUNDLE(+AUD/CAD/GBP/MXN)`, `VIPBUNDLE`, `WELCOMEBUNDLEAB` |

Les noms de campagne portent le code événement des animaux manquants
(`CIRCUSEVENT`, `EASTERANIMALS`, `FLOWERFESTIVAL…SECRETGARDEN`) : c'est une
confirmation indépendante du thème de chaque lot d'animaux.

Les mêmes ZIP contiennent **28 listes `game_object_*`** supplémentaires
(2013-12 → 2019-11). La progression `ANIMAL_FAMILY` y est monotone :
140 → 152 → 160 → 191 → 209 → 214 → 219 → 226 → 233 → 239 → **253**. **253 est
le maximum** publié par le serveur : la liste du 24 août 2015 est la
référence complète.

## 6. Ce qui a été écarté

- `extra.zip` (`hgdv.data`, 2 310 o de zéros) et `device_high.zip`
  (`hgdv.data`, 0 octet) : contenu nul, aucune information.
- `IADLC-6317953.zip`, `IADLC-6340064.zip`, `IADLC.zip` : patches de 354 à
  960 octets, charge utile 7z d'un seul fichier `IADLC.zip_pack` (pas de
  contenu de jeu).
- Tables `21_0xx` autres que `21_001` : non comparées dans ce lot (la
  comparaison `21_002` / `21_003` reste à faire, cf. U080).

## 7. Rapport final — les 36 animaux récupérés

Source de chaque ligne : enregistrement `ElementDef` de la table `21_001` du
pack `3.5.2p` (`~/iav-cache-cdn/tables-2015/352p.amz.21_001.json`), libellés
dans les `.LANG` de l'APK (`22.pak_000` = EN, `22.pak_001` = FR), catégorie
`ANIMAL_FAMILY` de `iris-config`.

Colonnes : **planche** = archive résolue par
`reborn_formats::tables::sprite_archive(sprite_id)` (`46 + 2·(id/100)`, blob
`id % 100`) et **anim** = index d'animation du même enregistrement ;
**habitats** = nombre d'habitats acceptés (`list_strings`) ; **habitat
d'événement** = premier habitat propre à l'événement.

| Nom interne | Libellé EN | Libellé FR | Événement | Planche + anim | Habitats | Habitat d'événement |
|---|---|---|---|---|---|---|
| `ani_brownhorse` | Brown Horse | Cheval marron | XMAS | `46_008.bin` anim 8 | 22 | `hab_dino14_holidayhabitat` |
| `ani_camel` | Camel | Chameau | XMAS | `46_008.bin` anim 19 | 17 | `hab_dino15soccerhabitat` |
| `ani_cassowary` | Cassowary | Casoar | XMAS | `46_008.bin` anim 19 | 23 | `hab_dino14_holidayhabitat` |
| `ani_up20candycanepenguin` | Candy Cane Penguin | Manchot sucre d'orge | XMAS | `46_008.bin` anim 32 | 24 | `hab_dino14_holidayhabitat` |
| `ani_up20festiveseal` | Festive Seal | Phoque des fêtes | XMAS | `46_008.bin` anim 32 | 22 | `hab_dino14_holidayhabitat` |
| `ani_up20holiday_allosaurus` | Holiday Allosaurus | Allosaure des fêtes | XMAS | `46_008.bin` anim 32 | 14 | `hab_dino14_holidayhabitat` |
| `ani_up20holiday_giganotosaurus` | Holiday Giganotosaurus | Giganotosaure des fêtes | XMAS | `46_008.bin` anim 32 | 14 | `hab_dino14_holidayhabitat` |
| `ani_up20holiday_parasaurolophus` | Holiday Parasaurolophus | Parasaurolophe des fêtes | XMAS | `46_008.bin` anim 32 | 30 | `hab_dino14_holidayhabitat` |
| `ani_up21bacchusaurus` | Bacchusaurus | Bacchusaure | XMAS | `46_008.bin` anim 36 | 14 | `hab_dino14_holidayhabitat` |
| `ani_up21bonykiss` | Bonykiss | Bête à bisous | VALENTINE | `46_008.bin` anim 37 | 18 | `hab_ice31_holidayhabitat` |
| `ani_up21gravel_king` | Gravel King | Chalicothère roi | XMAS | `46_008.bin` anim 36 | 16 | `hab_ice31_holidayhabitat` |
| `ani_up21reveler_sloth` | Reveler Sloth | Paresseux fêtard | XMAS | `46_008.bin` anim 36 | 21 | `hab_ice31_holidayhabitat` |
| `ani_up21secret_seagull` | Secret Seagull | Mouette secrète | VALENTINE | `46_008.bin` anim 37 | 23 | `hab_ice31_holidayhabitat` |
| `ani_up21true_love` | True-Love Triceratops | Tricératops d'amour vrai | VALENTINE | `46_008.bin` anim 37 | 15 | `hab_dino14_holidayhabitat` |
| `ani_up21valentapir` | Valentapir | Valentapir | VALENTINE | `46_008.bin` anim 37 | 19 | `hab_ice31_holidayhabitat` |
| `ani_up22candysaurus` | Candysaurus | Bonbon-saurus | EASTER | `46_008.bin` anim 33 | 20 | `hab_dino14_holidayhabitat` |
| `ani_up22easter_rat` | Easter Rat | Rat de Pâques | EASTER | `46_008.bin` anim 33 | 21 | `hab_ice31_holidayhabitat` |
| `ani_up22eggolosaurus` | Eggolosaurus | Mégal-oeuf-saurus | EASTER | `46_008.bin` anim 33 | 19 | `hab_dino14_holidayhabitat` |
| `ani_up22egguanadon` | Egguanodon | Oeuf-guanodon | EASTER | `46_008.bin` anim 33 | 21 | `hab_dino14_holidayhabitat` |
| `ani_up22nesting_rhino` | Nesting Rhino | Rhinocéros nidificateur | EASTER | `46_008.bin` anim 33 | 20 | `hab_dino14_holidayhabitat` |
| `ani_up24cherry_blossom_elk` | Cherry Blossom Elk | Élan fleurs de cerisier | FLOWER | `46_008.bin` anim 33 | 22 | `hab_dino14_holidayhabitat` |
| `ani_up24flower_fox` | Flower Fox | Renard fleuri | FLOWER | `46_008.bin` anim 33 | 22 | `hab_dino14_holidayhabitat` |
| `ani_up24rosegator` | Rosegator | Rosegator | FLOWER | `46_008.bin` anim 33 | 19 | `hab_dino14_holidayhabitat` |
| `ani_up24summer_llama` | Summer Llama | Lama de l'été | FLOWER | `46_008.bin` anim 33 | 24 | `hab_dino14_holidayhabitat` |
| `ani_up24summersaurus` | Summersaurus | Estivalosaure | FLOWER | `46_008.bin` anim 33 | 28 | `hab_dino14_holidayhabitat` |
| `ani_up25circus_camel` | Circus Camel | Chameau de cirque | XMAS | `46_008.bin` anim 38 | 18 | `hab_dino15soccerhabitat` |
| `ani_up25circus_giraffe` | Circus Giraffe | Girafe de cirque | VALENTINE | `46_008.bin` anim 38 | 21 | `hab_dino14_holidayhabitat` |
| `ani_up25circus_mammoth` | Circus Mammoth | Mammouth de cirque | XMAS | `46_008.bin` anim 38 | 21 | `hab_dino14_holidayhabitat` |
| `ani_up25circus_pony` | Circus Pony | Poney de cirque | XMAS | `46_008.bin` anim 38 | 23 | `hab_dino14_holidayhabitat` |
| `ani_up25circus_seal` | Circus Seal | Otarie de cirque | XMAS | `46_008.bin` anim 38 | 23 | `hab_dino14_holidayhabitat` |
| `ani_up25circus_zebra` | Circus Zebra | Zèbre de cirque | XMAS | `46_008.bin` anim 38 | 23 | `hab_dino14_holidayhabitat` |
| `ani_up25clownosaurus` | Clownosaurus | Clownosaure | XMAS | `46_008.bin` anim 38 | 22 | `hab_dino_up25circus` |
| `ani_volcanosaurus` | Volcanosaurus | Volcanosaure | XMAS | `46_008.bin` anim 19 | 13 | `hab_dino14_holidayhabitat` |
| `ani_walrus` | Walrus | Morse | XMAS | `46_008.bin` anim 21 | 14 | `hab_dino14_holidayhabitat` |
| `ani_wildboar` | Wild Boar | Sanglier | XMAS | `46_008.bin` anim 21 | 23 | `hab_dino14_holidayhabitat` |
| `ani_zebra` | Zebra | Zèbre | XMAS | `46_008.bin` anim 8 | 20 | `hab_dino14_holidayhabitat` |

Notes :

- Les 36 enregistrements ont `type = 0`, `subtype = 0`, `width = height = 4`
  et `sprite_id = 8` (même planche `46_008.bin` que les autres animaux, l'anim
  distingue l'espèce).
- `holiday` (champ `holiday` de l'enregistrement, non traduit) vaut `XMAS`,
  `VALENTINE`, `EASTER` ou `FLOWER`.
- Les habitats complets par animal et les `sfx_*` sont dans
  `~/iav-cache-cdn/rapport-animaux-2015.tsv`.
- `hab_dino_up25circus` et `hab_ice_up25circus` sont **nouveaux** par rapport à
  nos tables : seuls les `up25circus` et `up25clownosaurus` les acceptent.

## 8. Inconnues ouvertes ce lot

- **U077** — date de publication des versions 3.2 à 3.5 : aucune source dans
  l'archive (seules 2.2 à 3.1 et 3.5.9a sont datées).
- **U078** — correspondance blob DLC ↔ numéro d'archive (`46_008`, `48_000`…) :
  absente du conteneur `GameContent`. Sans elle, un animé d'événement ne peut
  pas être relié à sa planche DLC.
- **U079** — schéma d'enregistrement `21_001` de la branche 3.4.0 (le parseur
  3.5/3.6 échoue ; 239 noms seulement sont lisibles).
- **U080** — comparaison `21_002` / `21_003` (prix, catégories de boutique) et
  `21_009` (groupes) des packs 2015 non faite : les 36 animaux ont une
  fiche `21_001` mais leur prix et leur catégorie de boutique restent à
  relever.

## 9. Commandes du lot

```bash
# Inventaire et extraction des DLC (hors dépôt)
python3 tools/iadlc_extract.py --input ~/Downloads --pattern 'IADLC*.zip' \
    --output ~/iav-cache-cdn/dlc
# Contrôle de la structure d'un DLC sans rien écrire
python3 tools/iadlc_extract.py --input ~/Downloads/IADLC-1811617.zip --list

# Packs de version 2015 : concaténation puis lecture de 21_001
cat ~/Downloads/IceAgeVillage_SamsungI9000_ETC_350i_00{1,2,3}.amz \
    > ~/iav-cache-cdn/packs/350i.amz
```

Aucun code du jeu n'a été modifié par ce lot.
