# Référence & politique d'assets

## Statut

Projet **public** depuis le 26 décembre 2026 : réimplémentation **1:1** d'Ice
Age Village en Rust, à but de recherche et de préservation, sans affiliation
avec Gameloft ni les ayants droit de la franchise.

- **Aucun** code Gameloft, aucun asset (image, son, police), aucun texte
  `.LANG`, aucune table de jeu ni fichier de sauvegarde propriétaire n'est
  **commité** dans le dépôt.
- Les **assets originaux** sont chargés à l'exécution depuis un **cache local
  hors dépôt**, généré à partir de l'APK possédé par l'utilisateur
  (`~/iav-cache/`, `local-assets/`, ou le stockage privé de l'application
  Android).
- Le client, l'importeur et les outils sont publiés sous licence MIT ; toute
  distribution d'un APK ou d'un binaire ne transporte aucun asset du jeu.

Voir [la politique et l'architecture](ARCHITECTURE.md),
[le guide d'import](import.md) et [les règles du dépôt](../AGENTS.md).

## Ce qui reste hors du dépôt

Les fichiers de travail et les captures restent dans des dossiers privés,
jamais dans un répertoire suivi par Git :

- APK source possédé et éventuelles données extraites (`~/apks/`,
  `~/iav-extracted/`) ;
- cache d'assets importé (`~/iav-cache/`), profils de sauvegarde
  (`~/iav-save/`), archives de validation (`~/iav-validation/`) ;
- rapports de build, journaux, mesures, paquets et captures locales.

Le contenu du cache local dépend de l'APK et des outils lancés :

| Chemin du cache | Contenu |
|---|---|
| `blobs/`, `amz/` | blobs AuroraX/bruts décompressés et entrées de `iav_data.amz` |
| `textures/`, `meta/`, `contact/` | PNG décodés, en-têtes BSPRITE bruts, planches de vignettes |
| `tables/` | 31 tables `21_0xx` déchiffrées (sauf `21_010` en clair) |
| `lang/` | 16 fichiers `.LANG` |
| `index.json` | index de l'import, publié en dernier, avec les échecs |
| `fonts/glyph-map.json` | mapping frame de glyphe → Unicode (hors dépôt, produit par `tools/glyph_mapping.py`) |
| `audio/`, `wordlist/` | WAV et liste de mots produits par les outils Python dédiés |

Bilan de référence E7 documenté dans
[50-finalisation-donnees](../research/50-finalisation-donnees.md) : 31/31
tables reconstruites à l'octet près, 16/16 langues identiques au cache de
référence, 275 PNG produits sur 280 candidats BSprite. Les cinq rejets
correspondent à 3 blobs sans pixels après les dimensions et 2 PNG indexés
tronqués ; ils restent signalés dans `index.json`. La sémantique de plusieurs
colonnes de tables n'est pas démontrée pour autant.

## Observations techniques sur l'original

- Moteur maison/Gameloft, archives `assets/N` au format **AuroraX** (LZMA) et
  gros conteneur `assets/iav_data.amz` (~105 Mo, entrées ZIP intégrées dont
  `tile.data` pour la carte).
- Localisation `.LANG` (FlashExportText, 16 langues, 13 784 entrées).
- Textures **BSPRITE** : ETC1 couleur (mots de bloc inversés) + plan alpha
  ETC1, métadonnées de modules, frames et animations. Une variante à plan
  couleur seul (sans alpha) est reconnue par l'import avec alpha opaque inféré.
- Tables de paramètres et sauvegardes `IceAge*` chiffrées par le mécanisme
  appelé « **XOR32** » dans le binaire : c'est en réalité **XTEA-ECB** 32 tours
  avec la clé répétée `0x007FA1E9` (voir [06-xor32](../research/06-xor32.md)).
- Packs audio `20000`–`20003` : ZIP avec `soundpack` XML et banques `.mpc`
  (Musepack SV8) converties en WAV.
- Polices : atlas BSPRITE de glyphes ; le mapping glyphe → Unicode est produit
  hors dépôt ([25-glyph-mapping](../research/25-glyph-mapping.md)).

## Formats décodés et notes de référence

| Sujet | Note de recherche |
|---|---|
| Inventaire APK, conteneurs et chunks | [01-apk-analyse](../research/01-apk-analyse.md), [02-assets-formats](../research/02-assets-formats.md), [16-extraction-complete](../research/16-extraction-complete.md) |
| BSPRITE v5 et décodage ETC1 | [05-bsprite-v5](../research/05-bsprite-v5.md) |
| Chiffrement XTEA « XOR32 » et archive 21 | [06-xor32](../research/06-xor32.md) |
| Conteneur `iav_data.amz` et données de carte | [07-amz-data](../research/07-amz-data.md) |
| Tables `21_0xx` et éléments | [08-tables](../research/08-tables.md), [10-ghidra-element-tables](../research/10-ghidra-element-tables.md), [40-tables-restantes](../research/40-tables-restantes.md), [49-roundtrip-complet](../research/49-roundtrip-complet.md), [50-finalisation-donnees](../research/50-finalisation-donnees.md) |
| Polices et glyphes | [09-fonts](../research/09-fonts.md), [25-glyph-mapping](../research/25-glyph-mapping.md) |
| Sauvegardes originales | [11-save-format](../research/11-save-format.md), [27-saves-fields](../research/27-saves-fields.md), [47-sauvegardes-robustesse](../research/47-sauvegardes-robustesse.md) |
| Quêtes, récompenses et dialogues | [12-quests](../research/12-quests.md), [23-quest-rewards](../research/23-quest-rewards.md), [38-dialogues-quetes](../research/38-dialogues-quetes.md) |
| Audio | [13-audio](../research/13-audio.md), [34-audio-jeu](../research/34-audio-jeu.md), [41-audio-banques](../research/41-audio-banques.md) |
| Collections, succès et événements | [14-collections](../research/14-collections.md), [31-collections-evenements](../research/31-collections-evenements.md) |
| Économie, niveaux, VIP, boutique | [17-economy-levels-quests](../research/17-economy-levels-quests.md), [19-vip-animal-tiers-npcs](../research/19-vip-animal-tiers-npcs.md), [24-economy](../research/24-economy.md), [33-boutique-inventaire](../research/33-boutique-inventaire.md) |
| Élevage et familles | [22-breeding](../research/22-breeding.md), [29-familles-elevage](../research/29-familles-elevage.md) |
| Règles du village | [26-village-rules](../research/26-village-rules.md) |
| Mini-jeux et Dino World | [28-mini-jeux-dino](../research/28-mini-jeux-dino.md) |
| Interface et validation | [30-interface-1to1](../research/30-interface-1to1.md), [35-validation-1to1](../research/35-validation-1to1.md), [36-campagne-captures](../research/36-campagne-captures.md), [44-checklist-ecrans](../research/44-checklist-ecrans.md), [50-validation-post-r7](../research/50-validation-post-r7.md) |
| Rendu et scènes | [32-rendu-animations](../research/32-rendu-animations.md), [37-reborn-render](../research/37-reborn-render.md), [42-rendu-svg](../research/42-rendu-svg.md), [46-scenes-render](../research/46-scenes-render.md) |

Le sommaire complet et les inventaires JSON sont dans
[research/README.md](../research/README.md).

## Pipeline d'assets et outils

### Import principal

- `crates/reborn-import` : CLI Rust qui transforme un APK possédé (ou un
  dossier extrait) en cache local. Il gère la reprise par groupe, le SHA-256 de
  l'APK, le verrou de cache et les remplacements atomiques. Voir
  [docs/import.md](import.md) et [docs/android.md](android.md) pour l'import
  privé Android.
- `packaging/android/` : lanceur Java + bibliothèques Rust ARM64 ; l'APK
  sélectionné reste sur l'appareil et le cache est créé dans le stockage
  privé de l'application.

### Outils de recherche et de cache (Python, stdlib)

| Outil | Rôle |
|---|---|
| `tools/apk_inventory.py` | inventaire structurel de l'APK |
| `tools/scan_assets.py` | classification des chunks extraits |
| `tools/aurora_extract.py` | réassemblage des chunks et extraction AuroraX |
| `tools/lang_extract.py` | décodage `.LANG` et catalogue des clés |
| `tools/bsprite_extract.py` | décodage BSPRITE/ETC1 vers PNG |
| `tools/verify_extraction.py` | contrôle de complétude de l'extraction |
| `tools/wordlist_extract.py` | export de la liste de mots `21_010` |
| `tools/audio_extract.py` | extraction des soundpacks et conversion `.mpc` → WAV |
| `tools/glyph_mapping.py` | mapping frame de glyphe → Unicode |
| `tools/quest_dialogues.py` | contrôle des références de dialogues de quêtes |
| `tools/audit_donnees.py`, `tools/audio_coverage.py` | audit de cache et couverture audio |
| `tools/compare_captures.py`, `tools/playthrough_scenarios.py` | comparaison de captures et campagnes H2 |
| `tools/cachectl.py`, `tools/bench.py` | instantanés de cache et mesures |

Les outils d'infrastructure (`tools/agent.sh`, `tools/session.sh`,
`tools/check.sh`, `tools/infra/`) gèrent les worktrees, profils isolés,
vérifications et liens. Les scripts Ghidra sont dans `tools/ghidra/`. Des
exemples Rust d'inspection des formats sont disponibles dans
`crates/reborn-formats/examples/`.

## Référence de gameplay

Chaque table ou valeur extraite est consignée avec sa source (table, adresse ou
fonction Ghidra, capture) et son niveau de confiance dans `research/`, puis
consommée par `reborn-core`. Les documents de synthèse sont
[docs/GAME_DESIGN.md](GAME_DESIGN.md), [docs/ARCHITECTURE.md](ARCHITECTURE.md)
et le [tableau de bord](progress/board.md) (les anciennes checklists sont
archivées sous `docs/archive/validation/`). Une valeur non
confirmée reste marquée comme telle ; les hypothèses de confiance basse ne
doivent pas être transformées en règles de jeu.
