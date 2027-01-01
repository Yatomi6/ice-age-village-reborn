# 263 — Archive CDN : conteneur DLC « GameContent » et `iris-config`

Décodé le 1er janvier 2027 sur l'archive CDN fournie par le propriétaire
(fichiers dans `~/Downloads`, hors dépôt). Outil :
[`tools/iadlc_extract.py`](../tools/iadlc_extract.py). Aucune donnée
propriétaire n'est entrée dans le dépôt : tout est extrait sous
`~/iav-cache-cdn/`.

## 1. `IADLC-*.zip` — conteneur « GameContent »

Malgré l'extension `.zip`, ce ne sont **pas** des archives ZIP. Trois variantes
coexistent selon la taille ; elles partagent la même enveloppe de
métadonnées.

### 1.1 En-tête (records « GameContent »)

Suite d'enregistrements à taille fixe (chacun **108 octets**), remplis de
bourrage MSVC (`cd` = mémoire allouée non initialisée, `fd` = « no man's
land ») :

```
u32  index            (1, 2, 3…)
u32  a                (2, 3 : inconnu)
u32  9, 9, 9          (longueurs de trois chaînes vides)
u32  b                (1, 2, 3 : inconnu)
u32  0
u16  0x0020 + UTF-16LE " InitialGameContent" + 0x0000
8 o  cd cd cd cd cd cd cd cd
4 o  fd fd fd fd
u32  0
8 o  SIGNATURE a1 d9 53 51 00 00 00 8c
u64  début            (offset absolu dans le fichier)
u64  fin              (offset absolu de fin)
```

Le premier enregistrement porte en plus un `u32` de tête (`0x144` = 324 dans
`IADLC-1811617.zip`) ; il vaut **taille de l'en-tête − 4**.

Les couples `(début, fin)` forment une **chaîne d'intervalles contigus** qui
couvre tout le fichier. Vérifié sur `IADLC-1811617.zip` :
`0x148 → 0x36fbe18 → 0x47022b4 → 0x5a6bea3` (= taille exacte du fichier).

### 1.2 Blobs zlib

Chaque intervalle commence par un flux **zlib** unique (`78 9c …`) qui se
décompresse jusqu'à l'octet `fin`. Le résultat (un « blob ») commence par un
en-tête de métadonnées (194 octets pour `IADLC-1811617.zip`, non décodé) puis
par les flux de contenu.

### 1.3 Flux LZMA internes

Le contenu d'un blob est une suite de flux **LZMA « alone »**, précédés de
l'octet de drapeaux `0x7f` — même convention que les archives AuroraX
([02](02-assets-formats.md)) :

```
u8   0x7f
u8   0x5d                     propriétés LZMA
u32  taille du dictionnaire
u64  taille décompressée       (contrôle d'intégrité)
…    flux LZMA
```

Après chaque flux vient un petit pied de record (compteurs, `0x0c 00 01 00`,
suite de `u32` croissants) sur quelques dizaines d'octets : il n'a pas été
décodé, l'extraction balaie les signatures et retient celles dont la taille
décompressée annoncée correspond exactement à la sortie.

### 1.4 Variantes observées

| Forme | Fichiers | Structure |
|---|---|---|
| GameContent + zlib + LZMA | `IADLC-1758823` … `IADLC-6815570` (25 fichiers, 28 Mo à 168 Mo) | §1.1–1.3 |
| GameContent + LZMA direct | `IADLC-6264230` (2,2 Mo), `IADLC-6260146` (14,7 Mo) | pas de zlib : les flux LZMA suivent l'en-tête (en-tête `2c 00 00 00 01 00 00 00 03 …`) |
| « patch » 7z | `IADLC-6317953` (354 o), `IADLC-6340064` (721 o), `IADLC.zip` (960 o) | un enregistrement nommé `IADLC.zip_pack` dont la charge est une archive **7z** |

### 1.5 Ce que contiennent réellement les DLC

