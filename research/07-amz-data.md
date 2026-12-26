# 07 — `iav_data.amz` (données carte / DLC)

Décodé le 2026-12-26, implémenté dans `crates/reborn-formats/src/amz.rs`.

## Conteneur

`assets/iav_data.amz` (~105 Mo) n'est pas un ZIP unique :

1. **En-tête** (≈ 6,8 Ko) : liste texte `version: 101` puis des entrées
   `(nom, tailles, offsets)` pour chaque fichier (p. ex. `tile.data`,
   `events.json`, `collision.data`, `diegosvillage.data`, `louisvillage.data`,
   `AIColony_*.data`, `npc.data`, `eventParameters.xml`, et des archives
   `*.zip` / `*.split_000x.zip`).
2. **Corps** : une suite de petits **archives ZIP d'une seule entrée**
   (stockées ou deflate), concaténées.

Extraction : on balaie chaque EOCD (`PK\x05\x06`), on retrouve le début de
l'archive via le répertoire central, puis on lit l'entrée (méthode 0 ou 8).
Résultat : **146 entrées extraites** dans `~/iav-cache/amz/` (toutes les entrées
de l'en-tête). Les 62 en-têtes ZIP locaux supplémentaires repérés dans le fichier
ne sont pas des entrées manquantes : ce sont les `.mpc` du pack audio DLC
(`20.split_0001..0006`), déjà extraits et convertis en WAV par
`tools/audio_extract.py` (381 fichiers).

## Fichiers intéressants

| Fichier | Contenu |
|---|---|
| `tile.data` | variantes du sol, format local distinct du format attendu par [le lecteur ARM64](26-village-rules.md) : grille texte 11 colonnes × 22 lignes de chiffres 0..4 (2 blocs séparés : 11×11 rempli + 11×11 à zéro), séparateur `0d 0a` |
| `events.json` | définitions d'événements (`Achievement Earned`, paramètres…) |
| `collision.data` | 4 900 zéros ASCII, tampon libéré après lecture (voir [V1](26-village-rules.md)) |
| `diegosvillage.data`, `louisvillage.data` | exemples de villages |
| `npc.data`, `AIColony_*.data` | PNJ / colonies |
| `eventParameters.xml`, `compliancy_config.json`, `snsconfig.json` | configuration |
| `[0-9]+`, `[0-9]+.split_000x` | chunks d'assets (doublons/DLC des archives de l'APK) |

## Outil

- `cargo run -p reborn-formats --example amz_extract -- <iav_data.amz> <out_dir>`
- intégré à `reborn-import` (3ᵉ argument optionnel, défaut
  `~/apks/iav_assets/assets/iav_data.amz`) → `~/iav-cache/amz/`.

## Reste à faire

- Utiliser `tile.data` pour reconstituer la carte (correspondance tuile 0..4 → textures de sol).
