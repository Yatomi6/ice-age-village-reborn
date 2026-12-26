# 22 — Format de sauvegarde `IceAgeBreeding` (élevage / nurserie)

Décodé le 26 décembre 2026 depuis `libiceage.so` (projet Ghidra, base
`0x100000`) et les captures d'émulateur `/tmp/cap1` et `/tmp/cap2`
(`IceAgeBreeding`, 120 octets chiffrés XTEA/XOR32, clé `0x007FA1E9`).
Les deux captures sont identiques (sauvegarde par défaut).

## Preuves Ghidra

- **Sérialiseur** `FUN_0082ecdc` : boucle 3 itérations, par emplacement :
  1. `FUN_0073a75c(buffer, state + 0x48 + i*0x18)` — écrit la chaîne
     d'espèce (`u16 len` little-endian + octets, sans terminateur) ;
  2. `FUN_0073a8e0(buffer, offset, 8)` pour `+0x00 + i*8`, `+0x18 + i*8`,
     `+0x30 + i*8` ;
  3. `FUN_0073a8e0(buffer, state + 0xd8 + i, 1)` ;
  4. `FUN_0073a8e0(buffer, offset, 4)` pour `+0x90 + i*4`, `+0x9c + i*4`,
     `+0xc0 + i*4`.
- **Désérialiseur** `FUN_0082edbc` (décompilé depuis Ghidra) : même ordre,
  dans une boucle `i < 3` :
  - lit la chaîne via `FUN_0073a5e0` (`u16 len` + octets) ;
  - remappe les anciens ids d'espèce (voir ci-dessous) ;
  - lit trois `i64` (`FUN_00667ef8`), un `u8` (`FUN_00643d7c`) et trois
    `u32`/`i32` (`FUN_0064490c`, `i<<2` octets) ;
  - écrit toujours le `u8` à `+0xd8 + i` ;
  - si l'espèce existe dans la table d'entités (`FUN_00683f84`), copie la
    chaîne à `+0x48 + i*0x18` et les valeurs aux offsets cités ; sinon les
    autres champs ne sont pas mis à jour.
- **Adoption / nurserie** `FUN_00670858` (`kind == 10`) :
  - sélectionne le premier emplacement dont `+0xc0 + i*4 == 1` ;
  - écrit `+0x00 + i*8` (identifiant généré par `FUN_00825060`) ;
  - copie les mots bruts `entité + 0xec` et `entité + 0xf0` dans les champs
    `+0x18 + i*8` et `+0x30 + i*8` (stockés en `i64`). Leur interprétation
    comme ids parentaux n'est pas établie : les valeurs de ces offsets dans
    `21_001` sont des nombres de grande échelle et peuvent être des durées ;
  - écrit `param_4` à `+0x90 + i*4` et `param_5` à `+0x9c + i*4`. Le premier
    appelant de boutique passe le coût final négatif dans `param_4`; les codes
    courants `0`, `1`, `3` ne sont pas exhaustifs (un second chemin transmet
    aussi `5`). La fonction ne valide pas le code ;
  - lit `+0x110` de l'entité pour le calcul de statistiques.
  - ne montre pas d'écriture explicite à `+0xc0`; l'état occupé `0` utilisé
    par le moteur reste une inférence.

## Format après déchiffrement

Trois emplacements consécutifs, sans en-tête ni compteur :

```
u16  species_len
[u8] species            ascii/UTF-8, ex. "ani_up8wombat" (vide si inutilisé)
i64  baby_id            -1 si vide
i64  value_a            copie de l'entité +0xec, sémantique inconnue
i64  value_b            copie de l'entité +0xf0, sémantique inconnue
u8   flag               +0xd8 + i
u32  timer_or_value     +0x90 + i*4 (param_4 de l'adoption)
i32  kind               +0x9c + i*4 (param_5 opaque ; -1 si vide)
u32  state              +0xc0 + i*4 (1 = emplacement libre)
```

Soit 37 octets fixes + la chaîne par emplacement = **117 octets** pour une
sauvegarde vide. Le chiffrement XTEA ne traite que des blocs de 8 octets :
le fichier capturé fait **120 octets**, soit 3 octets de bourrage nuls après
le troisième emplacement (117 → 120, multiple de 8). Ces octets sont
préservés tels quels pour un aller-retour 1:1.

