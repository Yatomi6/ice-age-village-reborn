# 02 — Formats d'assets et d'archives

## 1. Chunks d'assets (« GLLib » / AuroraX)

L'APK contient 231 fichiers dans `assets/` (noms numériques : `0`, `1`, `10`, …, `20000`, `58001`, …). Classification (`tools/scan_assets.py`) :

| Type | Nombre | Détail |
|---|---|---|
| `aurorax` | 62 | archives de ressources compressées LZMA |
| `zip-container` | 4 | packs audio (`20000`–`20003`) contenant des `.mpc` |
| `xml` | 2 | descripteurs texte (ex. `soundpack`) |
| `raw` | 163 | données brutes / autres formats (dont les gros fichiers découpés) |

### Format AuroraX (confirmé et outillé)

Aligné sur le script QuickBMS public `uno_friends_aurora.bms` (aluigi) :

```
u16  file_count
u32  version
u32  offsets[file_count + 1]   # offets absolus, le dernier = fin d'archive
puis pour chaque entrée :
u8   flags (0x7f observé sur Ice Age Village)
...  flux LZMA « alone » (propriétés + taille dictionnaire + taille décompressée)
```

- Exemple : `assets/1` → 10 entrées, offsets 50…127666.
- L'outil `tools/aurora_extract.py` implémente ce parseur (Python standard, `lzma.FORMAT_ALONE`).
- Résultat sur les 231 assets : **62 archives extraites → 652 blobs (76 Mo)** dans `~/iav-extracted` (hors dépôt).
- Les blobs décompressés sont des ressources binaires internes (en-têtes récurrents `df 05 39 …`, `30 30 0d 0a`, formats type sprites/textures). 163 chunks « raw » (dont des fichiers découpés par tranches de 1 Mio, ex. `9000`/`9001`, `20.split_000x`) restent à réassembler/traiter.

## 2. Packs audio (`20000`–`20003`)

- Ce sont des ZIP contenant le descripteur `soundpack` (XML) et des banques `.mpc`.
- Le descripteur XML est lisible directement (ex. `assets/20000`) et liste ~315 sons (ambiances toundra, SFX animaux, musiques de mini-jeu Kung Fu Scrat, écran-titre…).
- Le soundpack XML peut servir de référence pour la liste des effets sonores à recréer (noms uniquement ; les .mpc sont propriétaires).

## 3. `iav_data.amz`

- ZIP de ~105 Mo contenant `tile.data` (données de tuiles/carte) et des sous-archives numérotées.
- Piste à explorer : structure de la carte du village original.

## 4. Textures

D'après les travaux communautaires (ZenHAX) :

- Format « AuroraGT / BSPRITE » : textures **ETC1** avec **canal alpha séparé** (bloc couleur puis bloc alpha, tailles stockées avant les données).
- Décodage possible avec PVRTexTool ou un décodeur ETC1 + alpha (bcdec / etctool).

## 5. Données de jeu (paramètres, tables, localisation)

- Les tables de paramètres sont dans des fichiers binaires **XOR32** (identifiés `DECODE_XOR32` dans les versions non strippées) : animaux, coûts, missions, etc.
- Format de localisation `.LANG` documenté par la communauté (FlashExportText) : suite d'enregistrements `longueur id (u16) | id | longueur texte (u16) | texte`, terminés par `00 00 00 1C`.
- Les sauvegardes utilisent le même chiffrement XOR32 + sérialisation binaire.

## 6. Ce qui est réutilisable légalement

| Élément | Statut |
|---|---|
| Formats / structures de fichiers | Faits techniques, réutilisables pour l'analyse et les outils |
| Code du moteur, DEX, .so | Propriétaire — ne pas copier |
| Images, sons, textes, polices | Propriétaires — ne pas publier dans le dépôt |
| Noms/valeurs de gameplay (coûts, durées) | Faits de jeu ; à re-saisir dans nos propres fichiers de contenu |
| Outils et convertisseurs | Écrits par nous dans `tools/`, publiables |
