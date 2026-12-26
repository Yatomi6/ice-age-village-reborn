# État d'avancement

_Dernière mise à jour : 26 déc. 2025 — village jouable (sprites originaux), production des animaux
et sauvegarde/chargement au format original `IceAgeMap`._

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

## Milestone 3 — boucle de jeu + sauvegarde originale ✅ (partiel)
- **Format `IceAgeMap` décodé** (`reborn-formats::save`, doc `research/11-save-format.md`) :
  en-tête 104 o opaque + 456 objets (`u16 nom, i16 x, i16 y, 18 o état`),
  ré-encodage identique octet pour octet sur les 2 captures d'émulateur.
- **Production des animaux** (confiance moyenne, table `21_001`) :
  `ints[1]` = durée de cycle en ms, `ints[4]` = pièces récoltées
  (ex. `ani_aardvark` 1 h → 1050, `ani_mammoth` 15 min → 1450).
  `reborn-core` : `schedule_production`, `ready_count`, `collect`, `collect_all`
  (temps injecté, testé).
- **Sauvegarde/chargement** : `Game::from_save` / `Game::to_save` (en-tête de
  base conservé, état brut des objets préservé) ; client : `S` sauvegarde en
  XTEA dans `~/iav-save/IceAgeMap`, chargement automatique au démarrage.
- **Client** : bulles jaunes au-dessus des animaux prêts, clic pour récolter,
  `C` récolte tout, HUD pièces / prêts / timer de sélection ; triche `G` retirée.
- **Sprites à la demande + boutique complète** : `World::ensure_sprite` décode
  n'importe quel élément de `21_001` depuis son blob BSPRITE (objet de sauvegarde
  ou achat) ; la boutique (`P`) liste tous les `ani_*`/`deco_*` ayant un prix
  dans `21_002` et un blob présent (519 entrées), avec prix et production
  (+pièces / durée) affichés dans le HUD.
- **Profil joueur (`IceAgePlayerVO`)** : `reborn_formats::save::parse_player`
  décode nom (`Yatomi`), niveau (2), XP (4038), glands (20) depuis le fichier
  original; chargé par le client depuis `~/iav-save/IceAgePlayerVO` et affiché
  dans le HUD (Niveau/XP réels). Vérifié en exécution.
- **Ghidra** : base d'image `0x100000` comprise (adresse Ghidra = vaddr +
  `0x100000`) ; chargeur de sauvegarde générique décompilé (`FUN_004ba8f8`,
  XTEA clé `0x007FA1E9`), parseur d'entrée `FUN_00667184` identifié.

## Milestone 4 — quêtes (définitions + suivi + panneau) ✅
- **Tables quêtes décodées** : `21_003` (1 320 quêtes : 3 tâches, récompenses,
  entité cible, clés Intro/Title/Hint/End, id, condition, flags) et `21_004`
  (1 518 tâches : kind, compteurs, entité, clés). 1 504 liens tâche→tâche OK.
  Doc `research/12-quests.md`, parseurs `reborn-formats::quests`.
- **`IceAgeQuestStatuses`** : encodage 1:1 ajouté (`encode_quests`,
  `QuestStatus::raw`), round-trip testé.
- **`reborn-core::QuestLog`** : quête active (statut `state == 0` sinon
  première quête non commencée), suivi automatique des tâches kind 2
  (placer/acheter), 9 (récolter), 19 (pièces), passage à `state = 1` quand
  toutes les tâches sont faites ; testé.
- **Client** : panneau « QUETE » en haut à gauche avec titre + tâches en
  français (`.LANG`), coche des tâches faites, sauvegarde de
  `IceAgeQuestStatuses` avec `S`. Vérifié à l'écran (capture).

## Milestone 5 — audio original (Musepack) ✅
- Pack audio `20000`–`20003` décodé : ZIP avec `soundpack` XML (314 sons) et
  102 `.mpc` **Musepack SV8** convertis en WAV dans `~/iav-cache/audio`
  (`tools/audio_extract.py`, manifeste `manifest.tsv`). Doc `research/13-audio.md`.
- Client : feature `audio` de macroquad activée ; ambiance, musique du village
  (`m_map_1`) et SFX UI (achat, placement, récolte, clic boutique) branchés et
  chargés au démarrage (102 sons) + SFX propres à chaque animal/décor via `ElementDef::a0`. Vérifié : chargement OK, app stable.

