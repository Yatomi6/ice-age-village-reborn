# 11 — Format de sauvegarde `IceAgeMap`

Décodé le 26 déc. 2025 depuis deux captures d'émulateur (`/tmp/cap1`, `/tmp/cap2`),
fichier `IceAgeMap` (17 680 octets, chiffré XTEA « XOR32 », voir `06-xor32.md`).
Les deux captures donnent le même format (même taille, même nombre d'objets).

## Structure après déchiffrement

```
offset 0    .. 104   en-tête (104 octets, opaque)
offset 104  ..       enregistrements jusqu'à un terminateur de 7 octets nuls
```

### En-tête (104 octets)

- `0..24` : six `u32` (ex. cap1 : `0,0,16,15,10,8` ; cap2 : `0,0,10,1,16,18`) —
  varient d'une sauvegarde à l'autre, signification non identifiée.
- `24..104` : 80 octets d'apparence aléatoire (statistiques/ressources encodées ?),
  conservés **tels quels** à la réécriture pour rester 1:1.

### Enregistrement d'objet

```
u16  name_len        (≤ 64)
[u8] name            ascii (ex. env_road, ani_sloth, env_tree_snow_m)
i16  x, i16 y        position sur la grille
[u8; 18] état        octets opaques
```

Total : `2 + name_len + 4 + 18` octets par objet. 456 objets dans la capture de
référence (`env_tree_snow_m` ×295, `env_road` ×11, `ani_sloth` ×1, décors…).

### Octets d'état (18)

Observés sur les deux seuls objets avec données non nulles :

| Objet | octets 0..4 | 4..7 | 7..15 | 15..18 |
|---|---|---|---|---|
| `ani_sloth` | `02 00 03 00` | `07 00 00` | timestamp u64 ms | `00 01 00 00 00 00`? |
| `fun_stonedrawingwall` | `01 00 00 00` | `07 00 00` | timestamp u64 ms | … |

- `x`, `y` et les 18 octets sont préservés intégralement par
  `reborn_formats::save::SaveObject::raw`.
- **Timestamp (confiance moyenne)** : `u64` little-endian en millisecondes Unix
  à l'offset 11 du payload (offset 7 de `raw`). Valeurs lues : `1798222335747`
  pour `ani_sloth` (≈ 26 déc. 2026) et `1798222783204` pour
  `fun_stonedrawingwall`. Le sens exact (dernière collecte ? fin de cycle ?)
  reste à confirmer par un test horodaté sur l'APK original.

## Implémentation

- `crates/reborn-formats/src/save.rs` : `SaveObject`, `SaveFile::parse`,
  `encode`, `decode` / `encode_encrypted` (XTEA), `timestamp_ms` /
  `set_timestamp_ms`.
- Vérifié sur `/tmp/cap1` et `/tmp/cap2` : 456 objets, ré-encodage
  **identique octet pour octet** (exemple `save_check`).
- `crates/reborn-core` : `Game::from_save` / `Game::to_save` (l'en-tête de la
  sauvegarde de base est conservé, chaque objet garde son état brut).
- Client : lit/écrit `~/iav-save/IceAgeMap` (ou `$REBORN_SAVE`), touche `S`
  pour sauvegarder au format original chiffré.

## Reste à faire

- Décoder l'en-tête (pièces, XP, niveau, acorns) via Ghidra
  (`FUN_006780e0` sérialise les objets du village, `env_road` y est référencé).
- Décoder les 18 octets d'état (propriétaire, timer, niveau d'animal…).
- Autres sauvegardes : `IceAgeBreeding`, `IceAgeQuestStatuses`, `IceAgeInventory`,
  `IceAgeDailyBonus`, `IceAgeBonusData`.

## Profil joueur (`IceAgePlayerVO`)

Capture `/tmp/cap2/.../IceAgePlayerVO` (1 176 o, chiffré XTEA/XOR32) une fois
déchiffrée :

- `0x00` u32 `0x26` (38) — taille du bloc d'en-tête.
- `0x04` u32 = 2 → **niveau**.
- `0x08` u32 = 6 → compteur inconnu.
- `0x0c` u32 = 4038 → **XP**.
- `0x10` u32 = 20 → **glands** (acorns, cohérent avec la capture d'écran).
- Chaîne préfixée `u16 len` : `"Player"` (type), 16 octets de bourrage
  (`00 00 00 00 ff ff ff ff 00…`), puis `u16 len` + nom du joueur (`"Yatomi"`).
- Autres chaînes : date `"12-25-2008"`, `"HT_None"`, `"LT_None"`, `"ani_sloth"`.

Confiance moyenne : niveau/XP/glands déduits des valeurs de la capture ; le
nom est certain (structure auto-descriptive). Implémenté dans
`reborn_formats::save::parse_player`, affiché dans le HUD du client.

## Ghidra — base d'image

`libiceage.so` est chargée avec une base d'image de `0x100000` : adresse Ghidra
= vaddr (objdump) + `0x100000`. Le chargeur générique de sauvegarde est
`FUN_004ba8f8` (vaddr `0x3ba8f8`) : lecture du fichier, déchiffrement XTEA avec
la clé `0x007FA1E9` (confirmée), puis parsing via `FUN_00667184` par entrée.
