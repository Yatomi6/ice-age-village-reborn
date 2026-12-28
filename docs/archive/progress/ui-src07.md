# SRC07 — Catalogue des séquences du monde

Enquête statique du 28 décembre 2026, base `54828c953f922b74bab0194d9d11094244a0347a`, branche
`agent/ui-src07`. Aucun code produit modifié, aucune capture, aucun projet Ghidra ouvert. La note
suit [le bilan des sources](../../../research/75-audit-dossiers-ui.md) et
[32 — Du temps injecté à la pose BSPRITE](../../../research/32-rendu-animations.md).

## Décisions et méthode

- Un constat = une chaîne complète : entrée, appelant, fonction, origine de la donnée, état
  attendu, résultat mesuré, confiance. Le niveau « mesuré » reste une lecture de code, de
  table ou un calcul explicite ; aucun essai sur appareil n’a été fait.
- Les sources absentes (portrait, habitant, particule) sont laissées **ouvertes** : aucune
  ressource locale n’a été inspectée et aucune substitution n’est présentée comme vérifiée.
- Le temps et les index fixés par le client sont regroupés dans une table dédiée, puis
  rattachés à leur type de rendu.
- Deux tâches dépendantes sont directement concernées : ANI01 (horloge des poses) et FAU04
  (pose de boutique).
- Reste hors de portée : l’audit ne tranche pas l’unité réelle de `AFrame.time` (recherche 32
  qualifie la valeur 33 de « multiplicateur du lecteur », pas de « taux d’écran »).

## Fichiers lus

- `AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/developpement.md`,
  `docs/orchestration.md`, `docs/progress/board.md`, `docs/progress/tasks/ui/COORDINATION.md`,
  `docs/progress/tasks/ui-src07.md`.
- `research/75-audit-dossiers-ui.md`, `research/32-rendu-animations.md` (lecture seule),
  `research/26-village-rules.md` (recherche d’une entité habitant : aucune occurrence).
- Code en lecture seule : `crates/reborn-app/src/main.rs`, `crates/reborn-core/src/anim.rs`,
  `crates/reborn-render/src/lib.rs` ; appelants et appelés nécessaires pour tracer la chaîne :
  `crates/reborn-render/src/layout.rs`, `crates/reborn-render/src/tests.rs`,
  `crates/reborn-app/src/ui_shop.rs`, `crates/reborn-app/src/scene_ui.rs`,
  `crates/reborn-app/src/ui_quests.rs`, `crates/reborn-formats/src/tables.rs`.

## Commandes réellement exécutées

| Commande | Résultat |
|---|---|
| `git status --short`, `git rev-parse HEAD` | arbre propre, `54828c953f922b74bab0194d9d11094244a0347a` |
| `./dev agent conflicts --mine` | `0 shared path(s)` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | `265 passed; 0 failed; 1 ignored` |
| `bash tools/agent.sh env cargo test --locked -p reborn-render -p reborn-core` | 81 + 4 + 8 + 23 tests, 0 échec |
| `grep -rn "Content::" crates/` | 4 sites de production, 1 en test, 1 en rendu SVG |

Aucun cache local n’a été ouvert pour la rédaction. Aucun test synthétique n’a été ajouté
(périmètre lecture seule).

## Sites de production qui choisissent une animation

| Site | Appelant | Contenu | Temps | Tick | Passages |
|---|---|---|---|---|---|
| `main.rs:2966` | `draw_title_backdrop` (écran titre) | `Content::Animation` | `elapsed_ms: 0` | `WORLD_TICK_MS` (1) | `0` |
| `main.rs:5272` | boucle de village, `mode == 2` | `Content::Animation` | `anim_ms` = `if paused { 0 } else { (get_time()*1000.0) as u64 }` | `WORLD_TICK_MS` (1) | `0` |
| `main.rs:6318` | visionneuse BSPRITE, mode sprite | `Content::Animation` | `(anim_clock*1000.0) as u64` | `SPRITE_TICK_MS` (33) | `0` |
| `main.rs:6326` | visionneuse, `n_anims == 0` | `Content::Frame` | aucun | — | — |
| `ui_shop.rs:1347` | `preview` → `card_preview` (cartes boutique, inventaire, collections) | `Content::Animation` | `elapsed_ms: 0` | `WORLD_TICK_MS` (1) | `0` |

