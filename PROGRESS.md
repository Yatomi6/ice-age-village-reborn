# État d'avancement

_Dernière mise à jour : décisions « remake Rust 1:1 » verrouillées, dépôt passé en privé, documentation réalignée._

## Décisions actives
- **1:1** : visuel, sons, polices, textes, chiffres, sauvegardes = ceux de l'original.
- **Rust**, cible 1 : application **Linux** ; cible 2 : **APK Android**.
- Assets originaux chargés depuis un cache local hors dépôt ; **rien de propriétaire n'est commité**, dépôt privé.
- Sauvegardes au format original (`iav_save.bin`). En ligne : plus tard.

## Ce qui existe réellement

### Recherche (`research/`, `tools/`)
- Inventaire APK complet (`research/apk-inventory.json`).
- Classification des 231 chunks d'assets (`research/asset-inventory.json`).
- Extracteur AuroraX opérationnel : 71 archives → 741 blobs dans `~/iav-extracted` (hors dépôt).
- Localisation `.LANG` décodée : 16 langues, 13 784 entrées ; catalogue de 325 animaux / 51 habitats / 294 décorations / 112 bâtiments fun / 1 472 quêtes (`research/localization-catalog.json`).
- Textures BSPRITE/ETC1+alpha décodées : `tools/bsprite_extract.py` → 78 PNG RGBA + manifeste dans `~/iav-extracted/textures` (hors dépôt).
- Formats documentés dans `research/02-assets-formats.md`.

### Rust (`crates/reborn-formats`)
- Toolchain installée (mise, rustc 1.101) ; `cargo build/test` OK.
- `aurora.rs` : extraction AuroraX — vérifiée **octet pour octet** contre la sortie Python (`assets/1`).
- `etc1.rs` + `bsprite.rs` : décodage ETC1+alpha vérifié identique au PNG Python (`24_001`).
- **BSPRITE v5 décodé** (`parse_bsprite_header`) : modules/atlas, FModules, rects, frames, bornes, AFrames, animations, queue image. **207/207 blobs parsés** (doc `research/05-bsprite-v5.md`).
- `lang.rs` : `.LANG` vérifié (13 784 entrées, identique au catalogue Python).
- Exemples : `extract_aurora`, `dump_bsprite`, `bsprite_scan`, `lang_check`.
- Reste à clarifier : sentinelle FModule `255/0xC0` (hyperframes ?), flags flip/rotation, 4 octets de méta, `40.pak_000`.
- **« XOR32 » décodé** (`xor32.rs`) : XTEA-ECB 32 tours, clé unique `0x007FA1E9` répétée 4×, mots big-endian. Vérifié sur les sauvegardes (`IceAgeFriends`, `IceAgeLostBaby`, `IceAgeMap`…) et sur les 30 tables de l'archive `21` (animaux, quêtes, décorations, succès, collections, événements, VIP…), déchiffrées dans `~/iav-decrypted/`. Doc `research/06-xor32.md`.
- `21_010` (60 Ko) reste indéchiffré (autre couche probable).

### Import et cache local (`crates/reborn-import`)
- CLI `reborn-import [<extracted>] [<cache>]` (défauts `~/iav-extracted` → `~/iav-cache`).
- Produit : `textures/` (78 PNG RGBA décodés depuis les BSPRITE), `tables/` (31 tables `21_*` déchiffrées), `lang/` (16 `.LANG`), `index.json` (manifeste avec métadonnées sprites), `contact/sheet_0..1.png` + `index.txt` (planches-contact 8×8 de vignettes 128 px).
- 129 échecs = stubs 4×4 sans données de pixels (normal).
- Les planches-contact montrent tous les assets d'origine décodés (logo Fox/BlueSky, UI, animaux, tuiles de terrain, villages, icônes…).
- **Variante BSPRITE « BMP single image »** décodée (flags `0x28090d39`, pixel formats `0x4444`/`0x8888`, tab `BS_EXTRA_FLAGS` conditionnel) : `reborn-import` décode maintenant **149 atlas** (contre 78).
- **Tables `21_0xx` (début)** : `reborn-formats::tables` — schémas décodés pour `21_009` (groupes), `21_014` (événements), `21_019` (monnaies) ; `21_002` (633 entités + 35 o fixes) et `21_001` documentés. Doc `research/08-tables.md`.
- **`reborn-app` mode MAP** (TAB) : affiche les 759 objets de `start.data` (coordonnées 161×148, losange isométrique) colorés par préfixe (`env`/`ld`/`ani`/`deco`/`hab`). Vérifié à l'écran.
- **Cartes de village texte** (`start.data`, `map.data`, `npc.data`, `*village.data`) : parseur `reborn-formats::village` (bornes 11000×11000, parcelles, objets `nom x y a b c d`).
- **Sauvegardes** : `IceAgeMap` déchiffré en XTEA, structure préambule + enregistrements `u16 nom`.
- **`iav_data.amz` décodé** (`amz.rs`) : 146 entrées extraites dans `~/iav-cache/amz/`, dont la carte `tile.data` (grille 11×22 de tuiles 0..4), `events.json`, `collision.data`, villages d'exemple, PNJ. Doc `research/07-amz-data.md`.
- Pas encore de `reborn-import`, `reborn-core`, `reborn-render`, `reborn-app`.

### Ancien prototype TypeScript — supprimé
- Maquette web v0.1 (moteur TS + Phaser) supprimée du dépôt avec son contenu (`content/`, `game/`, `tools/validate_content.mjs`). Historique dans Git.

## Ce qui reste à faire (ordre)

1. **Phase 0** : installer Rust (mise/rustup), compiler le workspace, créer `reborn-import` / `reborn-core` / `reborn-render` / `reborn-app`, CLI d'import vers cache local.
2. **Phase 1** : décoder l'en-tête BSPRITE (sous-images/animations), les bitmap fonts, la carte (`tile.data`), les banques `.mpc`, mapper les 741 blobs.
3. **Phase 2** : décrypter XOR32 → extraire toutes les tables originales et le format de sauvegarde, les recouper avec l'original.
4. **Phase 3-4** : moteur 1:1 puis client Linux avec assets originaux.
5. **Phase 5** : validation pixel/playthrough contre l'APK original.
6. **Phase 6** : APK Android.
7. **Phase 7** : en ligne (plus tard).
