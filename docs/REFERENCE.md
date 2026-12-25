# Référence & politique d'assets

## Statut

Projet **privé** (dépôt GitHub privé), réimplémentation **1:1** d'Ice Age Village en Rust à usage personnel.

- **Aucun** code Gameloft, aucun asset (image, son, police), aucun texte `.LANG` ni fichier de sauvegarde propriétaire n'est **commité** dans le dépôt.
- Les **assets originaux** sont utilisés à l'exécution, chargés depuis un **cache local hors dépôt** généré à partir de l'APK possédé par l'utilisateur (`local-assets/` ou `~/iav-cache/`, gitignoré).
- Le dépôt GitHub reste **privé** ; toute publication ou distribution (APK, binaire) devra être réévaluée (marque, droits sur l'univers Ice Age, assets Gameloft).

## Ce qui existe sur la machine de travail (hors dépôt)

- `/home/yatomi/apks/` — APK de travail, données extraites (`iav_assets`), captures d'écran, sauvegarde `iav_save.bin`, `IceAgeMarketPrices.bin`.
- `/home/yatomi/iav-extracted/` — 741 blobs décompressés (AuroraX), `localization/`, `textures/` (78 PNG + `manifest.json`).
- `/home/yatomi/apks/iav_work/` — manifeste, DEX, projet Ghidra (`iav.gpr`), `libiceage.so`.

## Observations techniques sur l'original

- Moteur maison/Gameloft, archives `assets/N` (AuroraX LZMA), gros fichier `assets/iav_data.amz` (~105 Mo, `tile.data` pour la carte).
- Localisation `.LANG` (FlashExportText, 16 langues).
- Textures BSPRITE : ETC1 couleur (mots inversés) + plan alpha ETC1 ; en-tête de métadonnées à décoder (tables de sous-images/animations).
- Tables de paramètres et sauvegardes en **XOR32** (`DECODE_XOR32` dans `libiceage.so`, projet Ghidra existant).
- Packs audio `assets/20000`–`20003` : ZIP avec `soundpack` XML (~315 sons) et banques `.mpc`.

## Pipeline d'assets

1. `tools/*.py` (recherche) : inventaire APK, réassemblage chunks, AuroraX, LANG, ETC1→PNG.
2. `crates/reborn-formats` + `reborn-import` (Rust) : extraction et cuisson vers le cache local (atlas, polices, sons, tables, carte).
3. `reborn-app` : charge le cache local. Le dépôt ne contient aucun asset.

## Référence de gameplay à documenter

À mesure que la Phase 1–2 avance, consigner chaque table/Valeur extraite (source, format, niveau de confiance) dans `research/`, puis la convertir en données du moteur `reborn-core`.