Aucun autre appelant n’existe : ni les HUD, ni la nurserie, ni les quêtes, ni les mini-jeux,
ni les scènes (`reborn-render/src/scenes`) ne composent d’animation ou de pose BSPRITE.

Constantes choisies par le client (`main.rs:154-158`) :

- `SPRITE_TICK_MS = 33` — commentaire : 30 i/s pour la visionneuse, « correspond à l’ancien
  `/30.0` ».
- `WORLD_TICK_MS = 1` — commentaire : « l’ancien lecteur traitait `AFrame.time` comme des
  millisecondes », confiance déclarée faible sur le tick natif.
- Recherche 32 : le constructeur du lecteur natif (0x8563cc/0x856494, table 0x167d230)
  écrit le multiplicateur `33`, et 0x8568e8 multiplie la durée par `+0x30`. La valeur 33 est
  donc sourcée comme multiplicateur ; 1 ne l’est pas. Confiance élevée sur la source 33,
  moyenne sur l’unité ms. Aucune valeur « tick/s » n’est prouvée pour l’un ou l’autre.

## Tableau par type de rendu

| Type | Entrée / nom | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| Portrait | `ui_quests::draw_character` | `ui_quests.rs:1157`, `:1181`, `:1503`, `:1524` | primitives `draw_ellipse` / `draw_circle` | aucune : constantes client, pas de sprite | portrait de personnage depuis une ressource | silhouette de remplacement sans animation, sans temps, sans atlas. `textures.rs:352` note qu’aucun identifiant de portrait n’est vérifié. | Élevée sur le code ; source ouverte |
| Vignette de vente | `preview` / `card_preview` (`ui_shop.rs:1312`, `:1339`, appelants `:1541`, `:1623`, `:1933`, `:2058`) | `draw_shop`, cartes boutique, inventaire (P=21/P=33), collections | `compose` + `preview_transform` + `flush_draws` | `21_001` → `ElementDef.sprite_id` / `anim` → `World::resolve` | aperçu animé ou pose d’objet | `elapsed_ms: 0` fixe : toujours le rang 0 de l’animation. Si le rang 0 ne produit aucun module valide, `preview` renvoie `false` et le pictogramme client « aperçu manquant » s’affiche. | Élevée sur le code |
| Habitant | — | — | — | — | entité villageoise animée | **absent** de tous les fichiers du périmètre : aucun préfixe `vill_*`/personnage dans la table d’éléments, aucun appelant. Les préfixes classés par `shop_category` sont `ani_`, `deco_`, `env_`, `fun_`, `hab_`, `spe_home`, `dino_`, `vip`. Recherche 26 ne mentionne aucun habitant. | Ouvert |
| Bâtiment / décor | `deco_*`, `hab_*`, `fun_*`… du village | `main.rs:5272` (boucle de village) | `Timeline::new` + `Timeline::sample` + `Pose::placement` + `Painter::frame` | `21_001` (`anim` par élément), `start.data` pour `(x, y)`, `AFrame` du BSPRITE | animation en boucle, sélectionnable par état | une seule animation par élément, toujours en boucle (`plays: 0`), tick 1 ms, temps = horloge processus `get_time()`. Aucun choix d’animation par état (prêt, sélectionné, récolté). | Élevée sur le code |
| Particule | — | — | — | — | effet de particules | **absent** : `grep -rni "particle\|particule\|sparkle\|confetti\|emit"` sur `reborn-app` et `reborn-render` : 0 résultat. Seul `Effect` (fondu + décalage des panneaux) existe. | Ouvert |
| Bulle | `world::Bubble` (`scene_ui.rs:1320`, `draw_bubbles` `:1356`) | `main.rs:5163`, `:5316` | `skin.currency(false, x, y, radius, GOLD)` + anneau de survol | `PlacedObject.next_ready_ms` (sauvegarde/`game.now_ms`) | bulle indiquant la disponibilité | aucun temps d’animation, aucune image animée : cercle statique de rayon `9 * scale` (min 0.5), centré à `y − 26 * scale`, ordre de tri `(x+y, x)`. Le temps ne sert qu’à la visibilité (`next_ready_ms != 0` et `≤ now_ms`). | Élevée sur le code |

