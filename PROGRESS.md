# État d'avancement

_Mise à jour du 28 décembre 2026._
### Contrôles CI et menus

Les trois workflows installent evdev. Android et release demandent platform-tools dès la préparation. La commande ./dev visual contrôle localement un panneau sous Xvfb. Options présente des commandes sous le cadre. Aucune conformité visuelle déclarée.


### Audit Ghidra et nouvelle file UI

Les [16 projets vérifiés](research/75-audit-dossiers-ui.md) portent la même empreinte de programme. La [revue SRC04](docs/progress/ui-src04.md) classe les preuves et limites du HUD. Aucune nouvelle décompilation. Les fiches sont réordonnées par dépendances et priorité dans le [tableau](docs/progress/board.md). Sept enquêtes peuvent commencer sans Ghidra. [Remise](docs/progress/ghidra-file.md).

### Distribution initiale de la revue complète de l’interface

[108 fiches réparties en 15 domaines](docs/progress/tasks/ui/README.md), dont huit enquêtes à l’ouverture de la file. [Consignes de distribution](docs/progress/tasks/ui/COORDINATION.md). Les fonctions appelées, les données locales et les tests instrumentés guident la revue. Les changements visibles suivent la [recette hors écran](docs/validation/visuel.md). Les dix réservations existantes sont conservées. Voir [la remise](docs/progress/ui-file.md).

### Corrections du HUD et des panneaux

[Code et limites](docs/progress/ui-correctifs.md) et [recette Linux](docs/validation/revue-parcours.md). Alignement et saisie du HUD, fondu de progression, tutoriel, textes des panneaux et icônes de prix revus. Cinq tailles testées. La validation visuelle reste partielle.

### Revue initiale du client après IC1

Le HUD est branché mais sa recette visuelle reste ouverte. [Reproduction Linux et limites](docs/progress/ui-revue.md). Les fiches [R01 à R06 et RG1](docs/progress/board.md) reprennent la barre haute, les commandes, la progression, les dialogues et les parcours. Commencer par R01. Aucune modification du rendu à cette étape.

## Orientation actuelle

Le client Linux évolue panneau par panneau. Le HUD et le menu sont intégrés.
Les dossiers Boutique et Collections sont disponibles. Chaque comportement
doit rester sourcé. Voir la [feuille de route](ROADMAP.md) et le
[tableau de bord](docs/progress/board.md) pour les priorités actuelles.
Les entrées datées ci-dessous retracent les décisions antérieures.

### Tableau de bord décompilation

| Élément | État |
|---|---|
| Assets APK (extraction) | ✅ complet et vérifié (`tools/verify_extraction.py`) |
| Tables `21_0xx` | ✅ 31/31 extraites et déchiffrées ; 🟡 ~10 schémas complets |
| Langues `.LANG` | ✅ 16/16, 13 784 entrées |
| Audio | ✅ 381 WAV ; 212 `.mpc` référencés absents de l'APK |
| `libiceage.so` | 58 090 fonctions (Ghidra) ; 🟡 ~25 analysées |
| Validation comparative (captures/playthrough/sauvegardes) | ⚪ à mettre en place |

## Grille de statut (règle de lecture)

| Statut | Signification |
|---|---|
| ⚪ Absent | Fonctionnalité non implémentée |
| 🔴 Provisoire | Comportement approximatif, valeurs non sourcées |
| 🟠 Documenté | Données et comportement identifiés, pas encore codés |
| 🟡 Implémenté | Fonctionnel dans Reborn, non comparé à l'original |
| 🟢 Vérifié | Comparé aux références originales (captures, playthrough, test en jeu) |

Règle : « fonctionne » ≠ « terminé ». Une fonctionnalité n'est 🟢 que si elle a été
comparée à l'original. Les affirmations trop optimistes sont corrigées ci-dessous.

## Auto-évaluation corrigée (26 déc. 2026)

| Domaine | Statut | Précision |
|---|---|---|
| Sprites / animations / polices / textes / audio fournis | 🟡 | rendus depuis les assets originaux, mais échelle, ancrages, transparences, tri de profondeur et durées ne sont pas encore comparés pixel par pixel |
| Intégrité des assets | 🟡 | extraction complète vérifiée (`tools/verify_extraction.py`) : 741 blobs, 149 textures, 31 tables (dont `21_010` en clair), 16 langues, 381 WAV, 146 entrées `.amz` ; 131 blobs sans pixels (stubs) |
| Économie (prix, production) | 🟡 | champs `21_001`/`21_002` lus, confiance moyenne, non recoupés en jeu |
| Niveaux / XP / déblocages / accélérations / bonus de famille | 🟡 | seuils d'XP réels décodés (`21_011`, Ghidra) et intégrés ; déblocages de quêtes (niveau + quêtes requises) décodés ; reste à recouper en jeu |
| Collisions / grille / placement | 🔴 | données `tile.data`/`collision.data` extraites mais moteur non conforme à l'original |
| Élevage / nurserie / familles | ⚪ | non implémenté |
| Quêtes (objectifs, récompenses, dialogues) | 🟡 | prérequis décodés (4 emplacements, niveau + quêtes, ET) et parsés ; 3 types de tâches suivis ; dialogues/récompenses à confirmer en jeu |
| Collections / succès | 🟡 | fonctionnels, non comparés à l'original |
| Mini-jeux / Dino World | ⚪ | non implémentés |
| Sauvegardes | 🟡 | relecture/ré-encodage XTEA vérifiés octet pour octet ; l'acceptation par le jeu original après modification de tous les champs n'est **pas** encore validée |
| Interface 1:1 (positions/transitions) | ⚪ | UI fonctionnelle mais non calquée sur les écrans originaux |
| Validation comparative automatique | ⚪ | pas encore de comparaison de captures ni de scénarios |
| Android | ⚪ | non commencé |

## Progression locale et économie
- La touche S enregistre aussi `<carte>.reborn.json` à côté de la carte. Conserver
  les deux fichiers ensemble. Le solde antérieur à la première sauvegarde Reborn
  reste inconnu (500 par défaut). Le profil existant est prioritaire pour XP,
  niveau et glands. Voir [format local](research/15-local-progress.md).
- Les tâches validées et les montants récoltés par quête sont mémorisés.
  Récoltes individuelles et collectives alimentent le même compteur.
- Journal transactionnel Linux et reprise au démarrage avant lecture. Une génération
  précédente est conservée. Voir [le guide](docs/infrastructure.md).
- Seuils de niveau facultatifs avec provenance dans le cache. Sans table
  validée, le niveau est conservé et les XP continuent de progresser.
- 31 tests réussis, dont reprise hors ligne, progression et erreur d’écriture.

## Décisions actives
- **1:1** : visuel, sons, polices, textes, chiffres, sauvegardes = ceux de l'original.
- **Rust**, cible 1 : application **Linux** ; cible 2 : **APK Android**.
- Assets originaux chargés depuis un cache local hors dépôt ; **rien de propriétaire n'est commité**, dépôt public depuis le 26 décembre 2026.
- Sauvegardes au format original (`iav_save.bin`). En ligne : plus tard.

## Vue par phase

| Phase | État |
|-------|------|
| 0 — Socle Rust | ✅ workspace `reborn-formats` / `reborn-import` / `reborn-app`, `cargo test --workspace` OK |
| 1 — Formats | 🟡 extraction exhaustive terminée ; reste le mapping glyphe → codepoint |
| 2 — Données exactes | 🟡 tables 21 et lang extraites ; schémas partiels ; sauvegardes lisibles en XTEA |
| 3 — Moteur (`reborn-core`) | 🟡 achats, production, quêtes et progression partielle |
| 4 — Client Linux | 🟡 `reborn-app` : village jouable, boutique, audio, collections et succès |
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
- 131 blobs BSPRITE sans charge de pixels (stubs 66–572 o, normaux).
- Ordre glyphe → codepoint Unicode à déterminer.
- Couverture audio à vérifier au-delà des 102 fichiers convertis.
- Préambule de `21_003` (graphe de prérequis des quêtes) non décodé ; sémantique
  exacte de `state` et des récompenses à confirmer en jeu.

## Milestone 11 — extraction complète des fichiers du jeu ✅
- `tools/verify_extraction.py` : audit de complétude — **OK** (741 blobs AuroraX,
  2 fichiers bruts, 381 WAV, 146 entrées `.amz`, 149 textures, 31 tables, 16 langues).
- Les 62 « archives `.amz` non lues » étaient les `.mpc` du pack audio DLC
  (`20.split_*`) : déjà extraits/convertis (381 WAV) ; plus rien ne manque côté
  `.amz` ni côté audio.
- `21_010` identifié : liste noire de mots (filtre de chat) **en clair** en 8
  langues (5 038 mots) — `reborn-import` ne la déchiffre plus en XTEA,
  `tools/wordlist_extract.py` l'exporte dans `~/iav-cache/wordlist/`.