### Valeurs de la capture par défaut (confiance élevée)

| Emplacement | species | baby_id / value_a / value_b | flag `+0xd8` | `+0x90` | `+0x9c` | state `+0xc0` |
|---|---|---|---|---|---|---|
| 0 | `""` | `-1` / `-1` / `-1` | `0` | `0` | `-1` | `1` |
| 1 | `""` | `-1` / `-1` / `-1` | `1` | `0` | `-1` | `0` |
| 2 | `""` | `-1` / `-1` / `-1` | `1` | `0` | `-1` | `0` |

Seul l'emplacement 0 est libre (`state == 1`). Le sens exact de `flag`
(verrouillage, emplacement découvert, sexe ?), de `timer_or_value`, de `kind`
et des deux mots `value_a/value_b` reste à confirmer sur une capture avec un
bébé réel (confiance faible à moyenne). Le parseur
`reborn-formats` conserve les noms historiques `parent_a`/`parent_b` pour les
deux champs bruts, sans que cela prouve qu'ils identifient des parents.

## Remap des anciens ids d'espèce (confiance élevée)

Le désérialiseur remplace ces noms avant la recherche dans la table d'entités :

| Ancien id | Nouvel id |
|---|---|
| `ani_up1wombat` | `ani_up8wombat` |
| `ani_up2panda` | `ani_up8panda` |
| `ani_up2hummingbird` | `ani_up8hummingbird` |
| `ani_up3llama` | `ani_up8llama` |
| `ani_up5whitefox` | `ani_up8whitefox` |

## Implémentation

- `crates/reborn-formats/src/breeding.rs` :
  - `NurserySlot`, `BreedingFile` ;
  - `BreedingFile::parse` / `encode` (plaintext, aller-retour exact avec
    bourrage), `decode` / `encode_encrypted` (XTEA/XOR32) ;
  - `normalize_species_name` / `BreedingFile::apply_legacy_renames` ;
  - `NurserySlot::is_free` (`+0xc0 == 1`).
- Tests synthétiques : sauvegarde vide de forme capture, valeurs extrêmes
  (`i64::MIN/MAX`, `u32::MAX`, `flag = 255`), aller-retour chiffré avec
  bourrage 8 octets, remap des noms, rejet des tampons tronqués / longueur
  de chaîne invalide / UTF-8 invalide.

## Limites

- Aucune capture avec un emplacement occupé (bébé) n'est disponible : les
  valeurs `flag`, `timer_or_value`, `kind` et l'unicité de `baby_id` restent
  à valider en jeu.
- Le comportement du déserialiseur quand l'espèce est inconnue (champs non
  mis à jour) est documenté mais non modélisé par le parseur, qui conserve
  les octets lus pour rester 1:1.

## Intégration dans `reborn-core`

`reborn-core::breeding::Nursery` conserve les trois `NurserySlot` du format,
charge et sauvegarde les octets via `BreedingFile::parse` / `encode` (ou les
variantes chiffrées), et applique le remap historique lors du chargement.
L'adoption choisit le premier emplacement tel que `state == 1`, conformément
à `FUN_00670858`, et copie l'espèce, l'identifiant généré, les mots bruts
`+0xec/+0xf0`, `param_4` et `param_5`.

Le moteur passe l'emplacement adopté à `state = 0` pour qu'il ne soit plus
sélectionnable comme libre. **Cette transition est une inférence, confiance
faible** : la décompilation de `FUN_00670858` ne montre pas d'écriture de
`+0xc0`; il faut une capture occupée ou la trace du rappel associé pour la
confirmer. Le moteur ne modifie pas `flag` et ne déduit pas d'éclosion à partir
de `timer_or_value`. Il expose aussi une recherche par espèce et code d'état
brut; les significations biologiques des codes ne sont pas attribuées. L'horloge
est injectée via `Nursery::tick(now_ms)`, mais aucune progression temporelle
n'est simulée tant que les règles du compteur ne sont pas établies.