## Temps et index fixés par le client

| Constat | Fixé | Emplacement | Effet mesuré | Confiance |
|---|---|---|---|---|
| Pose du fond d’écran titre | `elapsed_ms: 0`, `plays: 0` | `main.rs:2966-2971` | tous les objets restent au rang 0 de leur animation : image fixe, jamais animée | Élevée |
| Pose des vignettes de vente / inventaire | `elapsed_ms: 0`, `plays: 0` | `ui_shop.rs:1347-1352` | rang 0 figé pour toujours, y compris dans le détail d’un article | Élevée |
| Pause du village | `anim_ms = 0` si `paused` | `main.rs:5244-5248` | la pause **remet à zéro** au lieu de figer : toutes les poses sautent au rang 0 ; à la reprise, `anim_ms` repart de `get_time()*1000`, donc la phase absolue est conservée et le temps de pause n’est pas compensé | Élevée |
| Source du temps du village | `get_time()` (macroquad, depuis la création de la fenêtre) × 1000, tronqué en u64 | `main.rs:5244-5248` | indépendant de `game.now_ms` (horloge murale `now_ms()`, ligne 107) qui pilote la simulation : un rechargement de partie ne réinitialise pas l’animation, un redémarrage si ; pas d’horloge injectée pour les tests | Élevée |
| Tick du village | `WORLD_TICK_MS = 1` | `main.rs:158`, `:2970`, `:5276` | cycle en ms = somme des `AFrame.time` : 33 fois plus rapide que la visionneuse (tick 33) et 33 fois plus rapide que le multiplicateur natif sourcé | Moyenne (unité native non prouvée) |
| Tick de la visionneuse | `SPRITE_TICK_MS = 33` | `main.rs:157`, `:6322` | cycle = somme des `time` × 33 ms | Moyenne |
| Double horloge dans la visionneuse | `anim_clock` avance de `get_frame_time()` ; le HUD choisit la frame avec `time / 30.0`, le dessin échantillonne `Timeline` avec 33 ms | `main.rs:6255-6330` | écart cumulé = `somme(time) × (1/30 − 0,033)` s (≈ 0,33 ms par unité) ; entre l’affichage HUD et la frame dessinée, la frame change jusqu’à un cran plus tôt dans le HUD | Élevée (calcul) |
| Durée nulle | `Timeline::new` refuse l’animation ; la visionneuse force `af.time.max(1)` | `anim.rs:83-89`, `main.rs:6267` | une animation contenant une durée nulle n’affiche **rien** dans le village, la boutique et le titre, et rien non plus dans la visionneuse (compose ignore l’item) alors que le HUD y affiche une frame ; le pictogramme de repli de `card_preview` prend le dessus en boutique. Recherche 32 : zéro durée nulle sur 148 fichiers, 23 références hors plage. | Élevée sur le code |
| Index d’animation | `e.anim` de `21_001` uniquement | `main.rs:385` (`World::load_sprite`), `ElementDef.anim` (`tables.rs:171`) | un seul index par élément, jamais dérivé d’un état de jeu | Élevée |
| Boucle infinie | `plays: 0` aux 4 sites | voir tableau des sites | la branche « finition » de `Pose` (`cycle_ms - 1`, dernière pose tenue) n’est jamais atteinte en production ; elle n’est couverte que par `reborn-render/src/tests.rs:60` | Élevée |
| Fin bornée d’une pose | `Timeline::sample` : `elapsed_ms / cycle_ms >= plays` → `cycle_ms - 1` | `anim.rs:100-113` | conserve la dernière pose du dernier rang ; cohérent avec 0x8569e8 (sortie sans changement de rang, 0x856964 redessine) | Élevée |

