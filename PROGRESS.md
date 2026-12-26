# État d'avancement

_Dernière mise à jour : 26 déc. 2025 — formats de base décodés, cache local et visionneuse Linux
opérationnels ; verrou restant = mapping nom d'entité → atlas sprite._

## Décisions actives
- **1:1** : visuel, sons, polices, textes, chiffres, sauvegardes = ceux de l'original.
- **Rust**, cible 1 : application **Linux** ; cible 2 : **APK Android**.
- Assets originaux chargés depuis un cache local hors dépôt ; **rien de propriétaire n'est commité**, dépôt privé.
- Sauvegardes au format original (`iav_save.bin`). En ligne : plus tard.

## Vue par phase

| Phase | État |
|-------|------|
| 0 — Socle Rust | ✅ workspace `reborn-formats` / `reborn-import` / `reborn-app`, `cargo test --workspace` OK |
| 1 — Formats | 🟡 la plupart décodés ; restent `.mpc` (son), palette glyphes, 62 archives `.amz`, quelques tables |
| 2 — Données exactes | 🟡 tables 21 et lang extraites ; schémas partiels ; sauvegardes lisibles en XTEA |
| 3 — Moteur (`reborn-core`) | ⬜ pas commencé |
| 4 — Client Linux | 🟡 `reborn-app` : visionneuse atlas / sprites+animations / carte du village |
| 5 — Validation 1:1 | ⬜ |
| 6 — Android | ⬜ |
| 7 — En ligne | ⬜ (plus tard) |

## Ce qui existe réellement

### Formats (`crates/reborn-formats`)
- `aurora.rs` : extraction AuroraX — vérifiée **octet pour octet** (71 archives → 741 blobs dans `~/iav-extracted`).
- `etc1.rs` + `bsprite.rs` : BSPRITE v5 décodé (modules/atlas, fmodules, frames, bornes, animations,
  queue image) ; **variante « BMP single image »** en plus (flags `0x28090d39`, `0x4444`/`0x8888`).
  207/207 en-têtes parsés, **149 atlas** rendus en RGBA. Docs `research/05-bsprite-v5.md`.
- `lang.rs` : `.LANG` — 16 langues, 13 784 entrées, vérifié identique au catalogue Python.
- `xor32.rs` : « XOR32 » = **XTEA-ECB 32 tours**, clé `0x007FA1E9`×4, big-endian. Déchiffre les
  sauvegardes `IceAge*` et les 31 tables de l'archive 21 (doc `research/06-xor32.md`).