## Milestone 6 — collections + sauvegardes associées ✅
- Table `21_012` décodée : 32 collections (4 emplacements d'animaux, palier,
  pièces, animal bonus, id), 100 % parsée.
- Sauvegardes `IceAgeCollections` (version + 32 entrées, 16 octets d'état) et
  `IceAgeNewAchievements` (37 succès) parsées/encodées. Doc `research/14-collections.md`.
- Client : touche `O` → panneau COLLECTIONS (titres FR, animaux présents/requis,
  récompense, coche de complétion). Touche `K` → panneau SUCCES (37 succès,
  titres FR, coche selon `IceAgeNewAchievements`). Vérifié au lancement.

## Milestone 7 — récompenses quêtes & collections ✅
- Quêtes : quand toutes les tâches sont faites, la quête passe terminée et verse
  `reward_a` en XP et `reward_c` en pièces (confiance moyenne), son de level-up.
  `QuestLog::on_placed/on_collected/on_coins` renvoient la quête terminée (testé).
- Collections : détection automatique quand tous les animaux requis sont dans
  le village → pièces de la collection versées, état écrit dans
  `IceAgeCollections` (`S`), son de collection complétée.
- Vérifié au lancement (données chargées, app stable) et `cargo test` OK.

## Milestone 8 — panneau boutique localisé ✅
- Panneau BOUTIQUE à droite (9 entrées autour de la sélection) : noms
  français issus des `.LANG` (`ElementDef::loc_key`), prix, rendement
  (+pièces / durée), couleur selon abordabilité. Touche `P` pour défiler.
- Vérifié : build OK, lancement réel sans erreur, données chargées.

## Milestone 9 — progression persistée & succès liés aux collections ✅
- `patch_player` (IceAgePlayerVO) : niveau / XP / glands réécrits dans le buffer
  original en conservant le reste (nom, dates, champs opaques) — utilisé par `S`.
- `encode_new_achievements` : sauvegarde des succès (`IceAgeNewAchievements`).
- Client : une collection complétée débloque le succès associé
  (`AchievementDef::reference`), joue `sfx_achievement`, et `S` écrit
  `IceAgeMap`, `IceAgeQuestStatuses`, `IceAgeCollections`,
  `IceAgeNewAchievements` et `IceAgePlayerVO` patché.
- Tests ajoutés (`patch_player`, encode achievements).

## Milestone 10 — écran d'accueil + démarrage village par défaut ✅
- Nouvel écran d'accueil (titre original `.LANG` `SNS_Game_Title`, musique
  `m_title` en boucle) avec « APPUIE SUR ENTREE POUR JOUER ».
- Entrée/Espace : arrête la musique d'accueil, lance le village en mode 2
  (musique `m_map_1` + ambiance).
- Le client démarre désormais sur le village par défaut (`REBORN_MODE` permet
  toujours de forcer atlas=0 / sprite=1 / village=2).
- Vérifié à l'écran (capture) et au lancement.

## Points ouverts mineurs
- Sentinelle FModule `255`/`0xC0` ; flags flip/rotation ; 4 octets de méta de queue BSPRITE ; `40.pak_000`.
- 62 archives `.amz` non lues (zip64 / data descriptor) ; `21_010` (60 Ko) indéchiffrable.
- Ordre glyphe → codepoint Unicode à déterminer.
- Décodage des banques `.mpc` (20000–20003, ~315 sons).
- Préambule de `21_003` (graphe de prérequis des quêtes) non décodé ; sémantique
  exacte de `state` et des récompenses à confirmer en jeu.

## Ancien prototype TypeScript — supprimé
- Maquette web v0.1 (moteur TS + Phaser) supprimée du dépôt avec son contenu (`content/`, `game/`,
  `tools/validate_content.mjs`). Historique dans Git.

## Prochaines étapes
1. Décoder l'en-tête de `IceAgeMap` (pièces) et vérifier niveau/XP du profil sur l'APK.
2. Décoder `IceAgeBreeding`, `IceAgeQuestStatuses`, `IceAgeInventory`, niveaux/XP (`21_023`/`21_024`).
3. Terminer les schémas de tables restants, l'ordre glyphe → Unicode et les `.mpc` (sons).
4. Brancher quêtes, collecte, boutique complète et UI réelle dans `reborn-app`.
5. Phases 5 (validation 1:1), 6 (APK Android), 7 (en ligne, plus tard).
