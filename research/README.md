# Recherche & rétro-ingénierie — Ice Age Village

Pour le tutoriel, consulter [l’index par écart](../docs/progress/ecarts-tutoriel.md)
et la [fiche de reprise](../docs/progress/reprise-tranche-1.md).

Ce dossier contient les résultats de la Phase 1 : analyse de l'APK officielle, formats de fichiers, sources publiques, et plan d'extraction.
Les fichiers binaires extraits (APK, assets, sauvegardes) restent **hors du dépôt**.

## Sommaire

- [01-apk-analyse.md](01-apk-analyse.md) — inventaire de l'APK, architecture technique, moteur
- [02-assets-formats.md](02-assets-formats.md) — conteneurs AuroraX, packs audio, formats de données
- [03-sources-publiques.md](03-sources-publiques.md) — wiki, historique des versions, travaux communautaires
- [04-plan-extraction.md](04-plan-extraction.md) — ce qui est compris, ce qui reste à faire, légalité
- [05-bsprite-v5.md](05-bsprite-v5.md) — format BSPRITE v5 décodé (atlas, frames, animations)
- [06-xor32.md](06-xor32.md) — chiffrement « XOR32 » décodé (XTEA, clé 0x7FA1E9) + tables de l'archive 21
- [07-amz-data.md](07-amz-data.md) — conteneur `iav_data.amz` (carte `tile.data`, événements, villages)
- [08-tables.md](08-tables.md) — tables `21_0xx`, cartes de village texte, sauvegardes XTEA

## Outils de consultation du binaire

- [105-dump-fonctions.md](105-dump-fonctions.md) — dump des 20 233 fonctions
  décompilées (`~/tmp/reborn-exports/all.txt`), `tools/cases.py`,
  `tools/resumes.py` (3 513 résumés), `tools/correspondance.py` (1 447
  adresses → code Rust).

## Données brutes générées

- `apk-inventory.json` — produit par `tools/apk_inventory.py`
- `asset-inventory.json` — produit par `tools/scan_assets.py` sur les assets extraits
- `extracted-inventory.json` — classification des blobs décompressés par `tools/aurora_extract.py`

## Outils associés

| Outil | Rôle |
|---|---|
| `tools/apk_inventory.py` | métadonnées APK (aapt + manifest), libs, assets, hash |
| `tools/scan_assets.py` | classification des chunks (AuroraX, zip, xml, raw) |
| `tools/aurora_extract.py` | réassemblage des chunks découpés + extraction AuroraX (LZMA) |
| `tools/lang_extract.py` | décodage des fichiers `.LANG` et catalogue des éléments/quêtes |