## Constats détaillés

**C1 — Le temps de la séquence est propre au client, pas injecté.**
Entrée : boucle de rendu, `mode == 2`. Appelant : `main.rs:5244-5248`. Fonction :
`reborn_render::compose` → `Timeline::sample`. Origine : `get_time()` macroquad.
Attendu (AGENTS.md, `reborn-core`) : temps injecté (`now_fn`) pour des tests déterministes.
Mesuré : le village lit l’horloge du moteur de fenêtre ; `reborn-core::anim::Timeline::sample`
reste, lui, déterministe (temps passé explicitement). Confiance élevée. Propriétaire : ANI01.

**C2 — La pause du village produit une pose différente d’un gel.**
Entrée : touche SPACE (`main.rs:3779-3783`, conditionnée par `viewer_input`). Appelant :
`main.rs:5244`. Fonction : sélection de `anim_ms`. Attendu : conserver la pose courante.
Mesuré : `anim_ms` vaut 0, donc rang 0 de chaque animation ; à la reprise, la phase revient à
la valeur absolue de `get_time()`, le temps de pause n’est pas absorbé. Confiance élevée.
Propriétaire : ANI01.

**C3 — Deux vitesses incompatibles pour la même animation.**
Entrée : même BSPRITE, même `Anim`. Appelants : `main.rs:5272` (village, 1 ms) et `main.rs:6318`
(visionneuse, 33 ms). Fonction : `Timeline::new` (`tick_ms`). Origine : constantes client
`main.rs:157-158`. Attendu : une seule unité, celle du lecteur natif (multiplicateur 33 dans le
constructeur 0x8563cc). Mesuré : rapport 33 entre les deux cycles. Confiance moyenne sur
l’unité native. Propriétaire : ANI01.

**C4 — La visionneuse affiche et échantillonne avec deux horloges.**
Entrée : mode sprite, animation sélectionnée. Appelant : `main.rs:6254-6326`. Fonction :
boucle manuelle `time/30.0` pour `cur_frame` et le HUD, puis `Content::Animation` avec
`tick_ms: 33`. Attendu : un seul calcul de pose. Mesuré : écart de cycle
`somme(time) × (1/30 − 0,033)` s ; à la fin de boucle exacte, la boucle manuelle laisse
`chosen = 0` tandis que `Timeline` bascule au rang 0 du cycle suivant. Confiance élevée
(calcul). Propriétaire : ANI01.

**C5 — Une durée nulle fait disparaître le sprite sans diagnostic.**
Entrée : BSPRITE dont une `AFrame` a `time == 0`. Appelants : `compose` (`reborn-render/src/lib.rs:103-114`),
`Timeline::new` (`anim.rs:83-89`). Fonction : validation. Attendu : au mieux un repli, au
moins une trace. Mesuré : `Timeline::new` renvoie `None`, `compose` fait `continue` sans
événement ; en boutique `preview` renvoie `false` et bascule sur le pictogramme « aperçu
manquant » ; en visionneuse le HUD annonce une frame qui n’est pas dessinée. Confiance élevée.
Propriétaire : ANI01.

**C6 — Aucun état métier ne choisit d’animation.**
Entrée : élément du village ou de la boutique. Appelant : `World::load_sprite`
(`main.rs:382-412`). Fonction : `sprite_archive(e.sprite_id)` + `e.anim`. Origine : table
`21_001`. Attendu (mission) : distinguer les états qui figent ou changent une pose. Mesuré :
un seul index d’animation par élément ; les états `next_ready_ms`, sélection, possession,
nurserie n’ont aucun effet sur l’animation ; aucune animation à un coup (`plays` toujours 0).
Confiance élevée sur le client ; le comportement natif correspondant n’est pas démontré ici.

