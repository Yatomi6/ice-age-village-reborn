# 01 — Analyse de l'APK

## Métadonnées (APK de travail)

| Champ | Valeur |
|---|---|
| Package | `com.gameloft.android.ANMP.GloftIAHM` |
| Version | `3.6.9a` (versionCode `369400`) |
| minSdk / targetSdk | 24 / 35 |
| Taille | ~241 Mo (551 Mo décompressés) |
| DEX | 6 fichiers (`classes.dex` … `classes6.dex`) |
| ABI | arm64-v8a, armeabi-v7a, armeabi, x86, x86_64 |
| Activité principale | `com.gameloft.android.ANMP.GloftIAHM.MainActivity` |

L'APK de référence est conservé hors dépôt (`~/apks/iav-orig-resign-aligned.apk`) ; son SHA-256 est dans `research/apk-inventory.json`.

## Architecture technique

- **Moteur** : moteur C++ interne de Gameloft (bibliothèque `libiceage.so`, ~25,8 Mo en arm64), basé sur la couche `acp_utils` (Gameloft ACP). Pas d'Unity, pas de Cocos, pas d'Unreal.
- **Scripting** : présence de `libquickjs.so` / `libquack.so` (bindings QuickJS) pour certaines parties dynamiques.
- **Rendu** : OpenGL ES via le moteur natif ; textures au format ETC1 avec alpha séparé (format « AuroraGT »).
- **Réseau / monétisation** : SDK publicitaires et analytics (AppLovin, Ironsource, Tapjoy, Vungle, ByteDance/Pangle, MOLOCO, Facebook, Firebase…), Google Play Billing, Gameloft Live / Gaia. Ces couches sont hors périmètre du remake.
- **Assets** : dossier `assets/` avec 231 chunks (fichiers sans extension, numérotés) + `iav_data.amz` (~105 Mo). Un fichier `pack.info` généré au runtime (côté données applicatives) décrit le découpage logique.

## Stockage local (données observées sur appareil)

Répertoire `/data/data/com.gameloft.android.ANMP.GloftIAHM/` :

- Sauvegardes et paramètres : `IceAgeMap`, `IceAgeSystem_33`, `IceAgeMarketPrices`, `IceAgeCollections`, `IceAgeBonusData`, `IceAgeBreeding`, `IceAgeQuestStatuses`, `IceAgeInventory`, `IceAgePromo`, `IceAgePlayerVO`, …
- `files/pack.info` : table de découpage des archives (noms `1.zip`, `20.split_0001.zip`, …).
- Les fichiers `IceAge*` sont des binaires sérialisés, décrits par la communauté comme **chiffrés XOR32** (`ENCODE_XOR32` / `DECODE_XOR32` dans les anciennes versions symbolisées) — voir `03-sources-publiques.md`.

## Périmètre du remake

À reproduire : gameplay, carte, habitats/animaux/familles, économie, niveaux, boutique, collections, quêtes, mini-jeux, événements, UI, sauvegarde locale/hors ligne.
Non repris : SDK publicitaires, tracking, achats réels, services cloud propriétaires.
