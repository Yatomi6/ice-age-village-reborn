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
- Modules amorcés : `aurora.rs`, `bsprite.rs`, `etc1.rs`, `lang.rs`.
- ⚠️ Non compilé (toolchain Rust absente de la machine) ; `Cargo.toml` déclarait un membre `reborn-client` inexistant (retiré, à recréer proprement).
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
