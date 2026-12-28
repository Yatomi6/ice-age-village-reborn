# VIL01 — Chargement des habitants

Remise du 28 décembre 2026, base `42dfe8f77775378d6790cce5a39576352365af5c`,
branche `agent/ui-lot-art03-vil01`, worktree isolé. Aucun code n'est modifié :
`crates/reborn-app/src/main.rs` est réservé à l'intégrateur. Seule cette note
est écrite. Travail sans Ghidra, sans capture, sans cache propriétaire.

## Décision

Audit en lecture seule de `World::resolve`, `World::load_sprite`,
`World::cache_index` et des clés d'objets de la sauvegarde
(`SaveObject.name`), avec une mesure sur un village synthétique peuplé
(exécutée par un harnais temporaire, retiré avant commit : 21_001 synthétique,
en-tête BSPRITE synthétique, blob 103 octets dans un dossier temporaire privé).
Les chemins audités restent **non modifiés** ; chaque défaut établi est transmis
à l'intégrateur avec fonction, signature, site d'appel et test attendu.

## Fichiers lus

- `AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/developpement.md`,
  `docs/orchestration.md`, `docs/progress/board.md`,
  `docs/progress/tasks/ui/COORDINATION.md`, `docs/progress/tasks/ui-vil01.md`,
  `research/75-audit-dossiers-ui.md`.
- `research/26-village-rules.md`, `research/32-rendu-animations.md`,
  `docs/progress/ui-src03.md`.
- Lecture seule : `crates/reborn-app/src/main.rs` (`World`, `load_world`,
  `draw_title_backdrop`, rendu village, `resolve`/`load_sprite`/`cache_index`,
  `render_atlas`, `flush_draws`), `crates/reborn-formats/src/save.rs`,
  `crates/reborn-formats/src/tables.rs` (`sprite_archive`, `parse_elements`),
  `crates/reborn-formats/src/village.rs`, `crates/reborn-core/src/simulation.rs`
  (`adopt`, `buy_and_place`, `place_from_stock`).

## Commandes réellement exécutées

| Commande | Résultat |
|---|---|
| `git status -sb`, `git rev-parse HEAD` | arbre propre, `42dfe8f77775378d6790cce5a39576352365af5c` |
| `./dev agent conflicts --mine` | `0 shared path(s)` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | **265 passed, 0 failed, 1 ignored** (inchangé après retrait du harnais) |
| harnais temporaire `vil01_synthetic_village_accounting` (retiré, non commité) | `expected 5 resolved 2 submitted 1 red 3 resolved_invisible 1` |

## Rapprochement pour un village synthétique peuplé

Cinq clés d'objets de sauvegarde, `start.data` vide, un seul atlas en cache
(`46_000.bin`), un seul blob extrait (103 octets, indécodable) :

| Clé d'objet | `sprite_id` / `anim` | Résolu | Soumis à `compose` | Motif de l'absence |
|---|---|---:|---:|---|
| `ani_ok` | 0 / 0 | oui | **1 dessin** | — (sheet via `cache_index`, anim 0 valide) |
| `ani_oob` | 0 / 1 | oui | non | animation hors bornes : `load_sprite` ne valide pas `anim`, `Timeline::new` rend `None`, `compose` n'émet rien ; **aucun repli visible** |
| `deco_stub` | 200 / 0 | non | non | blob présent mais `decode_bsprite` rend `None` → carré rouge 4×4 |
| `ghost` | 1300 / 0 | non | non | `sprite_archive` : `bucket = 13 > 12` → `None` → carré rouge |
| `unknown_thing` | absent de `21_001` | non | non | `elems.get(name)` → `None` → carré rouge |

Totaux : **5 attendus, 2 résolus, 1 soumis au rendu**, 3 carrés rouges,
**1 résolu mais invisible**. `world.sprites.len()` vaut 5 après les cinq
recherches : la mémoïsation mémorise aussi les échecs (`None`).

