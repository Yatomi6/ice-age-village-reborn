# 11 — Format de sauvegarde `IceAgeMap`

Décodé depuis deux captures d'émulateur (`/tmp/cap1`, `/tmp/cap2`),
fichier `IceAgeMap` (17 680 octets, chiffré XTEA « XOR32 », voir `06-xor32.md`).
Les deux captures donnent le même format (même taille, même nombre d'objets).

## Structure après déchiffrement

```
offset 0    .. 104   en-tête (six mots u32 puis 80 octets opaques)
offset 104  ..       enregistrements jusqu'à un terminateur de 7 octets nuls
```

### En-tête (104 octets)

- `0..24` : six `u32` (ex. cap1 : `0,0,16,15,10,8` ; cap2 : `0,0,10,1,16,18`) —
  varient d'une sauvegarde à l'autre, signification non identifiée.
- `24..104` : 80 octets opaques,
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

Les 456 états contiennent tous les octets 7, 0, 0 à 4..7. Deux seulement
ont un horodatage non nul à 7..15 (u64 Unix ms probable). Le premier mot
signé à 0..2 et l'octet 15 changent sur le paresseux. Le mur change
d'horodatage. Voir [comparaison S1](27-saves-fields.md) pour les valeurs,
le mot à 2..4 et les trois derniers octets.

## Implémentation

- `crates/reborn-formats/src/save.rs` : `SaveObject`, `SaveFile::parse`,
  `encode`, `decode` / `encode_encrypted` (XTEA), `timestamp_ms` /
  `set_timestamp_ms`.
- Vérifié sur `/tmp/cap1` et `/tmp/cap2` : 456 objets, ré-encodage
   **identique octet pour octet** (test local `save_captures`).
- `crates/reborn-core` : `Game::from_save` / `Game::to_save` (l'en-tête de la
  sauvegarde de base est conservé, chaque objet garde son état brut).
- Client : lit/écrit `~/iav-save/IceAgeMap` (ou `$REBORN_SAVE`), touche `S`
  pour sauvegarder au format original chiffré.

## Profil joueur (`IceAgePlayerVO`)

Les deux fichiers de 1 176 octets commencent par cinq mots u32.
Le premier (38) et le troisième (6) restent inconnus. Le niveau supposé
(2) et les glands supposés (20) sont stables. Le mot à 12, nommé `xp`
dans l'API historique, passe de 3727 à 4038 et se répète à 649.
Son sens reste à vérifier. Le type et le nom commencent par une longueur
u16 à 37 et 61 respectivement. Les 16 octets intermédiaires sont conservés.
Voir [S1](27-saves-fields.md) pour les limites de ces interprétations.
`patch_player` ne réécrit que les mots à 4, 12 et 16.

## Ghidra — base d'image

`libiceage.so` est chargée avec une base d'image de `0x100000` : adresse Ghidra
= vaddr (objdump) + `0x100000`. Le chargeur générique de sauvegarde est
`FUN_004ba8f8` (vaddr `0x3ba8f8`) : lecture du fichier, déchiffrement XTEA avec
la clé `0x007FA1E9` (confirmée), puis parsing via `FUN_00667184` par entrée.
