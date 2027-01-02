# Valeurs et comportements NON sourcés du client

Audit du 2 janvier 2027 (relevé sur `crates/reborn-app`, `reborn-core`,
`reborn-render`, `reborn-formats`). Règle d'or : chaque valeur visible doit
venir d'une fonction décompilée, d'une table, d'une clé `.LANG` ou d'un asset.
Ce tableau recense **tout ce qui n'a pas cette provenance**.

Sont volontairement exclus : constantes géométriques pures (0/1, indices),
fixtures de test, et le menu de debug (`debug_menu.rs`, hors jeu, gardé par
`REBORN_DEBUG_MENU`).

## 1. Valeurs signalées hors source par le code lui-même

| Fichier : ligne | Symbole | Valeur | Pourquoi hors source |
|---|---|---|---|
| `loading/ecran_demarrage.rs:4-7` | `GAMELOFT_MIN_VISIBLE_MS`, `STUDIOS_MIN_VISIBLE_MS`, `LOADING_MIN_VISIBLE_MS` | 1 000 ms ×3 | « choisis faute de durées natives » — **contredit U026** (résolu sans durée) |
| `loading/ecran_demarrage.rs:12` | `PROGRESS_MAX` | 100.0 | `loadingbg.xml` donne max=100 mais le lien avec `UI+0xcd0` n'est pas démontré |
| `loading/ecran_demarrage.rs:317-319` | `draw_loading` | — | « remplissage du viewport : association de rendu, pas une valeur Android prouvée » |
| `loading/ecran_demarrage.rs:42-50` | `PLATE_*`, `PLATE_COLOR` | 905×53 px, 63 px du bas | régression sur capture, aucun PNG de l'APK ne porte cette plaque |
| `loading/ecran_demarrage.rs:96-101` | `TEXT_SHADOW_STEPS`, `TEXT_SHADOW_COLOR` | 16 copies, (0,204,1) α 0,02 | macroquad n'a pas de flou : rayon approché |
| `loading/ecran_demarrage.rs:340,344-347` | couleurs de la barre | (35,149,209), (41,172,255), seuil 2.0 | aucune provenance |
| `loading/market.rs:31,40` | `LOCK_SCALE`, `LOCK_DX`, `LOCK_DY`, `LOCK_VEIL` | 0,5 / −7 / +52 / #2396C8 | U071 |
| `loading/market.rs:56` | `CLOSE_RADIUS` | 18 | mesuré sur la feuille |
| `loading.rs:14` | `REFERENCE_HEIGHT` | 640 | aucun commentaire (cité par U039) |
| `loading.rs:23-30` | `CARET_HALF_PERIOD`, `KEY_REPEAT_DELAY`, `KEY_REPEAT_INTERVAL`, `CARET_WIDTH`, `SELECTION_ALPHA` | 0,53 / 0,40 / 0,05 / 2,0 / 0,35 | ergonomie du champ `0x33`, U099 |
| `loading.rs:17,19` | `CROSS_Y`, `PANEL_HD` | 2 px, 1,33 | mesures (research 274, 276) |
| `loading/intro.rs:9-14,17` | `QUEST_REPLY_CENTER_Y`, `MARGIN` | 227, 30 | mesurés sur capture (U104) |
| `loading/hud.rs:4332-4337` | `QUEST_POINTER_OVERHANG_Y`, `QUEST_POINTER_GAP_Y` | 30, 45 | mesures de capture |
| `loading/hud.rs:93-95` | `STUFF_BOX`, `SHOP_BOX` | (850,532,100,100) / (850,93,99,91) | dérivés des fiches, pas lus dans un écrivain |
| `loading/hud.rs:84` | `POINTERS` | [52, 50, 52] | aucune provenance |
| `loading/village.rs:1015-1018` | `map_priority` (type 3, sous-types 3 et 5) | 3 | « non lue dans le dump », prise sur la famille type 3 → U108 |
| `loading/village.rs:299-312` | `SHOP_BACKDROP_METRIC`, `CORNERS`, `CELL` | 2. / corners / 48×24 | partiellement sourcé (0078b830/0078b868) |
| `loading/quest.rs:524-525` | `STANDARD_ACTORS`, `LIMIT` | 3, 6 | aucun commentaire |
| `loading/kungfu.rs:7-8, 600, 849, 931, 973` | fonds et teintes du mini-jeu | aplats de diagnostic | décor 3D et planches `30_002`/`40_000`/`40_003` non décodés → U123 |
| `loading/kungfu.rs:861,864-867,892,905,963` | échelle des poissons, cercle de repli | ×1,2 ; rayon 24 | aucune provenance |
| `core/kung_fu.rs:29,34,425` | `DAILY_FREE_TOKENS`, `TOKEN_PLAY_COST` | 1 et 1 | confiance moyenne (bloc UI fusionné) → U121 |
| `core/kung_fu.rs:229-235` | poisson à pointes | 17 % (`next(1000) < 170`), plafond 2 | écrit en dur → U125 |
| `core/kung_fu.rs:368` | `RADIUS` (coup) | 70 u | aucune justification |
| `core/quests.rs:699-702` | `on_entity_list_event_one` | incrément plafonné | formule de `006ca86c` non décodée |
| `core/vip.rs:387-398` | `event_title_key` | 6 paires thème→clé | confiance moyenne (research 54) |
| `core/minigames.rs:148` | `POINT_TIME_BONUS` | `0x2bf` | clé `21_000` citée sans lecteur |