- `amz.rs` : conteneur `iav_data.amz` (en-tête texte + ZIP d'une entrée) — **146 entrées** extraites
  (`tile.data` grille 11×22, `start.data`, `collision.data`, `events.json`, villages PNJ…). Doc `research/07-amz-data.md`.
- `village.rs` : cartes de village texte (`nom x y a b c d`) — `start.data` 759 objets (161×148).
- `tables.rs` : `21_009` (groupes), `21_014` (événements), `21_019` (monnaies) parsés ; `21_001`
  (768 éléments, ids séquentiels, clés `ElementName_*`, sons `sfx_*`) et `21_002` (621 entités,
  charge fixe) documentés. Doc `research/08-tables.md`, `research/10-ghidra-element-tables.md`.
- **Polices** : ce sont des **atlas BSPRITE de glyphes** (archives 1, 3, 5, 7, 9, 11, 13 ; ~238 à
  ~2 653 glyphes : latin, cyrillique, CJK). Doc `research/09-fonts.md`.
- Exemples : `extract_aurora`, `dump_bsprite`, `bsprite_probe`, `bsprite_scan`, `lang_check`,
  `tables_check`, `amz_extract`, `xor32_file`, `xor32_dump`, `glyph_scan`, `module_probe`, `frame_probe`.

### Import et cache local (`crates/reborn-import`)
- CLI `reborn-import [<extracted>] [<cache>] [<iav_data.amz>]` (défauts `~/iav-extracted`,
  `~/iav-cache`, `~/apks/iav_assets/assets/iav_data.amz`).
- Produit dans `~/iav-cache` : `textures/` (149 PNG), `meta/` (149 en-têtes BSPRITE bruts),
  `tables/` (31 tables `21_*`), `lang/` (16 `.LANG`), `amz/` (146 entrées), `contact/sheet_*.png`,
  `index.json` (149 textures, 2 080 anims, 53 370 frames, 43 930 modules).
- 129 stubs 4×4 sans pixels (normal, ignorés).

### Client Linux (`crates/reborn-app`, macroquad 0.4)
- Mode **atlas** (navigation des 149 textures), mode **sprite/animation** (compose et joue les frames
  à 30 Hz), mode **carte du village** (les 759 objets de `start.data`, losange isométrique coloré
  par préfixe). Touches : TAB (mode), flèches, SPACE, molette, glisser, F.
- Vérifié à l'écran sous Hyprland (captures `grim`).

### Outils d'analyse
- `tools/ghidra/` : scripts Ghidra (`DecompAt`, `DecompXrefs`, `Info`) + projet analysé pour
  `libiceage.so` (base d'image **0x100000** = vaddr ELF + 0x100000). Note `research/10-ghidra-element-tables.md`.
- jadx 1.5.7 dans `~/tools/jadx` (DEX), `llvm-objdump`, `grim`.


## Milestone 2 — scène du village réelle ✅
- `reborn-app` mode 2 (TAB) rend maintenant `start.data` avec les **vrais sprites** :
  projection isométrique 64×32, tri par profondeur `(x+y)`, frame composée
  (`bsprite::compose_frame` / `anim_first_frame`) par animation.
- Chargement paresseux : seuls les blobs référencés par les objets placés sont
  décodés (759 objets → 29 animations → 29 textures, 0 non résolu).
- Rendu vérifié à l'écran : île enneigée, 4 plans d'eau (`ld_water`), forêt
  (`env_tree_*`), camp, objets de déco.
- **Animations jouées** (toutes les `aframes` composées, durée par frame).
- **Échelle native par défaut** (zoom 6.83× sur ce cache) → rendu identique en
  proportion à la capture réelle `iav_screen.png` (sapins, arche de pierre,
  glacier, route) ; `F` bascule vue d'ensemble ↔ échelle native.

## Mapping entité → sprite — RÉSOLU ✅
Règle établie par Ghidra et validée (768/768 éléments) :
- `template+0x5e` = **id sprite** → archive `46 + 2*(id/100)`, blob `id % 100`
  (ex. 1001 → `66_001.bin`) ;
- `template+0x5c` = **index d'animation** dans ce blob ;
- variantes saison/DLC dans `template+0x70` → champs alternatifs `+0x130`/`+0xd0`/`+0x132`.
- `reborn-formats::tables::parse_elements` lit les 768 records de `21_001` ;
  `elements_check` vérifie la résolution (768/768 OK), `anim_probe` rend une animation.
- Vérifié à l'image : `env_tree_m` = sapin enneigé, `env_tree_orange` = arbre d'automne.
- Détail : `research/10-ghidra-element-tables.md`.

## Points ouverts mineurs
- Sentinelle FModule `255`/`0xC0` ; flags flip/rotation ; 4 octets de méta de queue BSPRITE ; `40.pak_000`.
- 62 archives `.amz` non lues (zip64 / data descriptor) ; `21_010` (60 Ko) indéchiffrable.
- Ordre glyphe → codepoint Unicode à déterminer.
- Décodage des banques `.mpc` (20000–20003, ~315 sons).

## Ancien prototype TypeScript — supprimé
- Maquette web v0.1 (moteur TS + Phaser) supprimée du dépôt avec son contenu (`content/`, `game/`,
  `tools/validate_content.mjs`). Historique dans Git.

## Prochaines étapes
1. Lever le mapping entité → atlas (Ghidra sur le chargeur `21_001`/`21_002`).
2. Rendre la scène réelle du village (tuiles `tile.data` + objets `start.data` + sprites).
3. Terminer les schémas de tables restants et décoder les `.mpc`.
4. Écrire `reborn-core` (temps injecté) puis brancher `reborn-render` / `reborn-app`.
5. Phases 5 (validation 1:1), 6 (APK Android), 7 (en ligne, plus tard).