**C7 — Les poses figées du titre et de la boutique sont intentionnelles mais non sourcées.**
Entrée : écran titre, cartes de vente, inventaire, collections, détail. Appelants :
`draw_title_backdrop` (`main.rs:2966`) et `preview` (`ui_shop.rs:1347`). Fonction :
`Content::Animation` avec `elapsed_ms: 0`. Attendu : une pose, éventuellement issue d’une
frame précise. Mesuré : rang 0 imposé partout, jamais une frame dédiée par table. Confiance
élevée sur le code, moyenne sur la conformité native. Propriétaire : FAU04.

**C8 — La géométrie de la pose dépend du parent et des modules, pas du temps.**
Entrée : `Item` composé. Appelant : `Painter::frame`
(`reborn-render/src/lib.rs:152-208`). Fonction : `packed_index`, `module_placement`
(`anim.rs:56-76`), `Pose::placement` (`anim.rs:25-41`). Origine : `AFrame` et `FModule`.
Attendu (recherche 32) : déplacement par échelle d’axe et facteur sprite, quart de tour
horaire, XOR des flags. Mesuré : conforme pour les bits 0, 1, 2 et 4 ; le bit 3 (`& 8`) n’est
conservé que dans `flags` et jamais interprété ; la remise à `frame - 1` (0x78b684/0x78c654)
n’est appliquée que dans le cas police (`font == true`, jamais vrai pour une animation) ;
la table de remappage `+0x2bc` n’est pas modélisée. Confiance élevée sur l’écart, source
native citée dans la note 32.

**C9 — La bulle n’a pas de séquence.**
Entrée : objet prêt. Appelant : `main.rs:5163` / `:5316` → `scene_ui::draw_bubbles`.
Fonction : `skin.currency`. Origine : `PlacedObject.next_ready_ms`, `game.now_ms`.
Attendu : un repère cliquable. Mesuré : cercle statique, rayon `9 × scale` (min 0,5), centre
`[x, y − 26 × scale]`, anneau de survol `1,45 × rayon`; aucune animation, aucun temps. Si la
source native (bulle animée) existe, elle reste ouverte. Confiance élevée sur le client.

**C10 — Les zones sans source restent ouvertes.**
Portrait (`ui_quests::draw_character`), habitant (aucune entité) et particule (aucun système)
ne peuvent pas être conclus : aucune table, aucun atlas ni aucun appelant dans le périmètre.
Substituer un pictogramme ne prouverait pas la ressource. Confiance : ouverte.

## Limites

- Aucune exécution du client avec cache local n’a été faite ; les mesures sont statiques ou
  calculées à partir des constantes.
- L’unité de `AFrame.time` reste non prouvée (recherche 32).
- Les correspondances natives (multiplicateur 33, lecteur principal, remappage) proviennent
  de la note 32 déjà présente au dépôt ; ce lot n’a rouvert aucun projet Ghidra.
- Le rendu des scènes (`reborn-render/src/scenes`) et le SVG ne composent pas d’animation :
  l’absence est un constat du dépôt, pas une preuve sur l’original mobile.
- Aucun test synthétique n’a été ajouté (périmètre lecture seule).

## Prochain contrôle

1. Pour ANI01 : aligner `WORLD_TICK_MS` et `SPRITE_TICK_MS` sur une seule source, injecter le
   temps du village (comme `now_ms`), remplacer la remise à zéro de la pause par un gel, et
   unifier l’échantillonnage de la visionneuse avec `Timeline` ; ajouter un test synthétique
   sur une animation à durée nulle et sur l’écart HUD/pose.
2. Pour FAU04 : décider si la vignette de vente doit rester au rang 0 ou afficher une frame
   dédiée ; documenter la pose choisie.
3. Pour la mission globale : ouvrir une fiche source pour le portrait, l’habitant et les
   particules si le client natif en utilise, avec les identifiants de ressources à établir
   hors Ghidra.
