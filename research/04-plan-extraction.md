# 04 — Plan d'extraction et de reconstruction

## Acquis (Phase 1, état actuel)

- [x] Inventaire APK (`tools/apk_inventory.py` → `research/apk-inventory.json`)
- [x] Classification des 231 chunks d'assets (`tools/scan_assets.py`)
- [x] Décodeur AuroraX opérationnel (`tools/aurora_extract.py`) : 62 archives, 652 blobs extraits hors dépôt
- [x] Documentation des formats connus (AuroraX, ZIP audio, LZMA, ETC1+alpha, LANG, XOR32)
- [x] Recherche des sources publiques et outils communautaires

## Étapes suivantes (par ordre de priorité)

1. **Réassembler les chunks découpés** (fichiers `.split_000x` de `pack.info`, chunks de 1 Mio) et les passer dans le parseur AuroraX.
2. **Décoder les blobs ressources** :
   - décoder les textures ETC1 (+ alpha) vers PNG pour référence visuelle et vérification des dimensions ;
   - identifier les formats de sprites/modèles/animations (en-têtes `df 05 39`, `30 30 0d 0a`, etc.).
3. **Décrypter les paramètres** (XOR32) :
   - retrouver la clé/le schéma dans `libiceage.so` (Ghidra, projet existant `~/apks/iav_work/iav.gpr`) ou via une version antérieure symbolisée ;
   - extraire les tables : animaux, habitats, coûts, durées d'élevage, missions, niveaux.
4. **Décoder les sauvegardes** (XOR32) pour vérifier la structure des données de jeu (positions, inventaire, quêtes).
5. **Localisation** : localiser les fichiers `.LANG` (probablement dans les gros chunks) pour récupérer les noms officiels (FR/EN) et textes de missions.
6. **Carte** : analyser `iav_data.amz` (`tile.data`) pour comprendre le découpage de la carte du village.
7. **Traduire en données du moteur Rust** : tables converties vers le cache local, avec source et niveau de confiance pour chaque valeur (documentées dans `research/`).

## Règles

- Les APK, assets extraits, captures et sauvegardes restent hors du dépôt (voir `.gitignore`).
- Chaque valeur de gameplay reprise de l'original est notée dans `content/` avec sa provenance (wiki, fichier extrait, test en jeu) dans le champ `source` ou la doc.
- Les assets originaux (textures, sons, polices, textes) sont chargés à l'exécution depuis un cache local hors dépôt ; rien de propriétaire n'est commité.
- Toute publication ultérieure devra être réévaluée vis-à-vis des droits sur l'univers Ice Age.