- `tools/aurora_extract.py` conserve aussi les assets non-AuroraX (`raw_0.bin`,
  `raw_999.bin` = manifeste d'archives).
- `tools/audio_extract.py` convertit aussi les `.mpc` hors XML
  (`sfx_roulette_tick`) et copie les fichiers annexes (`soundsInfo.dat`,
  `m_minigame_water.vxn`) dans `audio/extra/`.
- Détail et commandes de reproduction : `research/16-extraction-complete.md`.

## Milestone 12 — niveaux/XP et prérequis de quêtes décodés (Ghidra) ✅
- **`21_011` = seuils d'XP par niveau** : 25 enregistrements
  `(level, xp_to_next)` ; niveau max 25. `FUN_0071590c` soustrait le seuil
  et reporte le reliquat. Parsers `tables::parse_levels` / `level_steps`,
  `Game::set_level_steps` + `add_xp` (report), chargé depuis
  `~/iav-cache/tables/21_011.bin` (`progress::load_levels`).
- **Prérequis de quêtes (`21_003`)** : 4 emplacements
  `(mode, value, extra, quest)` combinés en ET — `mode` 1 = quête requise,
  `mode` 2 = niveau minimum. Parseur séquentiel corrigé (les 1 320 quêtes,
  y compris les 2 quêtes à liste `extra` de longueur 2). `QuestDef::prereqs`.
- Détail des adresses et des formats : `research/17-economy-levels-quests.md`.
- Vérifié : `cargo test --workspace` (32 tests) et `levels_check` sur le cache.

## Ancien prototype TypeScript — supprimé
- Maquette web v0.1 (moteur TS + Phaser) supprimée du dépôt avec son contenu (`content/`, `game/`,
  `tools/validate_content.mjs`). Historique dans Git.

## Prochaines étapes
1. Valider le solde initial et les seuils de niveau avec des données sourcées.
2. Compléter les tests synthétiques par des essais de reprise sur plusieurs sessions.
3. Compléter élevage, inventaire et conditions de déblocage.
4. Vérifier les prérequis, compteurs et récompenses des quêtes, puis les interfaces.
5. Validation, portage Android et, plus tard, fonctions en ligne.

## Infrastructure Linux et outils de développement

- CI Linux et artefact manuel ou tagué. Vérifications locales réussies, avertissements Clippy existants.

- Diagnostics et benchmark Linux testés sur un atlas synthétique de 90 images sous Xvnc.

- Protocole multi-agents dans AGENTS.md. Création et isolation vérifiées dans un dépôt temporaire.

- Sauvegardes Linux avec verrou, journal, reprise avant lecture et génération précédente. Tests de concurrence et interruption entre renommages.

- Cache hors Git, différences par fichier et reconstruction dans un dossier neuf. Trois tests synthétiques réussis.

- Mods déclaratifs v1 et F5, 100 000 mutations synthétiques testées. Exemple lavande chargé sous Xvnc.

- 38 tests Rust et 4 Python. 100 000 mutations par cible sur le journal et les mods. Deux agents simulés dans un dépôt temporaire.

- Guide Linux et multi-agents publié dans docs/infrastructure.md. Affichage des statistiques intermédiaires pendant les mesures.

## Milestone 13 — tables VIP/projets/PNJ, types de tâches, harnais de comparaison ✅
- **Nouvelles tables décodées et parsées** (`reborn-formats`, 100 % des
  enregistrements lus, tests synthétiques) :
  - `21_013` — 9 villages PNJ (clés de messages, carte `.amz`) ;
  - `21_022` — 6 niveaux VIP (seuils 0/20/260/560/1660/4000, récompenses) ;
  - `21_023` — 51 avantages VIP (types 1..14, valeurs signées) ;
  - `21_024` — 15 fiches d'avantages VIP ;
  - `21_025` — 7 libellés de niveaux ;
  - `21_030` — 5 paliers de niveau animal (niveaux 1..50) ;
  - `21_016` — 60 niveaux de projets joueur (10 projets × 6 niveaux, prix) ;
  - `21_029` — structure lue (25 enregistrements) mais sémantique non confirmée.
  Doc : `research/19-vip-animal-tiers-npcs.md` ;
  exemple `tables_new_check` (sortie vérifiée sur le cache).
- **52 types de tâches de quête** décodés depuis Ghidra : `FUN_006c6428`
  (modèles de progression : correspondance d'entité / valeur absolue / liste
  d'entités / incrément) et `FUN_006caac0` (déclencheurs périodiques).
  `reborn_formats::quests::TaskKind` + `TaskDef::kind_enum()` couvrent les
  52 kinds. Doc mise à jour : `research/12-quests.md`. Récompenses
  `reward_a/b/c` toujours non confirmées.
- **Harnais de comparaison de captures** : `tools/compare_captures.py`
  (PNG pur stdlib, MAE/PSNR/fraction de pixels divergents, image de diff,
  crop), protocole dans `research/20-comparison-harness.md`. Vérifié sur
  `~/apks/iav_screen*.png`.
- **Élevage (préliminaire, Ghidra)** : `IceAgeBreeding` est sérialisé via
  `FUN_0082edbc` ; `FUN_00670858` gère 3 emplacements de nurserie (slots
  `+0x48`, ids parents `+0xec`/`+0xf0` de la définition d'élément). Pas de
  capture de sauvegarde disponible pour valider le format.
- **Tests** : `cargo test --workspace` → 44 tests OK (7 formats + 9 autres +
  28 core). Prochaine priorité inchangée : élevage/familles et déblocages.

## Outillage autonome du 26 décembre 2026

- [Commandes et reprise multi-agents](docs/developpement.md), consignes locales par crate, intégration testée dans un worktree éphémère, vérification des liens et de l’index.
- Diagnostics, graphe des dépendances, changelog, historique des mesures et rapports de crash locaux. Contrôle strict des dépendances avec une alerte connue sur Macroquad 0.4.16.
- Paquet Arch et AppImage produits, test graphique synthétique passé sur le client et l’AppImage. APK de diagnostic JNI ARM64 signé et vérifié, sans essai sur appareil. Le portage du client reste à faire.

## Orchestration multi-agents (26 décembre 2026)

- Guide permanent [docs/orchestration.md](docs/orchestration.md), tableau de bord
  [docs/progress/board.md](docs/progress/board.md), fiches de tâches dans
  `docs/progress/tasks/` et prompts dans `docs/prompts/`.
- Lanceur `bash tools/session.sh <tache> [--resume|--ro]` (réutilise
  `tools/agent.sh` pour le worktree et l'isolation du profil).
- Capacités Freepi vérifiées : contexte 850 k tokens, sortie 32 768 tokens,
  compactage auto (réserve 16 384, rétention 20 k), 4 sous-agents simultanés,
  8 tâches par plan, 16 en workflow, modèle gratuit du parent pour les
  sous-agents.
- Ressources mesurées : 12 threads, ~5 Gio de RAM disponible, 112 Gio de disque ;
  plafond recommandé de 2 compilations simultanées (`CARGO_BUILD_JOBS=3`) et
  accès Ghidra exclusif.

## Étapes du 26 décembre 2026 (agents parallèles)

- **G1 — Élevage (`IceAgeBreeding`) intégrée** (branche `agent/elevage`,
  commit `aa542c98`). Format décodé et documenté (`research/22-breeding.md`) :
  3 emplacements, 117 octets utiles + bourrage XTEA, remap des anciens ids
  d'espèce. `crates/reborn-formats/src/breeding.rs` (parseur/encodeur) +
  5 tests synthétiques, aller-retour vérifié sur `/tmp/cap1`. Limite : aucune
  capture avec un emplacement occupé ; sens de `flag` et `timer_or_value` à
  confirmer. Suite complète OK (intégration validée).
- **F1 — Glyphes** : première session interrompue par une erreur d'image
  (`this image cannot be used`) sans commit ; relancée dans le même worktree
  avec consigne d'analyser les PNG en Python.

- **Q1 — Quêtes intégrée** (branche `agent/quetes-recompenses`, commit
  `4b63c4d5`). Récompenses confirmées par Ghidra (`reward_a` = pièces,
  `reward_b` = 2ᵉ monnaie, `reward_c` = XP) et bloc d'état de 35 octets ;
  `research/23-quest-rewards.md`, 52 `TaskKinds` couverts. `main.rs` corrigé
  pour utiliser `reward_coins()` / `reward_xp()`.
- **Politique d'orchestration** : 1 seule session productive à la fois ;
  parallélisme interne par sous-agents lecture seule.

- **H1 — Harnais de comparaison intégré** (branche `agent/harnais-comparaison`,
  commit `0fe4ebe2`). `tools/compare_captures.py` étendu (paires/scénarios,
  seuils, verdict JSON), 17 tests Python (`tools/test_infra_compare.py`),
  protocole `research/20-comparison-harness.md` mis à jour.
- **S1 (sauvegardes)** attribuée à Codex dans `agent/sauvegardes` ;
  **E1 (économie)** attribuée à FreeBuff dans `agent/economie`.
- **S1 — Sauvegardes intégrée** (branche `agent/sauvegardes`, commit
  `eba069be`). `research/27-saves-fields.md`, `research/11-save-format.md`
  actualisé, lecture seule des champs et tests de captures
  (`crates/reborn-formats/tests/save_captures.rs`).
- **V1 (règles du village)** attribuée à Codex dans `agent/village-regles`.
- **F1 — Mapping glyphes intégrée** (branche `agent/glyphes`, commit
  `55c5995c`). `tools/glyph_mapping.py` produit `~/iav-cache/fonts/glyph-map.json`
  (hors Git), 4 tests Python ; `research/25-glyph-mapping.md` documente l'ordre
  des frames et le bug d'index de module BSPRITE >1024. Limites : frames extras
  et kana non résolus ; suivi confié à **F2** (`docs/progress/tasks/f2-glyphes-suite.md`).
- **V1 — Règles du village intégrée** (branche `agent/village-regles`, commit
  `a06e9c75`). `research/26-village-rules.md`, `crates/reborn-core/src/village.rs`
  + tests déterministes (occupation, placement, insertion par couche).
- **F2 (suite glyphes)** attribuée à Codex dans `agent/glyphes-suite`.
- **A1 — Élevage moteur intégrée** (branche `agent/elevage-moteur`, commit
  `e809c7b5`). `crates/reborn-core/src/breeding.rs` + tests, `research/22-breeding.md`
  complété.
- **A2 (familles/accélération/collecte d'élevage)** attribuée à Copilot dans
  `agent/familles-elevage`.
- **E1 — Économie intégrée** (branche `agent/economie`, commit `1cb14292`).
  `research/24-economy.md`, parseurs `21_002/21_000/21_029/21_015` et
  `vip_adjust_percent` dans `reborn-formats::tables` (+ tests).
- **I1 (interface 1:1)** attribuée à FreeBuff dans `agent/interface-1to1`.
- **F2 — Glyphes suite intégrée** (branche `agent/glyphes-suite`, commit
  `6093cb60`). Frames/alphabets complétés, correctif BSPRITE >1024 modules
  (`crates/reborn-formats/src/bsprite.rs`) + tests, docs mis à jour.
- **J1 (simulation déterministe intégrée)** attribuée à Codex dans
  `agent/simulation-core`.
- **K1 (collections, succès et événements datés)** attribuée à Antigravity
  dans `agent/collections-evenements`.
- **A2, J1, K1, M1, I1 intégrées** : familles/accélération (A2), simulation
  déterministe `reborn-core` (J1, champ `Baby` adapté à A2), collections et
  événements (K1), mini-jeux/Dino World (M1), interface 1:1 (I1).
- **Nouvelle vague attribuée** : R1 (rendu/animations, Codex), B2
  (boutique/inventaire, Antigravity), T1 (collections core, FreePi), W1
  (mini-jeux core, Copilot), Q2 (intégration app, FreeBuff).
- **B2 — Boutique/inventaire intégrée** (branche `agent/boutique-inventaire`,
  commit `d36e635e`). `research/33-boutique-inventaire.md` et module
  `crates/reborn-formats/src/shop.rs` (+ tests).
- **N1 (audio en jeu)** attribuée à Antigravity/Gemini dans `agent/audio-jeu`.
- **R1, W1, Q2 intégrées** : rendu/animations (`reborn-core::anim`, R1),
  mini-jeux/Dino World (`reborn-core::minigames`, W1), intégration app des
  tables E1 et libellés I1 (Q2, `reborn-app/src/main.rs`).
- **Vague suivante** : E3 (simulation commerce/production, Codex), D2 (rendu
  app polices/glyphes/écrans, FreeBuff), P2 (packaging Android, Copilot).
- **T1 — Collections/succès/événements dans `reborn-core` intégrée** (commit
  `97e3db82`). Module `collections.rs` + tests.
- **N1 (audio)** : session Antigravity arrêtée sans commit (crédits épuisés) ;
  tâche remise à `disponible`.
- **H2 (validation 1:1 / non-régression)** attribuée à FreePi dans
  `agent/validation-1to1`.
- **P2 (packaging Android) et E3 (simulation commerce/inventaire/production)
  intégrées** : `packaging/android/`, `docs/android.md`, `reborn-core::simulation`
  étendu (+ tests transactions/VIP/reprise).
- **N1 (audio)** réattribuée à Copilot ; **G2 (façade de jeu complète et
  sauvegarde unifiée)** attribuée à Codex.
- **H2 (validation), D2 (rendu app) et G2 (façade de jeu complète) intégrées.**
  `tools/playthrough_scenarios.py`, rendu texte/HUD via glyphes et repères I1,
  `reborn-core::game` avec sauvegarde/reprise et replay déterministe.
- **Nouvelle vague** : U1 (intégration app, FreePi), V3 (campagne de captures,
  FreeBuff), R2 (crate `reborn-render`, Codex).
- **N1 — Audio en jeu intégrée** (branche `agent/audio-jeu`, commit
  `dbe890fe`). `research/34-audio-jeu.md` : musiques, ambiances,
  déclenchements `sfx_*`, canaux et banques associées.
- **T2 (dialogues et textes de quêtes)** attribuée à Copilot dans
  `agent/dialogues-quetes`.
- **R2 — crate `reborn-render` intégrée** (commit `dba8311e`). Composition
  déterministe des calques, poses BSPRITE, texte Unicode, repère HUD et
  transitions (`research/37-reborn-render.md`).
- **I2 (import automatique APK → cache)** attribuée à Codex dans
  `agent/import-automatique`.
- **T2 — Dialogues de quêtes intégrée** (commit `f2d81cdd`).
  `tools/quest_dialogues.py`, tests, `research/38-dialogues-quetes.md`.
- **N2 (modèle audio déterministe)** attribuée à Copilot dans `agent/audio-core`.
- **V3 — Campagne de captures intégrée** (commit `60aaa953`).
  `research/36-campagne-captures.md` : écarts 1:1 relevés et priorisés.
- **L1 (packaging Linux)** attribuée à FreeBuff dans `agent/packaging-linux`.
- **I2 — Import automatique APK → cache intégrée** (commit `8dbc7057`).
  `crates/reborn-import` étendu (décompression APK, extraction, reprise,
  tests synthétiques), `docs/import.md`.
- **Codex arrêté** (tokens épuisés) ; plus de nouvelle tâche Codex pour l'instant.
- **U1 (intégration app) et N2 (audio core) intégrées** : la façade G2,
  collections et mini-jeux sont branchés dans `reborn-app/src/main.rs` ;
  `reborn-core::audio` modélise musiques/ambiances/sfx avec temps injecté.
- **R3 (brancher `reborn-render` dans l'app)** attribuée à FreePi ;
  **Q3 (audit de conformité des données)** attribuée à Copilot.
- **L1 — Packaging Linux intégré** (commit `b967005b`). `packaging/linux/`,
  `docs/linux.md` (installation nouvelle machine), tests à blanc.
- **L2 (progression/niveaux/déblocages)** attribuée à FreeBuff dans
  `agent/progression-core`.
- **Q3 — Audit de conformité intégré** (commit `934fd921`).
  `tools/audit_donnees.py`, 39 tests Python, `research/39-audit-donnees.md` :
  31/31 tables inventoriées, 8 tables sans parseur identifiées.
- **E4 (8 tables restantes)** attribuée à Copilot dans `agent/tables-restantes`.
- **L2 — Progression/niveaux/déblocages intégrée** (commit `b76b0c95`).
  `crates/reborn-core/src/progression.rs` + tests (seuils, récompenses,
  déblocages, refus).
- **N3 (couverture audio sfx/banques)** attribuée à FreeBuff dans
  `agent/audio-banques`.
- **N3 — Couverture audio intégrée** (commit `d0670776`).
  `tools/audio_coverage.py`, tests, `research/41-audio-banques.md`.
- **R4 (export SVG des scènes reborn-render)** attribuée à FreeBuff dans
  `agent/rendu-svg`.
- **E4 — Tables restantes intégrée** (commit `490b1064`). Parsers
  `reborn-formats::tables_extra`, `research/40-tables-restantes.md`.
- **E5 (round-trip des tables 21_0xx)** attribuée à Copilot dans
  `agent/tables-roundtrip`.
- **R4 — Export SVG des scènes intégré** (commit `fbe44964`).
  `reborn-render::svg`, tests, `research/42-rendu-svg.md`.
- **E5 — Round-trip des tables intégré** (commit `f2c1b8ec`) : 27 tables
  ré-encodées à l'identique, `research/43-tables-roundtrip.md`.
- **V4 (checklist écrans)** attribuée à FreeBuff dans `agent/checklist-ecrans` ;
  **P3 (build Android réel)** attribuée à Copilot dans `agent/build-android`.
- **R3 — Branchement de `reborn-render` intégré** (commit `667afdff`).
  Le rendu du client passe par la crate (calques, glyphes, poses BSPRITE,
  HUD, transitions).
- **N4 (audio dans le client)** attribuée à FreePi dans `agent/audio-app`.
- **N4 — Audio dans le client intégré** (commit `7158ce83`) : `AudioEngine`
  piloté par `reborn-core::audio` et les banques locales.
- **V4 — Référentiel de conformité des écrans intégré** (commit `746b014e`) :
  `docs/validation/` (11 écrans), `research/44-checklist-ecrans.md`.
- **P3 — Build Android réel intégré** (commit `7687d8bf`) : build ARM64
  reproductible, vérification APK, import réel testé.
- **L3 (progression app)**, **V5 (validation écrans)**, **I3 (échecs import)**
  attribuées à FreePi, FreeBuff et Copilot.
- **I3 — Échecs d'import corrigés et intégrés** (commit `16772833`) :
  275 textures importées, 5 échecs restants documentés.
- **H3 (CI validation)** attribuée à Copilot ; **R5 (scènes render)** attribuée
  à Codex.
- **L3 — Progression dans le client intégrée** (commit `16d44f67`) :
  niveau/XP au HUD, récompenses de niveau, déblocages et reprise.
- **R6 (finalisation des écrans du client)** attribuée à FreePi dans
  `agent/ecrans-client`.
- **V5 — Validation des écrans intégrée** (commit `de3ad54b`) : 18 captures
  locales, rapport priorisé, régressions P0 identifiées (glyphes magenta,
  menu mini-jeux).
- **H3 — Validation CI intégrée** (commit `08a4e767`).
- **V6 (scénarios de comparaison)** attribuée à FreeBuff ;
  **P4 (client Android dans l'APK)** attribuée à Copilot.
- **R5 — Système de scènes render intégré** (commit `22cad7ea`) :
  13 vues, navigation, interactions, SVG de contrôle.
- **S3 (robustesse des sauvegardes)** attribuée à Codex.
- **R7 — Chargement des textures originales dans le client** : tâche P0
  préparée et réservée à Codex, à lancer après R6 (évite les conflits
  `main.rs`).
- **P4 — Client Android** intégré (commit `3640339e`) : build ARM64 de
  `reborn-app` via `--client-build`, limites Android documentées.
- **V6 — Scénarios de comparaison** intégré (commit `818992e1`) : profils,
  résumés Markdown/JSON, tests.
- **S3 — Robustesse des sauvegardes** intégré (commit `d016ae1d`).
- **R7 (textures originales)** attribuée à Codex ; **H4 (CI comparaison)**
  attribuée à Copilot ; **V8 (validation écrans restants)** attribuée à
  FreeBuff.
- **H4 — Comparaison CI intégrée** (commit `a2204a78`).
- **R7 — Textures originales intégrées** (commit `9afdbab6`) : module
  `reborn-app::textures`, atlas/UI/fonds/logo/sol, clé magenta corrigée.
- **P5 (APK Android complet)** attribuée à Codex ; **E6 (round-trip complet)**
  attribuée à Copilot.
- **V8 — Validation des écrans restants intégrée** (commit `16977e9d`) :
  12 captures locales, rapport `docs/validation/rapport-v8.md`.
- **V9 (validation post-R7)** attribuée à FreeBuff.
- **R6 — Écrans du client intégré** (commit `90a4d28b`, conflit `main.rs`
  résolu avec R7 : écran titre R6 + habillage textures R7).
- **D5 (guide du joueur et FAQ)** attribuée à FreePi (tâche légère).
- **E6 — Round-trip des tables restantes intégré** (commit `5638cef1`).
- **P5 — APK Android complet intégré** (commit `f542c485`) : client ARM64,
  import privé, village lancé, limites matérielles documentées.
- **R8 (correctifs bloquants)** attribuée à Codex ; **D6 (templates GitHub)**
  attribuée à Copilot.
- **E7 — Finalisation extraction/formats/données (objectif 100 %)** : tâche
  P0 préparée et réservée à Codex après R8.
- **V9 — Validation post-R7 intégrée** (commit `9cbea5b8`) : 13/20 scénarios
  H2 passent, progression mesurée (99,98 % → 96,9 %), P0 vérifiés.
- **D6 — Templates GitHub intégré** (commit `f220c671`).
- **V10 (validation post-R8)** réservée à FreeBuff ; **P6 (vérification
  Android)** attribuée à Copilot.
- **R8 — Correctifs bloquants intégrée** (commit `f63be9d0`) : menu
  mini-jeux, prix boutique, HUD, libellés.
- **D5 — Guide du joueur et FAQ intégré** (commit `1d3d8898`).
- **L4 (release Linux vérifiée)** attribuée à FreePi.
- **E7 — Finalisation extraction/formats/données intégrée** (commit
  `efbce3da`) : matrice de preuves, vues numériques vérifiées, limites
  documentées.
- **P6 — Vérification Android intégrée** (commit `1ba93cea`) :
  `packaging/android/device-test.sh`, smoke test.
- **R9 (intégration des scènes dans le client)** attribuée à Codex ;
  **H5 (CI Android)** attribuée à Copilot.
- **L4 — Release Linux intégrée** (commit `e51ae1b5`).
- **H5 — CI Android intégrée** (commit `761c8a6b`) : workflow Android.
- **D7 (doc architecture)** attribuée à FreePi ; **H6 (release GitHub)**
  attribuée à Copilot.
- **V10 — Validation post-R8 intégrée** (commit `c81ee979`).
- **R9 — Scènes du client intégré** (commit `85839c6b`) : titre/HUD via R5,
  navigation, menus.
- **R10 (finalisation visuelle 1:1)** attribuée à Codex ; **V11 (validation
  post-R9)** attribuée à FreeBuff.
- **H6 — Workflow de release GitHub intégré** (commit `1dd1a9fe`).
- **P7 (test Android réel)** attribuée à Copilot.
- **D7 — Documentation d'architecture intégrée** (commit `03734821`).
- **R10 (visuels 1:1, Codex)** interrompue faute de tokens : branche partielle
  conservée dans `agent/visuels-1to1` (commits jusqu'à `81daa1a`).
- **D8 (notes de version)** attribuée à FreePi.
- **P7 — Test Android réel intégré** (commit `28e43573`).
- **R10b (reprise R10, finition visuelle 1:1)** attribuée à Copilot, base
  `agent/visuels-1to1` (`81daa1ab`).
- **D8 — Notes de version et CHANGELOG intégrés** (commit `0d0bf724`).
- **R10b — Finition visuelle 1:1 intégrée** (commit `2a6b7397`).
- **R11 — Refonte 1:1 de l'interface (atlas UI original, alignement,
  filtrage)** attribuée à Copilot après retour visuel du propriétaire.
- **V11 — Validation post-R9 intégrée** (commit `2cfcc2e3`).
- **V12 (plan de correction 1:1)** attribuée à FreeBuff ; **D9 (page GitHub
  actualisée)** attribuée à FreePi.
- **V12 (plan corrections), R11 (UI atlas) et D9 (README) intégrés**.

## Orchestration — 26 décembre 2026 (vague C1..C8)

- Le plan V12 (`docs/validation/plan-corrections-1to1.md`) devient le backlog
  actif, découpé en fiches `docs/progress/tasks/c1..c8*.md` et prompts
  `docs/prompts/c*.md`. Board mis à jour (`docs/progress/board.md`).
- **Un seul agent à la fois sur `crates/reborn-app/src/main.rs`** : C1 puis
  C5/C6/C7. C2 (audio), C3 (glyphes), C4 (Ghidra exclusif) et C8 (références
  originales, bloquée par l'accès émulateur) sont hors `main.rs`.
- Vérification de base avant répartition : `./dev check` vert (52 tests Python,
  build + tests + Clippy Rust OK, avertissements Clippy préexistants).
- `R10` marquée intégrée : son contenu est absorbé par R10b/R11/V12.

## Orchestration — 26 décembre 2026 (vague UI Reborn)

- **Nouvelle direction (propriétaire)** : le HUD, les menus et l'interface sont
  reconstruits par nous (UI Reborn) à partir des 28 captures du jeu original
  (`screenshots/`, hors Git, ignoré). Objectif : efficacité du projet et QoL
  joueur. La conformité pixel 1:1 de l'interface (PC-01/C8) n'est plus
  bloquante ; les valeurs de gameplay restent data-driven (`.LANG`/tables).
- Fiches créées : **R12** (design system + inventaire des captures), **C9**
  (kit `ui_reborn.rs` + HUD), **C10** (boutique/inventaire/collections),
  **C11** (nurserie), **C12** (carte/social), **C13** (mini-jeux), **V13**
  (validation QoL hors dépôt). Prompts `docs/prompts/r12-*`, `c9-*`..`c13-*`,
  `v13-*` ajoutés ; prompts C5/C6/C7 réorientés vers `ui_reborn.rs`.
- Ordre retenu : R12 → C1 (seul agent sur `main.rs`) → C9 → C10/C11/C13/C5/C6/C7
  un à un → C12 (après C7) → V13 ; C2/C3/C4 hors `main.rs` selon les créneaux
  serveur (C4 : Ghidra exclusif).
- **C2 — Sons d'achat et couverture audio UI intégrée** (branche
  `agent/audio-achats`, commit `dcced5c8`). Les sons `sfx_shop_object_buy` et
  `sfx_shop_object_locked` sont absents du pack audio APK, des splits AMZ et du
  cache local (absence documentée) ; test Python ajouté pour suivre ce trou de
  couverture. Intégration : 53 tests Python OK, `./dev check` OK.
- **R12 — Spécification UI Reborn intégrée** (branche `agent/spec-ui-reborn`,
  commit `d6847842`). `docs/design/ui-reborn.md` (palette mesurée, typographie,
  composants, gabarits, provenance/confiance) et `docs/design/inventaire-captures.md`
  (28 captures 1168×730 décrites et mappées). Décision canvas : positions en %
  de la zone utile, layout testé en 1280×720 et 938×522. **C4 attribuée à
  FreeBuff** (Ghidra exclusif).
- **C3 — Accents et glyphes manquants intégrée** (branche `agent/glyphes-accents`,
  commit `598f3993`). L'atlas latin `1_000.bin` contient les 7 accents français
  et l'apostrophe droite : mapping avec blob, frame et confiance élevée dans
  `tools/glyph_mapping.py` + cache local régénéré ; 7 tests Python OK.
- **C9 attribuée à Copilot** (libre pendant C4), à lancer sur `main` dès que C1
  est intégrée (seul écrivain `main.rs`).
- **C4 — Barèmes mini-jeux / Dino / loterie intégrée** (branche
  `agent/decompilation-recompenses`, commit `5b77375f`). Ghidra (lecture seule) :
  aucun barème chiffré dans le client ; configs LiveOps serveur (`21_020`
  schéma confirmé, `21_018` sans récompense, jackpot Kung Fu Scrat 6000 ms).
  `research/54-recompenses-minijeux.md`, commentaires de provenance et test
  synthétique dans `reborn_formats::tables_extra`.
- **D10 — Actualisation de `ROADMAP.md` attribuée à FreeBuff** (branche
  `agent/roadmap-actuel`, docs seulement) pendant que C1 reste en cours.
- **C1 — Correctifs client rapides intégrée** (branche `agent/correctifs-clic`,
  commit `7d895d2e`). Clic sur sol vide sans effet (PC-06), formateur `.LANG`
  avec substituants et masquage des jetons sans valeur (PC-08), étape de
  confirmation d'achat distincte (PC-11), repli localisé `?` + diagnostic
  pour les clés manquantes (PC-18) ; `research/54-formatage-lang.md` ;
  tests `ui_tests` OK, `./dev agent check` OK.
- **D10 — `ROADMAP.md` actualisé et intégré** (branche `agent/roadmap-actuel`,
  commit `7c160f65`).
- **Fiches C14 (quêtes, dialogues guidés et popups UI Reborn), C15 (tutoriel
  de première partie, Ghidra) et C16 (animations scénarisées de déblocage :
  Buck/Dino World, bateau pirate) ajoutées** au board avec leurs prompts,
  après constat que le tutoriel n'est pas implémenté et que les scènes
  guidées de quêtes sont partielles (3 types de tâches sur 52, pas de
  dialogue ni de popup de quête).
- **R14 — Spécification des écrans secondaires UI Reborn intégrée** (branche
  `agent/spec-ui-ecrans`, commit `b8fb0e55`). `docs/design/ui-reborn-ecrans.md`
  (8 familles d'écrans en % de la zone utile, états, clavier/souris, points
  « à confirmer »).
- **C9 — Socle UI Reborn + HUD du village intégrée** (branche `agent/hud-reborn`,
  commit `b99eb538`). Nouveau module `crates/reborn-app/src/ui_reborn.rs`
  (thème, helpers, HUD village en % de la zone utile, survol/appui/focus) ;
  `main.rs` et `scene_ui.rs` adaptés ; `./dev agent check` OK.
- **R15 — Harnais de captures du jeu original attribuée à Copilot** : le jeu
  original tourne dans Waydroid (fenêtre Hyprland `class:Waydroid`, 1168×730,
  bureau 3, config Lua Hyprland 0.56.2). Capture par `grim` après bascule de
  bureau via `hyprctl dispatch 'hl.dsp.focus({ workspace = "3" })'` (la
  syntaxe `workspace 3` échoue) puis retour au bureau d'origine ; entrées
  uinput accessibles (`evdev`, `/dev/uinput`). Limite : données de l'appli en
  uid 10148 mode 700 → pas d'injection de sauvegarde sans root/ADB ; profil
  « Yatomi » niveau 36 (Dino World et bateau pirate déjà débloqués).
- **R15 — Harnais de captures du jeu original intégrée** (branche
  `agent/captures-originales`, commit `60463874`). `tools/orig_capture.py`
  (info, shot, record, move, click, key, garde de fenêtre/bureau, `--dry-run`),
  tests `tools/test_infra_orig_capture.py`, doc `research/57-captures-originales.md`.
- **R16 attribuée à Copilot** (`agent/captures-animations`) : captures/films
  de référence des dialogues de quête, tutoriels de mini-jeux, Dino World/Buck,
  bateau pirate et nurserie via le harnais R15, hors dépôt.
- **R13 — Inventaire des libellés `.LANG` de l'UI Reborn intégrée** (branche
  `agent/libelles-ui-reborn`, commit `76dca743`). `tools/ui_reborn_labels.py`,
  tests `tools/test_infra_ui_labels.py`, rapport `docs/design/ui-reborn-libelles.md`.
- **C8 attribuée à FreePi** (`agent/references-originales`, non bloquante) :
  les références originales appariées deviennent possibles via la session
  Waydroid (captures `grim` sur le bureau 3, retour au bureau d'origine).
- **C10 attribuée à FreeBuff** (`agent/boutique-reborn`, base `ece431e`).
- **Session Waydroid de jeu (propriétaire, 26 déc. 2026)** : les agents
  peuvent s'en servir librement pour capturer et tester. L'APK est moddé
  (XP × 100 ; dépenser une ressource la fait gagner), la session Android est
  rootée avec GameGuardian au besoin. Seule règle maintenue : aucun contenu
  propriétaire (captures, sons, textes, saves) dans le dépôt. R15 mise à jour.
- **C9 lancée sur Copilot** (`agent/hud-reborn`, base `ec758c0`) ; **R13**
  (libellés `.LANG` UI Reborn, non bloquante) attribuée à FreePi et **R14**
  (spécification des écrans secondaires, non bloquante) à FreeBuff en
  attendant C10.
- **C8 arrêtée (FreePi, aucune modification)** : la session de jeu original
  était partagée avec Copilot (R16) ; le worktree `agent/references-originales`
  reste propre à sa base. `adb` est maintenant disponible
  (`192.168.240.112:5555`), Copilot termine R16 avec. C8 redevient
  `disponible` au board (non bloquante).
- **R17 — Audit des chaînes d'interface et de la couverture `.LANG` attribuée
  à FreePi** (`agent/audit-libelles-client`, sans accès jeu, sans Rust) :
  outil `tools/audit_ui_lang.py`, tests synthétiques, rapport
  `docs/design/ui-reborn-audit-langues.md`. Fiche
  `docs/progress/tasks/r17-audit-libelles-client.md`, prompt
  `docs/prompts/r17-audit-libelles-client.md`.
- **C10 commitée par FreeBuff** (`agent/boutique-reborn`, `9df665e`) : en
  attente du SHA de remise pour intégration.
- **C10 — Boutique, inventaire et collections UI Reborn intégrée** (branche
  `agent/boutique-reborn`, commit `9df665e`, intégrée en `70afcce`). Nouveau
  module `crates/reborn-app/src/ui_shop.rs` (onglets, grille, prix à milliers,
  badge de niveau, détail localisé, confirmation d'achat, onglet Inventaire
  avec quantités et Placer, icônes d'état pour les collections) ; `main.rs`
  et `scene_ui.rs` adaptés ; `./dev agent check` OK.
- **C11 — Nurserie et élevage UI Reborn attribuée à FreeBuff**
  (`agent/nurserie-reborn`, base `main` après C10, seul écrivain sur
  `main.rs`). Prompt `docs/prompts/c11-nurserie-reborn.md` mis à jour
  (référence à `ui_shop.rs`).
- **R16 — Captures de référence des animations et dialogues intégrée**
  (branche `agent/captures-animations`, commit `0834a53`, intégrée en
  `70a6ce1`). `research/59-captures-animations.md` documente les captures
  via adb ; `tools/orig_capture.py` et son test ajustés. `./dev agent check` OK.
- **C8 — Références originales appariées attribuée à Copilot**
  (`agent/references-originales`, base `70a6ce1`, hors `main.rs`, via `adb`).
  Fiche et prompt mis à jour : d'abord débloquer l'invite tutorielle bloquée
  (constat R16, `research/59-captures-animations.md`), puis produire les
  paires de références ; C8 reste non bloquante (PC-01).
- **C11 — Nurserie et élevage en UI Reborn intégrée** (branche
  `agent/nurserie-reborn`, commit `682d7b4`, intégrée en `5e2a5b1`). Nouveau
  module `crates/reborn-app/src/ui_nursery.rs` (grille des nids, états vide /
  en cours / verrouillé, panneau de famille) ; `main.rs` et `scene_ui.rs`
  adaptés ; `./dev agent check` OK.
- **C13 — Mini-jeux en UI Reborn attribuée à FreeBuff** (`agent/minijeux-reborn`,
  base `main` après C11, seul écrivain sur `main.rs`).
- **C8 — Références originales appariées intégrée** (branche
  `agent/references-originales`, commit `f8d1536`, intégrée en `a73c3ce`).
  `research/58-references-originales.md` : diagnostic adb (`motionevent
  DOWN/UP` débloque le tutoriel), paire village-tutoriel 1280×720 / 938×522 ;
  limite : profil niveau 1 observé, pas Yatomi niveau 36.
- **R17 — Audit des libellés d'interface du client intégrée** (branche
  `agent/audit-libelles-client`, commit `09fa49c`, intégrée en `28fa15c`).
  `tools/audit_ui_lang.py`, `tools/test_infra_audit_ui.py` (29 tests),
  `docs/design/ui-reborn-audit-langues.md` : 55 clés `.LANG`, 331 chaînes en
  dur, 16 clés à ajouter à l'inventaire R13.
- **R18 — Inventaire des libellés UI complété attribuée à FreePi**
  (`agent/libelles-ui-complets`, hors `main.rs`, docs/tools).
- **R19 — Captures originales appariées par adb attribuée à Copilot**
  (`agent/captures-adb-suite`, hors `main.rs`, via `adb` et `motionevent`).
- **C13 — Mini-jeux en UI Reborn intégrée** (branche `agent/minijeux-reborn`,
  commit `2e7a8b9`, intégrée en `17e1b01`). Nouveau module
  `crates/reborn-app/src/ui_minigames.rs` (menu, partie, pause, résultat,
  aucune valeur inventée) ; `main.rs` et `scene_ui.rs` adaptés ;
  `./dev agent check` OK (117 tests Python).
- **C14 — Quêtes, dialogues guidés et popups en UI Reborn attribuée à
  FreeBuff** (`agent/quetes-dialogues-reborn`, base `main` après C13, seul
  écrivain sur `main.rs`).
- **R19 — première session bloquée par adb** (Copilot, commit `83d810d` non
  intégré) : session Waydroid RUNNING mais conteneur FROZEN, `adb shell`
  expiré (124) puis appareil `offline`. Aucune capture. Prompt R19 mis à jour
  (reprise dans le même worktree après redémarrage Waydroid par l'utilisateur).
- **C14 — Quêtes, dialogues guidés et popups en UI Reborn intégrée** (FreeBuff,
  `18f2ae5`, intégrée en `8e59509`). Module `ui_quests.rs`, acceptation réelle
  de quête dans `reborn-core`, `main.rs` et `scene_ui.rs` adaptés.
- **R18 — Inventaire des libellés UI complété intégré** (FreePi, `02df2d9`,
  intégrée en `9091413`). Outils `tools/ui_reborn_labels.py` et tests ;
  `docs/design/ui-reborn-libelles.md` complété.
- **R19 — Captures adb, reprise intégrée** (Copilot, `f0c3824`, intégrée en
  `1d58a5e`). Documentaire seulement : `adb shell echo ok` a encore expiré
  (124), aucune capture. Tâche clôturée en l'état ; reprise possible si adb
  devient fiable (paire C8 conservée comme seule référence appariée).

## Orchestration — 27 décembre 2026 (vague C17/C15/Q4/R20)

- **C17 — Refonte visuelle complète de l'UI Reborn d'après les 28 captures**
  attribuée à **Codex** (`agent/refonte-ui-captures`, fiche
  `docs/progress/tasks/c17-refonte-ui-captures.md`, mega prompt
  `docs/prompts/c17-refonte-ui-captures.md`). Audit mesuré capture par
  capture, correction de tous les écrans (HUD, popups, quêtes/dialogues,
  boutique, inventaire/collections, nurserie, mini-jeux, VIP/IAP, chargement,
  carte si existante) avec captures locales avant/après hors dépôt en
  1280×720 et 938×522, rapport `docs/validation/rapport-c17.md`.
- **C15 — Tutoriel de première partie** attribuée à **Copilot**
  (`agent/tutoriel-reborn`, fiche et prompt mis à jour). Ghidra exclusif
  (`TutorialsTutorial_*`, `IceAgeFirstAction`), module autonome
  `ui_tutorial.rs`, câblage minimal additif dans `main.rs`, `reborn-formats`
  uniquement ; concurrence C17 respectée (pas de modification des modules UI
  ni de `reborn-core`).
- **C15 intégrée** (Copilot, `be22dca`, fusion `c89a1f6`) : module autonome
  `ui_tutorial.rs` (première étape village sourcée `TutorialsTutorial_1_*`,
  premier écran Kung Fu Scrat, premier popup Sid), câblage additif de 6 lignes
  dans `main.rs`, `research/55-tutoriel.md` et note de tâche. Limites :
  `/tmp/ghidra_proj` absent, ordre des 54 étapes et `IceAgeFirstAction` non
  établis, pas de persistance disque du tutoriel. Tests : 83 tests app OK,
  suite agent 118 tests OK.
- **C5 — Menu pause, options, langue, aide, crédits** attribuée à **Copilot**
  (`agent/menu-pause`) après C15. Module autonome `ui_pause.rs`, câblage
  minimal additif dans `main.rs`, `ui_reborn.rs`/`scene_ui.rs`/modules UI de
  C17 interdits ; tables `21_021`/`21_027`/`21_026`, pile de retour
  `FUN_0049e844`/`FUN_004bcc38`, checklist `docs/validation/08-menu-aide.md`.
- **Q4 intégrée** (FreeBuff, `0b1d7b6`, fusion `af2cfcc`) : suivi étendu des
  kinds de quête dans `reborn-core` (`quests.rs`/`simulation.rs`/`game.rs`),
  API déterministes et progression partielle dans `Checkpoint`, sans changer
  le format `IceAgeQuestStatuses` ni les kinds 2/9/19. 40+ kinds sourcés,
  12 et 45 non suivis, kind 44 en confiance faible. Documentation
  `research/61-suivi-taches-quetes.md` ; tests `reborn-core` 75 OK, suite
  agent 118 tests OK.
- **C6 — VIP, IAP, bonus quotidien et événements** attribuée à **FreeBuff**
  (`agent/vip-evenements`). Module autonome `ui_vip.rs`, câblage minimal
  additif dans `main.rs`, `reborn-core`/`reborn-formats` autorisés ;
  `ui_reborn.rs`/`scene_ui.rs`/modules UI C17 et `ui_pause.rs` interdits ;
  checklist `docs/validation/09-vip-iap-evenements.md`.
- **C17 intégrée** (Codex, `b367088`, fusion `99696e0`) : refonte visuelle de
  l'UI Reborn depuis les 28 captures. Kit `ui_reborn.rs` (palette, panneaux,
  cibles 44 px, croix), `scene_ui.rs`, HUD, boutique, nurserie, quêtes,
  mini-jeux, pages secondaires et écran de chargement. Rapport
  `docs/validation/rapport-c17.md` (28 références, écarts et limites) et note
  `docs/progress/refonte-ui-captures.md`. Tests app 88 OK, suite agent 118
  tests Python OK. Limites : vues/états inaccessibles sur profil niveau 1
  (nids occupés, stock, collections complètes, jeux déverrouillés), carte
  jouable absente (#28), popup bâtiment de jeu absente (#26), certains
  portraits/icônes schématiques, titre C15 déborde à 938×522.
- **R20 intégrée** (FreePi, `bb6c19a`, fusion `d805a21`) : matrice de contrôle
  visuel captures ↔ écrans UI Reborn. Outil `tools/ui_capture_matrix.py`,
  tests `tools/test_infra_capture_matrix.py` (24 tests), document
  `docs/design/ui-reborn-controle-captures.md` (matrice des 28 captures,
  checklists C17/V13, limites) et note de tâche. Aucun Rust modifié ; suite
  agent 142 tests Python OK.
- **C18 — HUD du village exact d'après captures adb du jeu original** attribuée
  à **Codex** (`agent/hud-original-adb`). Captures adb fraîches du vrai jeu
  (Waydroid/appareil), mesures documentées dans `research/62-hud-original-adb.md`,
  correction du HUD dans `ui_reborn.rs`, `main.rs`, `scene_ui.rs`, `textures.rs`,
  rapport `docs/validation/rapport-c18.md`, note de tâche. Waydroid était
  `STOPPED` et `adb devices` vide à la préparation : à démarrer avant lancement,
  sinon documenter le blocage sans inventer.
- **R21 — Outil de mesure du HUD à partir des captures originales** attribuée
  à **FreePi** (`agent/mesure-hud`). Docs/tools uniquement :
  `tools/ui_hud_measure.py`, tests synthétiques, mesures #1/#5/#21 dans
  `docs/design/ui-reborn-hud-mesures.md`, en support de C18.
- **C18 arrêtée** par le propriétaire après constat de l'absence d'adb. Note
  conservée dans `agent/hud-original-adb` (`5d3e3f2`) ; aucun code client
  modifié.
- **C19 — Décodage Ghidra des fonctions du HUD original** attribuée à **Codex**
  (`agent/decodage-hud`). Ghidra exclusif sur copie privée modifiable
  (`~/tmp/ghidra_proj_c19`), recréation des fonctions du bloc UI fusionné
  (`0x55e820..0x5de9fc` Ghidra), extraction des constantes du HUD dans
  `research/63-hud-code.md` (adresses, provenance, confiance), scripts
  `tools/ghidra/**` si nécessaire, note `docs/progress/decodage-hud.md`.
  Aucun fichier `crates/**` modifié ; implémentation dans une tâche séparée.
- **C6 intégrée** (FreeBuff, `41e39db`, fusion `634ec4a`) : écran VIP/IAP/
  quotidien/événements (`ui_vip.rs`), moteur `reborn-core::vip`, codec
  `IceAgeDailyBonus` (`reborn-formats::daily_bonus`), câblage additif
  `main.rs`, docs `research/54-vip-evenements.md` et checklist 09. Conflit
  unique dans `main.rs` résolu en conservant C17 (`panel_shown`, `Nursery`,
  `quest_flow`) et en excluant `Vip`/`Events` du dessin `controls`. Correction
  du test R20 `screenshots/` ignoré dans le dépôt (`82c044b`). Suite locale
  verte : 94 tests app, 142 tests Python ; rendu C6 non vérifié à l'écran.
- **C19 intégrée** (Codex, `fefc81d`, fusion `25a1293`) : décodage Ghidra
  statique du HUD du village. 16 tranches du bloc UI fusionné décompilées et
  8 callbacks indirects recréés (`tools/ghidra/HudFlow.java`), spécification
  `research/63-hud-code.md`, note `docs/progress/decodage-hud.md`. Panneau 0
  documenté (indices de textes 9, 10, 16, 56, 58, 82, 84, 86, 90, 98, 100,
  boutons d'action, transitions, marges, callbacks, modèle d'entrée) ; aucun
  code client modifié. Limites :   rects absolus, zoom/plein écran, infobulle,
  focus et XP de pied de barre restent à confirmer par exécution/captures.
- **C20 — Intégration du HUD décodé C19 dans le client** attribuée à **Codex**
  (`agent/integration-hud`, prompt `docs/prompts/c20-integration-hud.md`, fiche
  `docs/progress/tasks/c20-integration-hud.md`, base `79e9ae5`). Objectif
  visible : ombre des textes, nom tronqué à 7 unités, XP découpé et pourcentage,
  GOALS/STUFF, cinq actions avec clés `.LANG` C19 et zones cliquables élargies.
  Les positions non confirmées (zoom, plein écran, avatar, soldes, pied XP)
  restent inchangées.
- **C20 intégrée** (Codex, `c7a99eb`, fusion `5a6abc9`) : HUD du village
  aligné sur C19 (`ui_reborn.rs`, `scene_ui.rs`) : ombre noire (+1,+1) à 1/3,
  nom tronqué à 7 unités + `...`, barre XP découpée et pourcentage masqué aux
  niveaux 1 et 2 à 0 %, GOALS/STUFF localisés, cinq actions avec les clés
  `MessageHUD_Tools_*` décodées et zones cliquables élargies (±2 px, +10 px
  en X). Social non implémenté (C12) : le bouton ouvre Succès ; Menu ouvre
  Options. Vérifié par Codex sur Xvnc avec captures locales
  (`/home/yatomi/tmp/c20/`), 100 tests app et 142 tests Python verts.
- **R21 arrêtée** : FreePi a épuisé sa fenêtre de contexte avant de produire
  un fichier (`agent/mesure-hud` reste propre sur la base `79fddb9`).
- **Q4 — Suivi étendu des types de tâches de quête dans le moteur** attribuée
  à **FreeBuff** (`agent/suivi-taches-quetes`, fiche et prompt). Uniquement
  `reborn-core` (`quests.rs`, `simulation.rs`, `game.rs`), kinds sourcés de
  `research/12`/`23`, sans Ghidra, sans UI ni `reborn-formats`.
- **R20 — Matrice de contrôle visuel captures ↔ écrans UI Reborn** attribuée à
  **FreePi** (`agent/controle-captures-ui`, fiche et prompt). Outil
  `tools/ui_capture_matrix.py` + tests + `docs/design/ui-reborn-controle-captures.md`,
  sans Rust, sans lancement du jeu.
- Décision de concurrence : Codex C17 est l'écrivain principal de `main.rs` et
  des modules UI ; Copilot C15 se limite à un câblage minimal additif dans
  `main.rs`. Les intégrations seront relues par l'orchestrateur.

## Orchestration — 27 décembre 2026 (bascule 1:1 UI d'abord, C21/C22)

- **Nouvelle direction (propriétaire)** : passer à une vraie copie 1:1 en
  décodant les fonctions avec Ghidra et en les réimplémentant en Rust. La
  direction UI Reborn n'est plus la source de vérité ; elle reste une base
  temporaire. Priorité : HUD et interface.
- **Méthode** : FreePi est l'opérateur Ghidra UI, tâches bornées sans Rust.
  FreeBuff implémente l'UI et intègre. Les dossiers Ghidra bruts restent hors
  dépôt (`~/iav-reverse/`) ; seuls nos scripts, nos synthèses `research/` et
  le code Rust entrent dans Git. Cibler d'abord les fonctions UI (panneaux,
  dessin, textes/clips, boutons, callbacks, hitboxes, transitions), pas les
  58 000 fonctions. Le propriétaire fait les tests 1:1 lui-même.
- **C21 — Cartographie Ghidra des panneaux UI** attribuée à **FreePi**
  (`agent/cartographie-ui`, prompt `docs/prompts/c21-cartographie-ui.md`, fiche
  `docs/progress/tasks/c21-cartographie-ui.md`) : carte des 116 panneaux,
  branches, rôles, clés `.LANG`, callbacks et inconnues ; `research/64-ui-panneaux.md`.
  Ghidra exclusif, aucune modification Rust.
- **C22 — Socle UI 1:1 et références locales** attribuée à **FreeBuff**
  (`agent/socle-ui`, prompt `docs/prompts/c22-socle-ui.md`, fiche
  `docs/progress/tasks/c22-socle-ui.md`) : inventaire des écrans/modules,
  extraction du HUD C20 vers `ui_hud.rs`, conventions de modules par panneau,
  captures locales hors dépôt ; aucun changement visuel, pas de Ghidra.
- **ROADMAP.md** mise à jour : stratégie 1:1 par fonctions décodées, ordre des
  panneaux, validation manuelle par le propriétaire. C20 reste intégrée
  (`c7a99eb`, fusion `5a6abc9`, suivi `500f862`).
- **File d'attente préparée** : **C23** (FreePi, Ghidra exclusif) produira
  le dossier complet du premier panneau non-HUD de la carte C21
  (`research/66-panneau-ui.md`), puis **C24** (FreeBuff) l'implémentera en
  Rust dans un module dédié. Prompts et fiches déjà sur `main` :
  `docs/prompts/c23-dossier-panneau-ui.md`,
  `docs/prompts/c24-panneau-ui-1.md` (et fiches associées). Dès qu'un agent
  rend un SHA : intégrer, mettre à jour le suivi, lancer la tâche suivante ;
  l'autre agent continue sans temps mort. FreePi peut enchaîner les dossiers
  Ghidra pendant que FreeBuff implémente ; FreeBuff ne lance jamais Ghidra
  pendant C21/C23.
- **C22 intégrée** (FreeBuff, `09bd040`, fusion `bf70180`) : HUD extrait dans
  `crates/reborn-app/src/ui_hud.rs` (7 tests HUD déplacés, aucun changement
  visuel), inventaire et conventions dans `research/65-ui-socle.md`, note
  `docs/progress/socle-ui.md`, captures locales `/home/yatomi/tmp/c22/`.
  100 tests app et 142 tests Python verts.
- **C25 — Modules dédiés pour les panneaux inline** attribuée à **FreeBuff**
  (`agent/panneaux-inline-ui`, prompt
  `docs/prompts/c25-modules-panneaux-inline.md`, fiche
  `docs/progress/tasks/c25-modules-panneaux-inline.md`) en attendant C23 :
  extraire `draw_achievements_panel`, `draw_unlocks_panel` et
  `draw_completion` (et `Completion`) dans `ui_achievements.rs`,
  `ui_unlocks.rs`, `ui_completion.rs`, sans changement visuel et sans Ghidra.
  File inchangée : C21 → C23 (FreePi) ; C23 → C24 (FreeBuff). Premier SHA
  rendu → intégration, suivi, tâche suivante.
- **C21 intégrée** (FreePi, `b8748be`, fusion `6024b9c`) : carte Ghidra des
  116 panneaux UI (`research/64-ui-panneaux.md`), scripts
  `tools/ghidra/UiPanelMap.java`, `UiPanelFind.java`, `UiSlice.java`, note
  `docs/progress/cartographie-ui.md`. Ouvrier `497640`, fermeur `4bcc38`,
  callbacks HUD confirmés : 13 Shop, 30 Collection, 19 Breeding, 12 Menu.
  Priorité retenue pour la suite : P=12 Menu/pause, puis P=13 Boutique,
  P=30 Collections, P=19 Élevage.
- **C23 attribuée à FreePi** (`agent/dossier-panneau-ui`, Ghidra exclusif,
  prompt `docs/prompts/c23-dossier-panneau-ui.md`) : dossier complet de
  **P=12 Menu/pause** dans `research/66-panneau-ui.md`, note
  `docs/progress/dossier-panneau-ui.md`, sorties brutes hors dépôt
  (`/home/yatomi/tmp/c23/`). C24 (FreeBuff) suivra dès intégration de C23 ;
  C25 (FreeBuff, modules inline) reste en cours en parallèle.
- **C25 intégrée** (FreeBuff, `8990f57`, fusion `8127403`) : panneaux inline
  extraits dans `ui_achievements.rs`, `ui_unlocks.rs`, `ui_completion.rs`
  (104 tests app verts, aucun changement visuel), note
  `docs/progress/panneaux-inline-ui.md`, captures locales
  `/home/yatomi/tmp/c25/`.
- **C26 intégrée** (FreeBuff, `628d0f1`, fusion `0df2704`) : inventaire de
  l'existant menu/pause/options/aide, présence des clés `.LANG` du cache
  (noms seulement), revue en lecture seule du WIP C5 `agent/menu-pause`,
  recommandation du module `ui_menu.rs` pour C24, dans
  `research/67-p12-preparation.md` et `docs/progress/preparation-p12.md`.
  Aucun code Rust modifié ; `./dev agent check` vert (tests app verts, 142
  tests Python).
- **C29 intégrée** (FreeBuff, `33ed4d5`, fusion `cd3ba18`) : mesures pixel
  exactes du HUD original sur les captures locales (#1/#3/#5/#21/#26) dans
  `research/69-hud-mesures-captures.md` et
  `docs/progress/mesures-hud-captures.md` : boîtes, coordonnées normalisées
  et logiques, écarts avec `HudLayout`/`ui_hud.rs`. Aucun code Rust touché.
- **C24 intégrée** (FreeBuff, `5bf58e3`, fusion `e3964e1`) : panneau P=12
  Menu/pause implémenté dans le nouveau module `crates/reborn-app/src/ui_menu.rs`
  (layout, 11 libellés, 14 callbacks, visibilités, états, clavier), câblage
  minimal dans `main.rs`/`scene_ui.rs`, note `docs/progress/panneau-ui-1.md`.
  Limites : disposition de repli (fiches réelles `UI+1190[12]`/`UI+11b0[12]`
  dans le cache local), 3 clés `.LANG` absentes masquées, cibles P=15/16/17
  routées vers Options/Aide, fondu provisoire. Release reconstruite
  (`target/release/reborn-app`, 10:46). Changement visible.
- **C30 attribuée à FreeBuff** (`agent/p12-controle`, sans Ghidra, prompt
  `docs/prompts/c30-p12-controle.md`) en attendant C27 : contrôle à l'écran du
  panneau P=12 (captures hors dépôt), correctifs ciblés `ui_menu.rs`, tests,
  notes `docs/progress/p12-controle.md` et `research/70-p12-controle.md`.
- **C23 intégrée** (FreePi, `cd8f706`, fusion `506a5c7`) : dossier Ghidra
  complet du panneau P=12 Menu/pause dans `research/66-panneau-ui.md`
  (formules de position, tables d'entrées, 11 libellés + 26 debug, 14
  boutons liés et cibles P=15/16/17/25/34/41, fondu, hitboxes), scripts
  `tools/ghidra/Asm.java`, `tools/ghidra/UiTable.java`, note
  `docs/progress/dossier-panneau-ui.md`. Limite : validation statique, les
  rectangles absolus vivent dans les données de panneau du cache local.
  Aucun fichier Rust touché ; `check.sh` vert.
- **Priorité HUD (propriétaire)** : le HUD actuel n'est pas conforme au jeu
  original. **C27 — HUD du village 1:1 : dossier Ghidra complet (P=0)** est
  attribuée à **FreePi** (`agent/hud-1to1`, Ghidra exclusif, prompt
  `docs/prompts/c27-hud-1to1.md`, fiche `docs/progress/tasks/c27-hud-1to1.md`) :
  compléter C19 (`research/63-hud-code.md`) par `research/68-hud-1to1.md`
  (fiches chargées après `5e0850`, boîtes absolues 938×522/1280×720,
  sprites/frames du cache, barre haute, XP, tiroirs, colonne d'actions,
  états/hitboxes/callbacks, liste des écarts par rapport à `ui_hud.rs`).
  **C23 est suspendue** (scripts non suivis conservés dans son worktree).
- **C28 — Intégrer le HUD du village 1:1 décodé** est prête pour **FreeBuff**
  (`agent/integration-hud-1to1`, sans Ghidra, prompt
  `docs/prompts/c28-integration-hud-1to1.md`) : implémenter `research/68-hud-1to1.md`
  dans `ui_hud.rs`/`scene_ui.rs`/`main.rs` minimal, tests et captures hors
  dépôt. En attendant C27, FreeBuff exécute C29 (mesures HUD sur captures).
  Après C27 : C28 (FreeBuff, HUD 1:1), puis C24 (FreeBuff, P=12, module
  `ui_menu.rs` recommandé par C26).
- **C30 intégrée** (FreeBuff, `949e295`, fusion `fbc0046`) : contrôle à
  l'écran du panneau P=12 Menu/pause (captures locales hors dépôt
  `/home/yatomi/tmp/c30/` en 938×522 et 1280×720), comparaison fiche par
  fiche avec `research/66-panneau-ui.md`, aucun défaut supplémentaire,
  test ciblé `localized_labels_never_expose_raw_keys_or_markers` ajouté
  dans `ui_menu.rs`, notes `docs/progress/p12-controle.md` et
  `research/70-p12-controle.md`. Limites : disposition de repli conservée
  (rectangles absolus `UI+1190[12]` non décodés), sprites/polices d'origine
  non appariés.
- **C27 intégrée** (FreePi, `b32a8b5`, fusion `738c28b`) : dossier Ghidra
  complet du HUD `P=0` dans `research/68-hud-1to1.md` + note
  `docs/progress/hud-1to1.md` : fiches P=0 extraites du cache local (bloc
  LZMA, 137 fiches, format 13 champs), repère logique hauteur 640, sprite
  `24_004`, ordre des 5 actions (Shop, Breeding, Collection, Social, Menu),
  écarts détaillés client ↔ original (§11). Aucun fichier Rust touché ;
  `./dev agent check` vert.
- **C28 attribuée à FreeBuff** (`agent/integration-hud-1to1`, sans Ghidra,
  prompt `docs/prompts/c28-integration-hud-1to1.md`) : intégrer le HUD 1:1
  décodé (C27) dans `ui_hud.rs`, `scene_ui.rs`, `main.rs` minimal, tests et
  captures hors dépôt.
- **C31 attribuée à FreePi** (`agent/dossier-p13`, Ghidra exclusif, prompt
  `docs/prompts/c31-dossier-p13.md`) : dossier Ghidra complet du panneau
  **P=13 Boutique** dans `research/71-panneau-p13.md` (panneau suivant de la
  file C21 §5), en parallèle de C28.
- **C32 attribuée à agy** (`agent/preparation-p13`, sans Ghidra, sans Rust,
  prompt `docs/prompts/c32-preparation-p13.md`) : préparation de
  l'implémentation de **P=13 Boutique** (inventaire `ui_shop.rs`, tables
  `21_002`, clés `.LANG` par noms, sprites du cache, écarts, recommandation
  de module) dans `research/72-p13-preparation.md` et
  `docs/progress/preparation-p13.md`, en parallèle de C28 et C31.
- **C32 en attente** : agy n'avait pas de tokens pour la lancer ; la fiche,
  le prompt et le worktree `agent/preparation-p13` (propre, base `496277f`)
  restent prêts. C32 redevient disponible pour tout autre agent CLI
  (FreeBuff après C28, Copilot, Codex…) sans conflit avec C31.
- **C32 réattribuée à une 2ᵉ session FreePi** (sans Ghidra, sans Rust) sur
  le worktree déjà prêt `agent/preparation-p13` ; C31 garde l'exclusivité
  Ghidra, C28 garde `ui_hud.rs`/`main.rs`.
- **C31 intégrée** (FreePi, `5b444b8`, fusion `51f7d6d`) : dossier Ghidra
  complet du panneau **P=13 Boutique** dans `research/71-panneau-p13.md` +
  note `docs/progress/dossier-p13.md` ; `./dev agent check` vert, aucun
  fichier Rust touché.
- **C33 attribuée à FreePi** (`agent/dossier-p30`, Ghidra exclusif, prompt
  `docs/prompts/c33-dossier-p30.md`) : dossier Ghidra du panneau **P=30
  Collections** dans `research/73-panneau-p30.md` (priorité 4 de C21 §5,
  sous-table `165eb84` à résoudre), note `docs/progress/dossier-p30.md`.
- **C32 intégrée** (FreePi-2, `f571414`, fusion `3ca2054`) : préparation
  documentaire de **P=13 Boutique** dans `research/72-p13-preparation.md` et
  `docs/progress/preparation-p13.md` (existant `ui_shop.rs`, tables `21_002`,
  noms de clés `.LANG`, sprites du cache, écarts, plan par lots) ; aucun
  fichier Rust touché, `./dev agent check` vert.
- **C34 attribuée à FreePi-2** (`agent/preparation-p30`, sans Ghidra, sans
  Rust, prompt `docs/prompts/c34-preparation-p30.md`) : préparation de
  l'implémentation de **P=30 Collections** (inventaire des écrans collections
  existants, tables du cache, clés `.LANG` par noms, écarts, recommandation)
  dans `research/74-p30-preparation.md` et `docs/progress/preparation-p30.md`,
  en parallèle de C28 (FreeBuff) et C33 (FreePi, Ghidra).
- **C34 non lancée** (décision propriétaire) : FreePi-2 ne la reçoit pas
  maintenant ; fiche, prompt et worktree `agent/preparation-p30` restent
  prêts. On attend la remise de C28 (FreeBuff) et C33 (FreePi 1) avant de
  répartir la suite.
- **C33 intégrée** (FreePi, `c5d88fa`, fusion `2afd964` après correction
  intégrateur du lien interne `71-panneau-p13.md`, commit `bc05b64`) :
  dossier Ghidra complet du panneau **P=30 Collections** dans
  `research/73-panneau-p30.md` (558 lignes) + note
  `docs/progress/dossier-p30.md`, nouveaux scripts
  `tools/ghidra/UiArmDecomp.java` et `UiArmFlow.java` ; `./dev agent check`
  vert.
- **C28 intégrée** (FreeBuff, `b94f4ea`, fusion `40f9c87`) : HUD village 1:1
  décodé (P=0) dans `ui_hud.rs` (repère logique `s = H/640`, `Δ` ancrage
  droit, sprite `24_004`/`hud_frame`, barre haute, XP avec clips, GOALS/STUFF,
  colonne d'actions Shop/Breeding/Collection/Social/Menu, états, hitboxes
  décodées, fondus, tiroirs) + câblage minimal `main.rs`/`scene_ui.rs` +
  accès frames BSPRITE dans `textures.rs` ; 117 tests app, `./dev agent
  check` vert, captures hors dépôt `/home/yatomi/tmp/c28/shots/`.

### 27 décembre 2026 — Maintenance du workflow

- Retrait contrôlé de 109 worktrees propres intégrés à main. Branches conservées, données locales archivées hors dépôt. Onze worktrees occupés et deux non fusionnés préservés.
- CI Linux manuelle reliée au workflow Android. APK ARM64 validé statiquement, sans appareil connecté. Guides et tableau de bord synchronisés. C34 disponible sur une nouvelle branche à créer lors de son attribution.
- [Note de transmission](docs/progress/maintenance-workflow.md) et limites de l’audit des dépendances.
- Orchestration — comparaison des tâches actives avec cache en mémoire. L’option `--all` conserve le rapport historique. `./dev doctor` contrôle les prérequis séparément. Suite locale réussie avec 317 tests Rust, 2 ignorés et 143 tests Python.

### 27 décembre 2026 — Clôture de C5

Retrait du worktree et de la branche locale `agent/menu-pause` à la demande
du propriétaire. Les deux commits de travail ne sont pas intégrés.
Le contrôle `./dev agent conflicts` passe de un à zéro chemin partagé.
Le code de main et la branche C18 sont inchangés.

### 27 décembre 2026 — Clôture des worktrees secondaires

Après contrôle de leur état Git, les douze worktrees secondaires ont été
retirés. Les répertoires utilisés par des processus et les données locales
utiles ont été déplacés hors dépôt. Les branches ont été conservées.
Seule `agent/hud-original-adb` reste non fusionnée. Son commit `5d3e3f2`
documente le blocage de la validation 1:1 du HUD faute de cible ADB.
Il ne contient ni changement du client ni capture. Le contrôle de
coordination ne signale plus de chemin partagé.

### 27 décembre 2026 — Plan de travail UI

- [47 fiches autonomes C34 à C80](docs/progress/tasks/ui/README.md), dont C34 déjà ouverte, et consigne de coordination. Les 116 identifiants C21 et les 28 captures de l’inventaire ont chacun une affectation. Les variantes incertaines, chemins sans identifiant et services simulés restent à vérifier.
- C34, C35 et C36 disponibles. Les tâches ne sont pas exécutées par cette mise à jour. La conformité visuelle et fonctionnelle reste à établir par état et plateforme.

### 27 décembre 2026 — Première vague UI C34–C36

- Base commune `f30df8cd789a6c2cac31f99da3fdc7a97e766981` (main propre, `./dev agent conflicts` : 0 chemin partagé, `./dev doctor` OK). Prérequis vérifiés par ascendance Git : C21 `6024b9c`, C22 `bf70180`, C28 `40f9c87`, C29 `cd3ba18`, C30 `fbc0046`, C33 `2afd964`.
- Worktrees créés : `agent/c34-collections` (C34, rapports seulement), `agent/ui-c35` (C35, rapports seulement), `agent/ui-c36` (C36, `crates/reborn-app/src/ui_reborn.rs`). Modèles responsables à confirmer par le propriétaire.
- Aucune écriture concurrente : C34 et C35 n’écrivent que leurs rapports, C36 est seul écrivain Rust de la vague. Critère de remise inchangé : `./dev agent check` puis `./dev agent finish`, SHA complet transmis à l’orchestrateur.
- **C35 — Références et scénarios reproductibles intégrée** (FreePi, `4f6104a`, fusion `6557781`) : `docs/progress/ui-c35.md` uniquement. Outils contrôlés sur 8 cas synthétiques (référence absente, décalage 1 px, changement de résolution, identité, matrice 28/28 et 27/28) ; 37 tests Python ciblés et `./dev agent check` verts (117 tests app, 143 tests infra). Matrice : 9 couverts, 12 partiels, 7 non couverts, 11 écrans hors captures. Écart M8 ouvert : `docs/validation/README.md` §2.2 décrit la commande `compare_captures.py --scenario` au lieu du manifeste `playthrough_scenarios.py` (gravité moyenne, à traiter en fiche fille). Limites : aucune paire originale/client native 1280×720 ou 938×522 ; états interactifs non vérifiés ; la matrice ne prouve pas la concordance 1:1.
- **C72 attribuée à FreePi** (`agent/ui-c72`, base `6557781`) : panneaux de rôle incertain (audit, rapport seul), après intégration de C35.
- **C34 — Préparation des collections intégrée** (FreeBuff, `70846e2`, fusion `6253eec`) : `research/74-p30-preparation.md` (682 lignes) et `docs/progress/preparation-p30.md` ; aucun code. Constat majeur : P=30 est le contenu nurserie/éclosion, la galerie `21_012` est portée par P=13 ; mapping HUD à trancher à l'écran. Interfaces proposées (`reborn-formats::panel`, `CollectionLog::reward_status/progress`, `ui_p30`) ; limites : états `643ad8`, badges, polices et durée de fondu inconnus.
- **C36 — Navigation, pile de fenêtres et saisie intégrée** (FreePi-2, `91569ad`, fusion `0eacb49`) : `ui_reborn.rs` (+979 lignes, 11 tests) — modèle pur `Navigation`/`Window`/`Detail`/`Back`/`PointerEvent`/`ScreenMap`, priorité modale `Popup > Quest > Arcade > Panel > Menu > village`, capture du pointeur, seuil de glissement 10 px (confiance basse), multitouch ignoré (confiance basse). Limite : **non branché dans `main.rs`** (parcours réel inchangé, lot d'intégration à prévoir).
- **C72 — Panneaux de rôle incertain intégrée** (FreePi-1, `7c19198`, fusion `0ae416d`) : `docs/progress/ui-c72.md` + 6 fiches filles `docs/progress/tasks/ui/suites/C72-01..06.md` (P=11 level-up, P=29 boutique en ligne, P=35 notifications push, P=36 popup IAP, P=80 Open Graph, P=111 avatar). Corrige `research/64-ui-panneaux.md` (table P=29 `1659f0c`, compteurs de bras) sans modifier `research/` ; Waydroid/adb indisponible, aucune capture.
- **Vague 2 attribuée** (base `0ae416d`) : **C37** à FreeBuff (`agent/ui-c37`, `ui_reborn.rs` + `textures.rs`), **C73** à FreePi-1 (`agent/ui-c73`, rapport seul), **C74** à FreePi-2 (`agent/ui-c74`, rapport seul). Fichiers disjoints, aucun conflit.
- **C73 — Rendus délégués et alias intégrée** (FreePi-1, `0604cb6`, fusion `638f221`) : `docs/progress/ui-c73.md` uniquement (259 lignes). Groupes relus : P=92/106/107 = trois routes distinctes (paramètre, pas alias) ; P=93 route Community Event, P=94/95 indirection virtuelle non résolue ; P=100/101 paramètre distinct ; P=96 rendu délégué unique ; P=102 et P=110 multi-variantes. Aucune fiche fille ; ambiguïtés décrites avec scénario de départage. Limites : aucune capture (Waydroid/adb indisponible), états interactifs non vérifiés.
- **C72-01 attribuée à FreePi-1** (`agent/ui-c72-01`, base `638f221`) : module `crates/reborn-app/src/ui_levelup.rs` + `docs/progress/ui-c72-01.md`, sans écriture `main.rs` (branchement orchestrateur).
- **C74 — Identifiants sans dessin propre intégrée** (FreePi-2, `054cc64`, fusion `defa7e1`) : `docs/progress/ui-c74.md` (257 lignes) + fiche fille `docs/progress/tasks/ui/suites/C74-01.md`. 21 identifiants confirmés sans bras de dessin dans la table `0x1659640`, mais deux tables (préparation `0x165acb4`, ouvreur `497640`) montrent des corps réels pour 15, 16, 31, 50, 54, 87 et des ouvertures réelles pour 31, 50, 54 ; le rendu peut passer par les bras génériques de fiches. Aucune capture (Waydroid/adb indisponible) ; C74-01 propose la vérification dynamique. Limite : fermeur de P=54 à confirmer ; correction documentaire de `research/64-ui-panneaux.md` à reprendre.
- **C72-02 attribuée à FreePi-2** (`agent/ui-c72-02`, base `defa7e1`) : module `crates/reborn-app/src/ui_online_store.rs` + `docs/progress/ui-c72-02.md`, sans écriture `main.rs`, service de paiement simulé seulement.
- **C37 — Composants, images et typographie intégrée** (FreeBuff, `f41e221`, fusion `5077a16`) : `ui_reborn.rs` (MIN_LABEL_SCALE 0.55, label_scale, fit_label, wrap_label, replace_missing_glyphs, Clip/ClipStack, surface_metrics) et `textures.rs` (contained_rect, part_transform/pivots miroirs, tint_color) ; 10 tests neufs, 139 tests app OK, build/smoke/agent check verts. Limites : rendu non visualisé (pas de cache dans le worktree), fonctions non branchées dans `main.rs`/`ui_hud.rs` (lot d'intégration orchestrateur).
- **Vague de panneaux ouverte** : C38 attribuée à FreeBuff (`agent/ui-c38`, base `5077a16`) ; C39, C40, C42, C43, C45, C46, C53, C56, C59, C61, C62, C70 disponibles (un seul écrivain par module ; C37 a levé le verrou).
- **C38 — HUD du village et raccourcis intégrée** (FreeBuff, `3ee3198`, fusion `6980cef`) : `ui_hud.rs` (+479/−74, 16 tests). Hauteurs logiques décodées (768/720/640), plancher typographique `MIN_LABEL_SCALE=0.55` via C37 + troncature, XP NaN/∞ borné, `HudState::toggle_goals/toggle_tools/close_drawers`, priorité des actions alignée sur le rendu décodé. Limites : `main.rs` non touché (bascule tiroirs et fermeture au changement de monde à brancher), rendu non visualisé, plancher 0,55 de confiance basse, deux biomes non vérifiés.
- **C72-01 — Panneau de montée de niveau P=11 intégrée** (FreePi-1, `6731eda`, fusion `67fa256`) : `ui_levelup.rs` (1379 l., 14 tests `rustc --test`, parseur validé sur 74 fiches réelles) + `docs/progress/ui-c72-01.md`. Limites : module non déclaré dans `main.rs`, parcours réel de level-up non démontré, géométrie 1:1 non vérifiée, partage simulé.
- **C72-02 — Boutique en ligne P=29 intégrée** (FreePi-2, `45c34e3`, fusion `f833b25`) : `ui_online_store.rs` (1727 l., 17 tests `rustc --test`, grille 12 cellules 4×3) + `docs/progress/ui-c72-02.md`. Limites : module non déclaré dans `main.rs`, prix/libellés injectés par le cache, sémantique mode 0/1 de confiance moyenne, aucun paiement/réseau.
- **Vague 3 attribuée** (base `f833b25`) : **C39** à FreeBuff (`agent/ui-c39`), **C43** à FreePi-1 (`agent/ui-c43`), **C40** à FreePi-2 (`agent/ui-c40`). C48 disponible ; lots d'intégration `main.rs` (C36/C37/C38/C72-01/C72-02) à planifier par l'orchestrateur.
- **C43 — Collections et progression intégrée** (FreePi-1, `60746ee`, fusion `2440222`) : `ui_completion.rs` (+673/−34, 8 tests). Modèle pur `CollectionsState`, `collection_row/rows`, `RewardStatus`, onglets à sélection conservée, replis localisés génériques, popup robuste (récompense conditionnée au cœur, famille inconnue lisible). Limites : branchement `main.rs`/`ui_shop.rs` à faire ; `RewardStatus::Granted` non persistant après `take_rewards` (limite cœur) ; cache `21_012` absent non traité ; aucune validation visuelle 1:1. **C44** attribuée à FreePi-1 (`agent/ui-c44`, base `2440222`).
- **C40 — Boutique et navigation du catalogue intégrée** (FreePi-2, `dbb54ad`, fusion `fde2cb8`) : `ui_shop.rs` (+474/−69, 12 tests). Motifs d'indisponibilité localisés, bouton désactivé corrigé, pagination bornée, chevrons sans zone de touche, liste vide localisée, catégorie ≠ palier. **Écart 1:1 majeur ouvert** : C31 décrit P=13 avec 2 onglets et grille 2×6 horizontale alors que le module garde 9 onglets 3×2 (nécessite lecteur de fiches `reborn-formats` + `main.rs`) ; onglets 2/5 vides ; molette pendant modale ; 2 devises au lieu de 3 ; ligne debug F2. **C41** attribuée à FreePi-2 (`agent/ui-c41`, base `fde2cb8`), même module `ui_shop.rs`.
- **C39 — Pause et reprise intégrée** (FreeBuff, `bb2d43a`, fusion `9ce7ae5`) : `ui_menu.rs`/`menu.rs` (+452/−67, 6 tests). `MenuOutcome` sépare fermeture, retour, sous-page, indisponible et sortie client ; verrou de transition (fondu 220 ms), focus perdu, entrée village bloquée derrière un panneau, retour à la ligne de l'aide via C37. Limites : branchements `main.rs` à faire (`ExitRequest`, `focus_lost`, verrou de transition), aucune capture 1:1, durée de fondu de confiance basse. C57/C58 passent disponibles. **C46** attribuée à FreeBuff (`agent/ui-c46`, base `9ce7ae5`).
- **Lot Codex C48+C50+C52 attribué** (`agent/ui-c48-c50-c52`, base `8e0cd6a`) : fiches entités/habitats/améliorations, collecte/indicateurs et projets/bâtiments sur `scene_ui.rs`, en séquence sur une branche, changement visuel direct. Aucun conflit avec C41/C44/C46.
- **C44 — Complétion et réception des récompenses intégrée** (FreePi-1, `4a696f9`, fusion `0691818`) : `ui_completion.rs` (+392/−1, 15 tests). `CompletionQueue` : file de fenêtres, ordre du cœur, récompenses cumulées + plafond, acquittement, reprise sans rejeu, notification distincte de l'attribution, partage sur la tête sans consommation. Limites : `main.rs` utilise encore `VecDeque<Completion>` (branchement décrit dans la note), persistance « déjà vue » absente du cœur, capture 1:1 non vérifiée. **C53** attribuée à FreePi-1 (`agent/ui-c53`, base `0691818`) : journal des quêtes et guidage.
- **C41 — Confirmation et achat en monnaie virtuelle intégrée** (FreePi-2, `d20fe03`, fusion `74437f9`) : `ui_shop.rs` (+799/−15, 21 tests). `PurchaseSummary` (coût/solde/devise/capacité/motif), `PurchaseState` en deux temps avec revalidation prix/devise, annulation, double appui unique, échec d'écriture sans débit, capacité via `Grid::first_free`. Limites : `main.rs` utilise encore `PurchaseConfirm` local, rendu non visualisé, libellé de capacité de confiance moyenne, écarts C40 ouverts. **C42** attribuée à FreePi-2 (`agent/ui-c42`, base `74437f9`) ; **C51** disponible (scene_ui.rs occupé par le lot Codex).
- **Lot Codex C48+C50+C52 intégré** (`cfb08c4`, fusion `ad403b4`) : `scene_ui.rs` (+613) + `ui-c48.md`, `ui-c50.md`, `ui-c52.md`. Modèle `world::Target` (fiche contextuelle, sélection, visibilité, caméra), bulles de collecte triées et geste annulé au mouvement, projets liés aux tables `21_001/002/016`. Limites : intégration `main.rs` requise (boucle village, bulles, fiche) ; P=10/47/85/86/109 et contributions de projet non tranchés/bloqués ; aucun rendu comparé.
- **Lot Codex `agent/ui-lot-menus-vip` attribué** (base `ad403b4`) : C45 (succès/niveaux/déblocages), C57 (paramètres/langues), C58 (aide/crédits), C64 (identité village) sur `ui_menu.rs`/`menu.rs` + `ui_achievements.rs`/`ui_unlocks.rs`, et C61 (bonus quotidien), C62 (VIP), C63 (offres externes) sur `ui_vip.rs`, en séquence sur une branche.
- **Constat de retard de câblage (27/12 18:50)** : `main.rs` n'a pas été modifié depuis C28 (`16fba3c`, 13:07). Les binaires étaient périmés (`target/debug` 08:41, `target/release` 13:10) alors que C37–C52 ont été intégrés entre 15:26 et 18:39. Reconstruits (debug 18:50, release 18:51). Lot **`agent/ui-integration-1`** ouvert par l'orchestrateur pour câbler dans `main.rs` C36/C37/C38/C39/C41/C43/C44/C48/C50/C52 et déclarer C72-01/C72-02 ; gel des nouvelles attributions de modules jusqu'au premier lot visible. Vérification à l'écran et captures à refaire après câblage.
- **IC1 attribuée à Codex-2** (`agent/ui-integration-1`, base `6777b0c`, fiche `docs/progress/tasks/ui/suites/IC1-cablage-client.md` mise à jour) : câblage complet de `main.rs`/modules UI intégrés (C36–C45, C48–C52, C57–C64), modules C72 déclarés et testés, tests de bout en bout, `./dev build`, `./dev smoke`, `./dev agent check`, build release et essai réel si possible ; les fichiers des lots encore en cours (`ui_shop`, `ui_nursery`, `ui_quests`) restent interdits.
- **Lot Codex-1 C45+C57+C58+C61+C62+C63+C64 intégré** (`273dd8f`, fusion `6777b0c`) : `menu.rs`/`ui_menu.rs`/`ui_vip.rs`/`ui_achievements.rs`/`ui_unlocks.rs` (+1128/−129, 7 notes). C57 préférences/langue, C58 reader/pages, C64 éditeur de nom, C61 calendrier/événements, C62 détail VIP/max, C63 IAP simulé hors ligne, C45 succès/déblocages paginés. Limites : APIs hors boucle hôte à câbler par IC1 ; 200 tests app OK, 1 ignoré ; aucun rendu comparé.
- **C53 — Journal des quêtes et guidage intégrée** (FreePi-1, `0df5533`, fusion `55c4b08`) : `ui_quests.rs` (+332/−7, 12 tests). Plusieurs quêtes actives guidables, objectif inconnu jamais validé, `QuestSelection` avec retour village restauré, cible inaccessible sans modification, layouts jusqu'à 2560×1050. Limite : `QuestSelection` à câbler dans `main.rs` (branchement décrit). **C54** attribuée à FreePi-1.
- **C42 — Inventaire, rangement et vente intégrée** (FreePi-2, `36d2703`, fusion `57637ff`) : `ui_shop.rs` (+741, 29 tests). `inventory_entries`, `InventorySelection` ancrée identifiant, `SaleState` en deux temps avec revalidation index/montant, échec d'écriture sans crédit, reprise checkpoint. Limites : parcours main.rs à câbler, écriture atomique réelle à faire, écarts C40 ouverts.
- **C46 — Nurserie et incubation intégrée** (FreeBuff, `e977c98`, fusion `7048d8d`) : `ui_nursery.rs` (+752/−22, 13 tests). Actions par état, refus localisés, choix de famille depuis `21_001`, horloge injectée avant/à/après échéance, hitbox par nid touché, bouton désactivé corrigé. Limites : correspondance états `IceAgeBreeding` ↔ P=30 de confiance moyenne, popup P=4 et choix de famille non affichés, coûts non décodés, mapping P=19/P=30 ouvert. **C47** attribuée à FreeBuff.
- **Vague 4 attribuée** (base `7048d8d`) : **C54** à FreePi-1 (`agent/ui-c54`, `ui_quests.rs`), **C47** à FreeBuff (`agent/ui-c47`, `ui_nursery.rs`), **C70** à FreePi-2 (`agent/ui-c70`, `ui_minigames.rs`). C55, C49, C65, C76 passent disponibles (C49/C65 sur scene_ui.rs à lancer après IC1). IC1 (Codex-2) reste en cours sur `main.rs`.
- **IC1 — Câblage client intégrée** (Codex-2, `60e4ba0`, fusion `9333906`) : `main.rs` (+1988/−), `scene_ui.rs`, `ui_hud.rs`, note `ui-integration-1.md`. Appelants vérifiés pour C36–C45, C48–C52, C57–C64 ; `mod ui_levelup`/`ui_online_store` déclarés (tests compilés). 238 tests app + 438 workspace OK, `./dev agent check` vert, essai Xvfb 1280×720 mode 2 avec captures hors dépôt. Binaires debug/release reconstruits (93 avertissements `dead_code`), `./dev smoke` OK. Suites : câblage complémentaire C42/C46/C53 (intégrés après la base IC1) à prévoir (vente/placement, détails nurserie, `QuestSelection`) ; parité visuelle non certifiée.
- **Lot Codex-3 `agent/ui-lot-monde` attribué** (base `9333906`) : C49, C51, C56, C65 sur `scene_ui.rs` ; C59 puis C75 sur `ui_reborn.rs` ; C55 sur `ui_tutorial.rs` (7 fiches en séquence).

### 28 décembre 2026 — File UI par fonctions (108 fiches) : première vague SRC

- La [file UI](docs/progress/tasks/ui/README.md) est réorganisée en 108 fiches par fonction, ressource et test de rendu (`docs/progress/tasks/ui-*.md`, tableau `docs/progress/board.md`, `research/75-audit-dossiers-ui.md`). Travail sans Ghidra et sans comparaison de captures ; les anciens lots C/R restent historiques.
- Base commune `e5972fe` (main propre, `./dev agent conflicts` : 0 chemin partagé).
- Première vague d'enquêtes attribuée : **SRC01** à FreePi-1 (`agent/ui-src01`), **SRC06** à FreePi-2 (`agent/ui-src06`), **SRC03** à FreeBuff (`agent/ui-src03`). Remises limitées à `docs/progress/ui-src01.md`, `ui-src06.md`, `ui-src03.md` ; code en lecture seule.
- **SRC06 intégrée** (FreePi-2, `e532056`, fusion `0de67dc`) : `docs/progress/ui-src06.md` (248 lignes) — séparation catalogue / inventaire / galerie dans le client, P30 réservé à la nurserie, routes P13/P19/P30 laissées ouvertes, contenus vs apparence des cartes, inconnues 71–74 rattachées ou isolées. **SRC07** attribuée à FreePi-2 (`agent/ui-src07`, base `0de67dc`).
- **SRC01 intégrée** (FreePi-1, `ea68442`, fusion `85682b1`) : `docs/progress/ui-src01.md` (206 lignes) — carte des routes `village_controls` → panneau → retour, double test de clic souris/clavier, conditions modales, Amis et monnaies isolés. `./dev agent finish` avait échoué sur un lien cassé de la base antérieure (corrigé depuis). **SRC05** attribuée à FreePi-1 (`agent/ui-src05`, base `85682b1`).
- **SRC03 intégrée** (FreeBuff, `840e8de`, fusion `1017461`) : `docs/progress/ui-src03.md` (225 lignes) — chaîne élément → sprite → archive → animation → frame → modules pour boutique et village, matrice adulte/bébé/habitat/invalide, repli `Content::Animation` et carré 4×4. **SRC02** attribuée à FreeBuff (`agent/ui-src02`, base `1017461`).
- **SRC07 intégrée** (FreePi-2, `e1728f1`, fusion `2294ade`) : `docs/progress/ui-src07.md` (197 lignes) — appelants d'animation, sources de temps, index fixés, table par type de rendu (portrait, vignette, habitant, bâtiment, particule, bulle), points ouverts. Débloque **ANI01** (attribuée à FreePi-2, base `2294ade`) ; **GEO01, ART01 et QST01** passent disponibles.
- **SRC05 intégrée** (FreePi-1, `2990f03`, fusion `344478c`) : `docs/progress/ui-src05.md` + 4 fiches filles `suites/SRC05-*` — couverture des panneaux/variantes, 116 identifiants avec responsable, trous sans numéro isolés.
- **ANI01 intégrée** (FreePi-2, `307ca0e`, fusion `e870caa`) : `crates/reborn-core/src/anim.rs` (+285, 5 tests) + `docs/progress/ui-ani01.md` — contrat de `Timeline::sample` documenté, échantillonnage indépendant de la cadence à 30/60/120 i/s, frontières de boucle, durées nulles/plages invalides ; aucun défaut de comportement établi.
- **Lots FreePi attribués** (base `e870caa`) : **FreePi-1** `agent/ui-lot-src08-geo01-qst01` (SRC08 + GEO01 + QST01) ; **FreePi-2** `agent/ui-lot-art01-fau01` (ART01 + FAU01). FreeBuff reste sur SRC02.
- **Lot ART01+FAU01 intégré** (FreePi-2, `3f6b751`, fusion `0cfb259`) : `bsprite.rs` (+207, validation des index compacts) et `tables.rs` (+222, clés stables éléments/paliers animaux) + notes. **Lot FreePi-2 `ui-lot-art03-vil01` attribué** (ART03 + VIL01) sur base `0cfb259`.
- **SRC02 intégrée** (FreeBuff, `bc56b73`, fusion `be99e3a`) : `docs/progress/ui-src02.md` (465 lignes) — recensement des formes dessinées, icônes fixes, polices de secours et intitulés absents, classés cache absent / choix client / source inconnue, avec tâches destinataires. **Lot FreeBuff `ui-lot-art02-art05` attribué** (ART02 + ART05) sur base `be99e3a`.
- **Lot SRC08+GEO01+QST01 intégré** (FreePi-1, `1c7f8a2`, fusion `0b1acbe`) : `ui-src08.md`, `ui-geo01.md`, `ui-qst01.md` + `reborn-render/src/layout.rs` (inverse Viewport::hud au bord), `reborn-core/src/quests.rs` (tâches restantes/badge). **Lot FreePi-1 `ui-lot-geo02-soc01` attribué** (GEO02 + SOC01) sur base `0b1acbe`.
- **Lot Codex `ui-lot-src05-suites` attribué** (base `d920416`) : quatre fiches filles complexes issues de SRC05 — SRC05-01 (pages externes P=12 + échec `Reading::open`), SRC05-02 (reprise cache sans textures), SRC05-03 (bandeaux notice/sauvegarde), SRC05-04 (notices/disclaimers sans route). `main.rs` autorisé exceptionnellement pour ce lot ; ui_menu.rs/ui_reborn.rs/scene_ui.rs à coordonner avec les lots en cours.
- **Lot GEO02+SOC01 intégré** (FreePi-1, `124c0f8`, fusion `b5214a9`) : `ui_reborn.rs` (+116, coins/grilles confinés), `scene_ui.rs` (+54, entrée Succès explicite) + notes.
- **Lot ART03+VIL01 intégré** (FreePi-2, `9ab68f5`, fusion `01bdf49`) : `reborn-render/src/lib.rs` (+323, transformations parent/enfant) + audit chargement habitants.
- **Lots suivants attribués** (base `01bdf49`) : FreePi-1 `ui-lot-geo03-geo04-geo08` (GEO03+GEO04+GEO08) ; FreePi-2 `ui-lot-fau02-bout01-col01-hud01` (FAU02+BOUT01+COL01+HUD01). FreeBuff reste sur ART02+ART05 ; Codex sur SRC05-01..04.
- **Lot SRC05-01..04 intégré** (Codex, `5d497d3`, fusion `a2d1163`) : `main.rs` (+561/−), `ui_menu.rs` (+43) + 4 notes — pages externes P=12/échec Reading, reprise sans atlas, bandeaux notice/sauvegarde localisés et priorisés, notices/disclaimers sans route documentés.
- **Lot Codex complexe attribué** (base `a2d1163`, branche `ui-lot-vil03-vil04-vil05-ani02-ani03`) : VIL03, VIL04, VIL05, ANI02, ANI03 — chaîne village/animations, `main.rs` et `reborn-render/src/lib.rs` autorisés exceptionnellement.
- **Lot GEO03+GEO04+GEO08 intégré** (FreePi-1, `b4c6cfa`, fusion `74eb7b0`) : `ui_reborn.rs` (+259, découpe cliquable + boutons), `scene_ui.rs` (+289, correspondance dessin/clic) + 3 notes ; GEO06 débloqué et attribué à FreePi-1 (`agent/ui-geo06`, base `74eb7b0`).
- **Lot VIL03+VIL04+VIL05+ANI02+ANI03 intégré** (Codex, `457699e`, fusion `dc077ec`) : `main.rs` (+389) + `reborn-render/src/lib.rs` (+53) + 5 notes — variantes d'occupants, contact au sol, ordre de dessin/clic, phases pendant pause/retrait, interruptions et retour au repos. **Lot Codex `ui-lot-ext06-ani04` attribué** (EXT06 + ANI04) sur base `dc077ec`.
- **Lot ART02+ART05 intégré** (FreeBuff, `73bfc17`, fusion `d438c70`) : `textures.rs` (+93, marge demi-texel) et `reborn-render/src/text.rs` (+165, mesures de glyphes) + notes. **Lot FreeBuff `ui-lot-art04-art06-art08-vil07` attribué** (ART04 + ART06 + ART08 + VIL07) sur base `d438c70`.
- **Lot EXT06+ANI04 intégré** (Codex, `5e79ea7`, fusion `a81feaf`) : `ui_levelup.rs` (+63), `main.rs` (+141) + notes — écran de montée de niveau (deux niveaux, absence de bonus, fermeture) et déplacement/orientation/poses du village à horloge injectée. **IC2 attribuée à Codex** (`agent/ui-integration-2`, base `a81feaf`) : câblage complémentaire C42/C46/C53 dans `main.rs` (fiche `docs/progress/tasks/ui/suites/IC2-cablage-complementaire.md`).
- **GEO06 intégrée** (FreePi-1, `8d36867`, fusion `ae2f3b4`) : `ui_reborn.rs` (+108, grille paginée et dernière ligne) + note ; **ART07** débloquée et attribuée à FreePi-1 (`agent/ui-art07`, base `ae2f3b4`).
- **Lot FAU02+BOUT01+COL01+HUD01 intégré** (FreePi-2, `2b19063`, fusion `efec883`) : `ui_shop.rs` (+655, aperçu sans animation, structure boutique, fermeture cadre/onglets) + `ui_hud.rs` (+261, constantes/marges HUD) + 4 notes. **Lot FreePi-2 `ui-lot-hud-bout` attribué** (HUD06+HUD08+HUD09+BOUT02+BOUT04) sur base `efec883`.
- **ART07 intégrée** (FreePi-1, `c0e3fc8`, fusion `a02fa5a`) : `ui_reborn.rs` (+170, garde anti-clé technique, libellés paramétrés, espaces des glyphes) + note. **Lot FreePi-1 `ui-lot-ext02-ext03-ext09` attribué** (EXT02 + EXT03 + EXT09) sur base `a02fa5a`.
- **IC2 intégrée** (Codex, `ad53310`, fusion `57cf927`) : `main.rs` (+636/−166) + note — câblage C53 `QuestSelection`, C46 actions/refus nurserie, C42 `InventorySelection`/`SaleState` avec vente X revalidée et publication après sauvegarde ; 295 tests app OK. **Lot Codex `ui-lot-prerequis-c` attribué** (reprise des prérequis historiques encore utiles à la file active : C47, C54, C55, C56, C59, C65, C70, C75) sur base `57cf927`.
- **Lot HUD06+HUD08+HUD09+BOUT02+BOUT04 intégré** (FreePi-2, `dd490ae`, fusion `a16ed94`) : `ui_hud.rs` (+268, monnaies, volet gauche, découpe volet droit) + `ui_shop.rs` (+308, catégories, devise des entrées verrouillées, prix) + 5 notes. **Lot FreePi-2 `ui-lot-hud-shop-2` attribué** (HUD05+BOUT03+INV01+COL02+FAU03+FAU05) sur base `a16ed94`.
- **Lot EXT02+EXT03+EXT09 intégré** (FreePi-1, `018ecb9`, fusion `09ef5c4`) : `ui_menu.rs`/`menu.rs` (ordre clavier menu pause, préférences/langue) + `ui_vip.rs` (défilement événements borné) + 3 notes. **EXT10** attribuée à FreePi-1 (`agent/ui-ext10`, base `09ef5c4`).
- **EXT10 intégrée** (FreePi-1, `cab21ca`, fusion `ec9af7d`) : `ui_online_store.rs` (+601, boutique en ligne simulée, devises, offres, provider simulé) + note. Aucune fiche active n'est actuellement libre sans conflit de fichier pour FreePi-1 : les 6 fiches restantes disponibles sont dans les lots FreePi-2 (HUD05, BOUT03, INV01, COL02, FAU03, FAU05) et les dépendants attendent FreeBuff/Codex.
- **Lot prérequis C intégré** (Codex, `ef66934`, fusion `a1a33fc`) : C47, C54, C55, C56, C59, C65, C70, C75 (`main.rs`, `scene_ui.rs`, `ui_reborn.rs`, `ui_quests.rs`, `ui_tutorial.rs`, `ui_nursery.rs`, `ui_minigames.rs`) + 8 notes.
- **Lot boutique/HUD intégré** (FreePi-2, `4ddbb4f`, fusion `26534fa`) : HUD05, BOUT03, INV01, COL02, FAU03, FAU05 (`ui_shop.rs`, `ui_hud.rs`) + 6 notes.
- **Nouvelles attributions** : Codex `ui-lot-ecrans-monde` (EXT01, EXT12, SOC02, GEO05, QST02, ANI05) ; FreePi-1 `ui-lot-c60-c69` (C60, C66, C67, C68, C69, C71) ; FreePi-2 `ui-lot-shop-hud-2` (COL03, COL04, FAU04, INV02, HUD07).
- **Lot Codex écrans/monde intégré** (`4f487b5`, fusion `3da478c`) : EXT01, EXT12, SOC02, GEO05, QST02, ANI05 (`scene_ui.rs`, `ui_reborn.rs`, `ui_quests.rs`, `main.rs`) + 6 notes. Codex n'est plus réattribué.
- **Lot FreePi-1 C60/C66–C69/C71 intégré** (`5131b51`, fusion `e973929`) : `ui_menu.rs` (+1270), `ui_minigames.rs` (+310), rapport C60 + 3 fiches filles + 6 notes.
- **Lot FreePi-2 boutique/HUD intégré** (`c376051`, fusion `848c91e`) : COL03, COL04, FAU04, INV02, HUD07 (`ui_shop.rs`, `ui_hud.rs`) + 5 notes.
- **Nouvelles attributions** : FreePi-1 `ui-lot-mini-main` (EXT11, GEO07, FAU06 — `ui_minigames.rs`, `main.rs`) ; FreePi-2 `ui-lot-shop-scene` (INV04, C49, C51 — `ui_shop.rs`, `scene_ui.rs`).
- **Lot FreeBuff ART04/ART06/ART08/VIL07 intégré** (`b564de3`, fusion `fbe3173`) : `textures.rs` (+743), `ui_text.rs` (+505), 4 notes.
- **Nouvelle attribution FreeBuff** `ui-lot-hud-nursery-qst` : HUD02, HUD04 (`textures.rs`) ; NUR01, NUR02, NUR03 (`ui_nursery.rs`) ; QST03, QST04 (`ui_quests.rs`) ; QST07 (`ui_tutorial.rs`) ; EXT05 (`ui_achievements.rs`) ; EXT07 (`ui_unlocks.rs`).
- **Rééquilibrage des lots** : FreePi-1 `ui-lot-mini-main` ajoute ANI07 (main.rs) ; FreePi-2 `ui-lot-shop-scene` passe à INV04+BOUT05+BOUT06 (ui_shop.rs) ; Codex `ui-lot-scene-soc` prend C49+C51+SOC03+SOC05 (scene_ui.rs).
