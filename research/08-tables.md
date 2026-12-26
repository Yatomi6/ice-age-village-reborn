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
| `21_002` | métadonnées économiques des éléments (621 entrées) | `u32 tag, str name, u32 price, u8 flags, u32 price2, u16 category, u32 f44, u32 id, u32 f5c, u32 f48, u32 f4c` (`FUN_006681ac` ; format étendu `IceAgeMarketPrices` avec `start_ts`/`end_ts` et `+0x68`/`+0x69`/`+0x6b` ; voir `24-economy.md` §1.1 et `33-boutique-inventaire.md`) |
| `21_000` | valeurs flottantes indexées (1 106 entrées) | `u32 index, f32 value` (`FUN_0067cf20` ; clés `798`/`799`/`800` = remises membres de famille d'animaux dans `FUN_0049ab18`) |
| `21_029` | progression indexée par niveau (25 entrées) | 6 × `u32` : `index, resource_id, level, resource_id_2, level_2, amount` (`FUN_0082e520`) |
| `21_015` | configuration économie/frénésie (4 352 o) | en-tête 13 champs + `n×(u32,f32)` + 3 brackets imbriqués (`FUN_00727168`/`FUN_008734e8`/`FUN_00727c9c` ; voir `24-economy.md` §1.6) |

Autres schémas partiellement identifiés :

- `21_006` — `u32 count`, puis cinq `u32` bruts par enregistrement ; la
  sémantique des cinq champs n'est pas établie (`tables_extra`).
- `21_007` et `21_008` — tables vides observées : compteur nul suivi de quatre
  octets nuls, sans enregistrement. Aucun lecteur natif de table n'a été
  identifié.
- `21_020` — un enregistrement de forme `str name + 16 octets opaques`.
  L'interprétation des octets et l'usage du nom ne sont pas décodés.
- `21_021` — l'en-tête indique 330 enregistrements, mais leurs limites/champs
  n'ont pas été identifiés ; le parseur conserve le payload opaque.
- `21_026` — lignes d'aide : `u32[2], str, str, u32[2], 4 octets bruts,
  u32[3]` (`FUN_0081ab20` / `FUN_008be220`; voir
  `research/40-tables-restantes.md`).
- `21_027` — l'en-tête indique 37 enregistrements, mais aucun lecteur natif
  direct n'a été identifié ; le payload reste opaque.
- `21_028` — `str name, u16[12]` par enregistrement (`FUN_007c6480`).
  Le sens des champs numériques n'est pas décodé.
- `21_002` : l'ancien parseur `prices.rs` est décalé d'un `u32` par
  enregistrement ; utiliser `tables::parse_shop_entries` (référence,
  `24-economy.md` §1.1).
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