Extraction de la totalité des `IADLC*.zip` (30 fichiers, 1,9 Go) :
**359 blobs uniques** (1 046 flux LZMA, dédoublonnés par SHA-256), **457 Mo**.
356 blobs sur 359 commencent par la signature BSPRITE `df 05…` : **ce sont
uniquement des textures** (planches ETC1, cf. [05](05-bsprite-v5.md)) ; les 3
autres font 12 octets à eux tous.

**Aucune table.** Les charges utiles ne portent aucun nom (recherche de chaînes
imprimables : 0 résultat) : la correspondance blob ↔ numéro d'archive
(`46_008`, `48_000`, …) n'est **pas** dans le conteneur. Voir
[UNKNOWNS](../UNKNOWNS.md) U078.

## 2. `iris-config.zip` — listes d'objets du serveur

Vrai ZIP (méthode `store`), deux entrées JSON :

| Entrée | Date (epoch du nom) | Objets |
|---|---|---|
| `interstatic06.gameloft.com/1634/game_object_1394521850.16` | 2014-03-11 | 464 |
| `iris06-gold-ssl.gameloft.com/1390/game_object_1440431767.98` | 2015-08-24 | 758 |

Chaque objet est un JSON plat :

```json
{ "id": "ani_aardvark", "consumable": true, "delivery": "direct", "category": "ANIMAL_FAMILY" }
```

Catégories de la liste du 24 août 2015 (758 objets) :

| Catégorie | Total | Dont marqueurs d'événement (`_upNN`, `dlcN`, saison) |
|---|---|---|
| `ANIMAL_FAMILY` | 253 | 36 absents de nos tables |
| `DECORATION` | 317 | 256 |
| `FUN_BUILDING` | 109 | 81 |
| `HABITAT` | 49 | 11 |
| `UNIQUE` | 20 | 9 |
| `currency` | 10 | 0 |

Les archives `Ice_Age_Village_Iris_*` contiennent **28 listes**
`game_object_*` supplémentaires (2013-12 … 2019-11) : voir la progression
`ANIMAL_FAMILY` 140 → 152 → 160 → 191 → 209 → 214 → 219 → 226 → 233 → 239 →
**253**. **253 est le maximum** jamais publié par le serveur : la liste du
24 août 2015 est donc la référence complète.

## 3. Packs de version `.amz` (2015)

Même famille que `iav_data.amz` ([07](07-amz-data.md)) mais découpés en trois
morceaux `_001`, `_002`, `_003` qu'il faut **concaténer dans l'ordre** avant
lecture. `IceAgeVillage_SamsungI9000_ETC_353a_001.amz` est identique octet pour
octet à `..._352p_001_New.amz` (même MD5) : la version `3.5.3a` n'est qu'un
renommage de `3.5.2p`.

Les entrées ZIP internes sont des archives AuroraX (numéros identiques à ceux
de l'APK : `21`, `22`, `24`, `46`…). La table **`21_001`** (éléments) y est
chiffrée XTEA ([06](06-xor32.md)) et se déchiffre avec la clé `0x7FA1E9`.

Schéma `21_001` reconstitué en Python (`parse_elements` de
[`crates/reborn-formats/src/tables.rs`](../crates/reborn-formats/src/tables.rs)) :

- `3.5.0i` / `3.5.2p` : **875 enregistrements**, schéma identique à celui de
  `3.6.9a` (768) ; les deux versions 2015 ont la même table (même MD5).
- `3.4.0j` / `3.4.2b` : **239 noms** lisibles, mais le schéma d'enregistrement
  diffère (le parseur de `3.6.9a` échoue) : à décoder séparément.

## 4. Reste à faire

- Décoder l'en-tête de 194 octets du blob et le pied de record des flux LZMA.
- Retrouver la correspondance blob DLC ↔ numéro d'archive (U078).
- Décoder le schéma `21_001` de la branche 3.4.0.