## Constats

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | 5 clés d'objets de sauvegarde synthétiques | rendu village (`main.rs:5251-5300`) | `World::resolve` → `load_sprite` → `Timeline::new` → `compose` | Harnais synthétique | Chaque objet attendu a un motif d'absence unique | attendu 5, résolu 2, rendu 1, carré rouge 3, invisible 1 | Élevée (mesure) |
| 2 | `World::sprites` après 5 recherches dont 3 échecs | `load_world`, `main.rs:3406` | `World::resolve` | Table synthétique | Le journal distingue résolus et échecs | `sprites.len() = 5` : les `None` comptent comme résolus (voir #5) | Élevée (mesure) |
| 3 | `anim = 1` sur un atlas à 1 animation | rendu village | `load_sprite`, `Timeline::new` | `ElementDef.anim` + en-tête BSPRITE | Objet non résolu ou repli identifiable | `resolve` rend `Some`, `compose` rend 0 dessin, ni carré rouge ni diagnostic | Élevée (mesure et code) |
| 4 | Clé de sauvegarde absente de `21_001` | rendu village | `load_sprite` (`elems.get`) | `SaveObject.name` | Objet ignoré proprement ou repli | Carré rouge 4×4 systématique ; une sauvegarde réelle contient de telles clés (`panorama`, `land_lock`, commentaire `main.rs:2203-2206`) | Élevée sur le code ; ouverte sur le comportement original |
| 5 | Journal de démarrage `world: N objects, M resolved sprites, U unresolved` | `main.rs:3040-3046` | `load_world` | `World` | `M` = sprites résolus, `U` = objets non résolus du village affiché | `M = w.sprites.len()` compte aussi les `None` ; `U` ne compte que les objets de `start.data`, jamais ceux de la sauvegarde résolus à `main.rs:3406` | Élevée (code) |
| 6 | `cache_index` : deux atlas pointant le même blob | `load_world` (`main.rs:445-452`) | `blob_name` + `entry(..).or_insert(i)` | Noms de fichiers du cache, triés | Une seule entrée par blob logique | Premier atlas (ordre trié) retenu, doublon ignoré ; les atlas sans en-tête décodé sont exclus et le blob repasse par `REBORN_EXTRACTED` | Élevée (code) |
| 7 | Objet acheté ou sorti d'inventaire | `main.rs:1847`, `main.rs:1907` | `World::resolve` | Nom d'élément | Objet résolu avant le rendu | `resolve` appelé à chaque ajout ; l'adoption (`simulation::adopt`) n'ajoute aucun objet au village | Élevée (code) |
| 8 | Sheet résolu mais `render_atlas` sans en-tête | rendu village (`main.rs:5266`) | `render_atlas` | `cache_index` / `extra` | Pas de branche muette | Inatteignable via `resolve` : `cache_index` n'indexe que des atlas à en-tête, `extra` non plus | Élevée (code) |
| 9 | Entrées `21_001` pointant un blob stub (103 octets) | construction de la boutique | `World::has_sprite_source` | `21_001` | Source valide seulement si décodable | Contrôle de présence seulement (SRC03 F1) ; reste au propriétaire FAU01/BOUT05 | Élevée (code + SRC03) |

## Limites

- La mesure porte sur un harnais synthétique reproduisant les décisions exactes
  du rendu village (`clé → sprites.get → render_atlas → Content::Animation →
  compose`) sans GPU ; le chemin egui réel n'est pas exécuté (pas de
  `./dev build` ni `./dev smoke`, aucun code client n'étant modifié).
- Aucun cache local ni sauvegarde réelle n'a été ouvert : les comptages locaux
  cités proviennent de SRC03, pas de ce lot.
- Le comportement de l'original pour une clé de sauvegarde absente de `21_001`
  et pour une animation hors bornes n'est pas établi (aucune source sans
  Ghidra).

## Branchement attendu côté intégrateur (`main.rs`, hors périmètre)

**1. Objet résolu mais invisible (constat #3)** — fonction
`World::load_sprite(&mut self, name: &str) -> Option<SpriteRef>`, site
`main.rs:382-412` (retour `Some(SpriteRef { sheet, anim })` ligne 411).
Ajouter à `World` un champ `sheet_anims: Vec<usize>` rempli dans `load_world`
(`main.rs:445-452`) par `atlases[i].header.as_ref().map_or(0, |h| h.anims.len())`
(puis une entrée par atlas ajouté à `extra`), et refuser la résolution quand
`anim >= sheet_anims[sheet]`. Signatures publiques inchangées.
Test attendu (dans `mod ui_tests`) : élément synthétique `sprite_id = 0`,
`anim = 1` sur un atlas à une animation → `world.resolve(name)` rend `None`,
l'objet entre dans le repli visible, et un compteur dédié permet de rapprocher
attendu / résolu / rendu comme au tableau ci-dessus.

**2. Diagnostic de démarrage (constat #5)** — site `main.rs:3040-3046`.
Remplacer `w.sprites.len()` par le nombre d'entrées `Some` et compter les
échecs de `main.rs:3406` dans `World::unresolved` (`w.resolve(&o.name)` y est
appelé sans contrôle : tester `is_none()`).
Test attendu : après `load_world` et résolution d'un village synthétique de 5
clés, le journal rend `5 objects, 2 resolved sprites, 3 unresolved`.

**3. Repli des clés hors table (constat #4)** — fonction `World::resolve`,
site `main.rs:3406` / rendu `main.rs:5259`. Décider du traitement des clés de
sauvegarde absentes de `21_001` (ignorer, ou conserver le carré rouge) et le
documenter ; aucun changement proposé sans source sur le comportement original.

## Prochain contrôle

- Intégrateur : appliquer les points 1 et 2, relancer
  `bash tools/agent.sh env cargo test --locked -p reborn-app` puis
  `./dev build` et `./dev smoke` sur un profil isolé, et rejouer le parcours
  boutique → achat → village.
- Coordinateur : `./dev agent integrate ui-vil01 <SHA>` après revue, puis
  reporter dans `PROGRESS.md` et débloquer VIL02, VIL03, VIL04 (avec ART03),
  ANI02, VIL08.
