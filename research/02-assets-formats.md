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
- **Chunks découpés** : les gros fichiers sont découpés en tranches de 1 048 576 octets (`20` → `20000..20003`, `500` → `50000..50001`, etc.) ; le préfixe (nom sans les 3 derniers chiffres) est concaténé puis parsé.
- Résultat sur les 231 assets : **71 archives extraites → 741 blobs (186 Mo)** dans `~/iav-extracted` (hors dépôt) ; 2 fichiers non-AuroraX restants.
- Les blobs décompressés sont des ressources binaires internes (en-têtes récurrents `df 05 39 …`, `df 05 31 8d …`, `30 30 0d 0a`, etc.).

### Fichiers de localisation (trouvés et décodés)

Les blobs `22.pak_*.bin` sont les fichiers `.LANG` de **16 langues**, au format documenté par la communauté :

```
répété : u16 BE longueur_id | id | u16 BE longueur_texte | texte UTF-8 | u32 BE section
fin    : 00 00 00 1C
```

Résultat (`tools/lang_extract.py`) : **13 784 entrées par langue** (EN, FR, DE, IT, ES, JA, KO, ZH, PT, RU, …).
Le catalogue extrait (`research/localization-catalog.json`) contient :
- **325 animaux**, **51 habitats**, **294 décorations**, **112 bâtiments fun**, **30 spéciaux**, **37 environnement** ;
- **1 472 quêtes** avec titres et tâches (`Quest_Title_*`, `Quest_Task_*_TaskN`, `Quest_Intro_*`, `Quest_End_*`).

C'est la source de vérité pour les noms et textes officiels du remake.

## 2. Packs audio (`20000`–`20003`)

- Ce sont des ZIP contenant le descripteur `soundpack` (XML) et des banques `.mpc`.
- Le descripteur XML est lisible directement (ex. `assets/20000`) et liste ~315 sons (ambiances toundra, SFX animaux, musiques de mini-jeu Kung Fu Scrat, écran-titre…).
- Le soundpack XML peut servir de référence pour la liste des effets sonores à recréer (noms uniquement ; les .mpc sont propriétaires).

## 3. `iav_data.amz`

- ZIP de ~105 Mo contenant `tile.data` (données de tuiles/carte) et des sous-archives numérotées.
- Piste à explorer : structure de la carte du village original.

## 4. Textures (format décodé et outillé)

Les blobs texture commencent par la signature `df 05 31 8d 4d 28 00 02`. Structure confirmée :

```
[en-tête de métadonnées : hl octets]
[plan couleur : w*h/2 octets, blocs ETC1 de 8 octets]
[plan alpha   : w*h/2 octets, blocs ETC1 de 8 octets]
```

- La charge utile de pixels est la **plus grande aire puissance de deux** qui tient dans le fichier (`hl = taille - w*h`). La plupart des textures sont carrées (256/512/1024/2048), quelques-unes rectangulaires (ex. 512×256, 2048×1024, 1024×512).
- **Particularité du format** : le plan couleur stocke chaque bloc ETC1 avec ses deux mots de 32 bits **inversés** (`[index][contrôle]` au lieu de `[contrôle][index]`), tandis que le plan alpha utilise l'ordre ETC1 standard. Les deux plans se décodent proprement avec les tables de modificateurs ETC1 habituelles.
- L'alpha n'est pas prémultiplié ; la composition se fait directement `rgb * a`.
- Outil : `tools/bsprite_extract.py` (Python stdlib, sans dépendance) décode tous les blobs en PNG RGBA et produit un manifeste JSON. Exemple :

```bash
python3 tools/bsprite_extract.py --input ~/iav-extracted \
    --output ~/iav-extracted/textures --manifest ~/iav-extracted/textures/manifest.json
```

Résultat : **78 textures décodées** (logos, icônes, atlas d'animaux, dino world, bâtiments, décors, interfaces) dans `~/iav-extracted/textures` (hors dépôt). Les atlas contiennent de nombreuses sous-images ; la lecture de l'en-tête (tables d'offsets par sous-image) reste à faire pour un découpage automatique.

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
