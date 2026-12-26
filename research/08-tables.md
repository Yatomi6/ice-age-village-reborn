# 08 — Tables binaires `21_0xx`, cartes de village, sauvegardes

## Tables `21_0xx.bin`

Fichiers déchiffrés par XTEA (`reborn-import` → `~/iav-cache/tables/`).
Encodage commun :

- entiers/flottants **little-endian** ;
- chaînes : `u16 length` + octets ASCII ;
- en-tête : `u32 count` (nombre d'enregistrements) ;
- **3 octets nuls** en terminaison de fichier ;
- chaque fichier a un schéma fixe propre (pas de tags de type).

Schémas décodés (implémentés dans `reborn-formats::tables`) :

| Fichier | Contenu | Schéma par enregistrement |
|---|---|---|
| `21_011` | seuils d'XP des niveaux 1..25 | `u32 level` (1..25), `u32 xp_to_next` (voir `17-economy-levels-quests.md`) |
| `21_009` | groupes d'éléments (animaux par catégorie + pseudo-entrées ressources) | `u32 index, str name, u32 v1, 4-byte tag (mele/roca/nioc), u32 z, u32[4]` |
| `21_014` | événements saisonniers (XMAS, HALLOWEEN…) | `str name, u32 a, u16 b, u32 c` |
| `21_019` | ressources/monnaies (ACORNS id=701, COINS id=702…) | `str name, u16 id, u16 kind` |

Autres schémas partiellement identifiés :

- `21_002` — 633 entrées `nom d'entité` (`ani_*`, `deco_*`, `hab_*`, `fun_*`,
  `spe_*`, `env_*`) suivies d'une charge fixe de **35 octets** :
  `u32, u8, u32 (même valeur), u8, 5 octets, u32 (id séquentiel), 4 octets,
  u8, 7 octets, u32`. Les champs restent à nommer (coût, déblocage, etc.).
- `21_001` — entités animales détaillées (768 enregistrements, plusieurs
  « stages » par animal : `ani_aardvark`, `ani_aardvark2`, …) avec chaînes de
  localisation (`ElementName_Ani_*`), sons (`sfx_*`), habitats (`hab_*`),
  durées en **millisecondes** (`10800000` = 3 h), coûts, et quelques `f64`.
- `21_010` — liste noire de mots (filtre de chat) **en clair**, 8 langues
  (`FR`, `EN`, `JP`, `SP`, `DE`, `IT`, `KR`, `SC`), 5 038 mots ; voir
  `06-xor32.md` et `tools/wordlist_extract.py`.

Point ouvert : la correspondance `nom d'entité` → **atlas BSPRITE** n'est pas
encore localisée (les noms d'archives sont numériques `24_000.bin`…).

## Cartes de village (`*.data`, texte brut)

Fichiers extraits de `iav_data.amz` (`~/iav-cache/amz/`) : `start.data`,
`map.data`, `npc.data`, `Asset_map.data`, `*village.data`.

Format texte (CRLF) :

```
<x0> <y0> <x1> <y1>      bornes (0 0 11000 11000)
<n_plots>                 nombre de parcelles
<x> <y>                   × n_plots
<n_objects>               nombre d'objets
<nom> <x> <y> <a> <b> <c> <d>   × n_objects
```

Exemples : `start.data` 759 objets, `grannysvillage.data` 842,
`npc.data` 1 700+. Parseur : `reborn-formats::village`.

## Sauvegardes (`IceAge*`)

Les fichiers de `/data/data/com.gameloft.android.ANMP.GloftIAHM/` sont chiffrés
en XTEA (« XOR32 », voir `06-xor32.md`). Après déchiffrement, `IceAgeMap`
(17 680 o) montre un préambule binaire puis une suite d'enregistrements
`u16 strlen + nom d'entité` (ex. `env_road`) + champs numériques fixes.
Le détail des champs sauvegarde reste à décoder.