## 2. Replis silencieux non commentés

| Fichier : ligne | Repli |
|---|---|
| `loading/quest.rs:553` | `.unwrap_or(1)` compteur d'entrée |
| `loading/quest.rs:628-631` | `.unwrap_or(0)` progression |
| `loading/walkers.rs:642` | `.unwrap_or(4)` séquence d'animation |
| `loading/clutter.rs:237` | `.unwrap_or(0)` |
| `loading/menu.rs:55` | `.unwrap_or(0)` sommet de pile |
| `loading/hud.rs:324` | `.unwrap_or(0)` mot 28 (masque d'échelle) |
| `loading/hud.rs:2949` | `.unwrap_or(0)` solde hors famille |
| `loading/intro.rs:1296,1438` | `.unwrap_or(0.)` / `.unwrap_or(0)` avance de glyphe, ligne |
| `loading.rs:3424,3484` | `.unwrap_or(2)` / `.unwrap_or(1)` — test seulement |
| `diagnostics.rs:12,105` | `.unwrap_or(3)`, `.unwrap_or(60)` — harnais hors jeu |
| `mutations.rs:6` | `.unwrap_or(4096)` — borne de lecture de fichier |

## 3. Menu de debug (hors interface du jeu)

`reborn-app/src/debug_menu.rs` : ≈ 80 constantes de palette, métriques,
durées d'animation, paliers (`FREE_LEVEL = 10`, `FREE_COINS = 50_000`,
`GAIN_STEPS`, `TIME_STEPS`, `SPEED_STEPS`, `MAX_QUERY = 24`…). Aucune
provenance, **assumé** : outil de développement, jamais affiché sans
`REBORN_DEBUG_MENU`. Aucune entrée `UNKNOWNS.md` ne le couvre.

## 4. Croisement `UNKNOWNS.md` ↔ code (fait le 2 janvier 2027)

- **Doublons renumérotés** : les sept entrées Kung Fu Scrat qui portaient
  `U098`–`U104` (mêmes numéros qu'une série antérieure du même jour) sont
  devenues **U120–U126** ; `research/281-kung-fu-scrat.md` suit.
- **Colonnes d'état manquantes** ajoutées sur U105, U106, U110, U111, U118
  (`ouvert`) ; ligne U040 recollée en 5 colonnes.
- **U026** repassé à `ouvert` : le client impose trois minima de 1 000 ms
  (`ecran_demarrage.rs`) alors que l'entrée le disait résolu sans durée.
- **U073 → U071** : `market.rs` renvoie à U071 pour l'échelle et le décalage du
  cadenas ; la note de U073 pointe la mauvaise entrée.
- **U079, U086, U090** : marquées `ouvert` alors que la fonction émettrice est
  identifiée (`FUN_005f28ec`, `0070d970`, `0056ee60`) — à passer en `en cours`.
- **États hors nomenclature** (`partiellement levé`, `tranché`, `fermé`,
  `résolu`) à ramener à `ouvert / en cours / levé`.
- **U040** : `MEASURED_SPARKLES = 2` contredit les onze étincelles de la source ;
  la décision « la mesure prime sur la source » n'est écrite nulle part.

## 5. Faux positif écarté

`core/kung_fu.rs:434,441` semblaient corrompus à la lecture (un filtre local de
masquage remplace les variantes d'erreur `InsufficientTokens` / `InvalidAmount`
par des jetons factices) : le fichier compile, les tests passent, aucun défaut.
