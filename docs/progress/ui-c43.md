# C43 — Collections et progression

Branche `agent/ui-c43`, base `7470f415b75519e25caaff3442fa25e189322b97` (main
propre, à jour). Prérequis intégrés vérifiés ancêtres de `HEAD` : C33
(`2afd964`, dossier P=30), C34 (`70846e2`, `research/74-p30-preparation.md`),
C37 (`f41e221`, composants/typographie), ainsi que C38 (`3ee3198`) et C36
(`0eacb49`). `./dev agent conflicts --mine` : 0 chemin partagé. Aucune
session Ghidra, aucun cache local ouvert (les fixtures sont synthétiques).

## Périmètre livré

- `crates/reborn-app/src/ui_completion.rs` : modèle pur de la galerie
  Inventaire / Collections (`21_012`) et corrections du popup de complétion,
  + 6 tests neufs (8 au total dans le module).
- `docs/progress/ui-c43.md` : cette note.

Aucun autre fichier modifié. Néant hors périmètre (`main.rs`, `ui_shop.rs`,
`reborn-core`, `reborn-formats` non touchés).

## Décisions et provenance

| Sujet | Décision | Provenance | Confiance |
|---|---|---|---|
| Identité de `Panel::Collections` | La galerie `21_012` (onglets INVENTORY / COLLECTIONS) reste le périmètre C43 ; **P=30 n'est pas déplacé** ici | `research/74-p30-preparation.md` §0.2/§1.3/§7.1 ; C33 montre que P=30 porte les fiches `19_030` et `MessageBreedingMenu_*` | élevée sur les faits ; moyenne sur l'attribution capture ↔ panneau |
| Progression | `collection_progress(states, animals)` : emplacements `state == 4` (`SLOT_COMPLETE_STATE`) sur `animals.len()` borné `1..4` | `main.rs::collection_progress` et `reborn-core::CollectionLog::complete_at` (`FUN_00831ab0`) | élevée |
| Récompense | `RewardStatus::{Unavailable, Due, Granted}` dérivé de `CollectionLog::is_complete` et `CollectionLog::rewards` ; complétion → `Granted`, incomplète/inconnue → `Unavailable` | `reborn-core::collections::on_event` (`FUN_0082fa58`, `FUN_004cbb10`) | élevée sur les règles ; `Granted` n'est pas persisté après `take_rewards` (limite du cœur, non modifié) |
| Drapeau monde | `world_reward_blocked(log, world)` lit `world_flags()[0/1]` | `on_event` : drapeau `≠ 0` supprime le crédit | élevée |
| Onglets | `CollectionsState` conserve `collection_selection` et `inventory_selection` séparément ; `toggle_tab`/`select_tab` ne les perdent pas | `main.rs` (`coll_tab`, `inv_sel`, `coll_sel`, clics `InventoryTab`/`CollectionsTab`) | élevée |
| Libellés | Repli `MessageQuestionMark` (jamais l'identifiant brut `collect_*`) | `research/74` §3.4 (clé 527), PC-18 (`missing_name_label`) | élevée |
| Famille inconnue | `collection_row` → `None` ; popup → titre + nom générique « ? », sans ligne de récompense | `research/74` §5.2 B1 | élevée sur le repli ; visuel non vérifié |
| Popup incomplet | Aucune ligne de récompense si `RewardStatus::Unavailable` | « compteurs et disponibilité de récompense concordent avec le cœur » (fiche C43) | élevée (règle) ; le parcours réel n'ouvre le popup que sur collection complète |

Aucune valeur de gameplay ni libellé propriétaire : les textes viennent de
`.LANG` avec repli générique, les montants de `21_012` via `CollectionLog`.

## Corrections de défauts dans `ui_completion.rs`

1. **Famille inconnue** : `draw_completion` dessinait le cadre puis sortait
   sans texte. Il affiche désormais le titre et la description avec le
   libellé générique localisé (`MessageQuestionMark`), sans récompense.
2. **Identifiant brut** : `label(ui.lang, &def.loc_name, &def.name)` pouvait
   afficher `collect_*` quand la clé `.LANG` manquait. Remplacé par
   `collection_display_name` (repli générique localisé).
3. **Titre de succès non localisé** : lecture directe `ui.lang.get(...)`
   remplacée par `localized_or_generic` (formatage `.LANG` + repli générique).
4. **Récompense conditionnée au cœur** : la ligne de récompense n'est plus
   produite pour une collection inconnue ou incomplète.

## Cas de recette

| # | Cas | Chemin d'accès | État initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Famille inconnue | `collection_row`, `collection_completion_texts` | `CollectionLog` sans la famille `collect_missing` / clé `.LANG` absente | lecture ligne et textes | `None` ; libellé générique « ? », jamais `collect_*`, aucune récompense | Conforme | `research/74` §5.2 B1, PC-18 | élevée (code) ; visuel non vérifié | vérifié (code) | `unknown_family_uses_generic_localized_label_not_raw_identifier` |
| 2 | Groupe vide | `collection_row` | collection `animals` vide, sauvegarde états `0` | lecture progression | `0/1`, `complete = false`, `Unavailable` | Conforme | `CollectionLog::complete_at` (borné `1..4`) | élevée | vérifié | `collection_rows_match_core_for_unknown_empty_partial_and_complete`, `collection_progress_keeps_main_and_core_rules` |
| 3 | Groupe partiel | `collection_row`, `on_event` | `ani_a` sur 2 requis, états `[4,0,0,0]` | lecture + événement | `1/2`, incomplet, aucune récompense produite par le cœur | Conforme | `on_event` | élevée | vérifié | `collection_rows_match_core_for_unknown_empty_partial_and_complete`, `completed_collection_queues_reward_once_and_matches_core` |
| 4 | Groupe complet | `collection_row`, `on_event` | 3 requis, états `[4,4,4,0]`, puis événements | lecture + rejeu | `3/3`, `complete = true`, récompense `Due`/`Granted`, une seule fois, montants `20000`/`10` du cœur | Conforme | `on_event`, `21_012` | élevée | vérifié | `collection_rows_match_core_for_unknown_empty_partial_and_complete`, `completed_collection_queues_reward_once_and_matches_core` |
| 5 | Changement d'onglet puis retour | `CollectionsState` | onglet Collections, sélection 12 | `select_tab(Inventory)`, sélection 5, retour | Sélections `12` et `5` conservées, `row_selection` suit l'onglet, bascule `Tab` idem | Conforme | `main.rs` `coll_tab`/`inv_sel`/`coll_sel` | élevée | vérifié | `tab_switch_and_inventory_link_keep_selection` |
| 6 | Compteurs cohérents avec le cœur | `collection_rows` | 4 collections synthétiques | comparer chaque ligne à `is_complete` | `complete` et disponibilité concordent pour chaque entrée | Conforme | `CollectionLog` | élevée | vérifié | `collection_rows_match_core_for_unknown_empty_partial_and_complete` |
| 7 | Disponibilité de récompense | `reward_status`, `world_reward_blocked`, `collection_completion_texts` | sauvegarde états complété, drapeau monde `[1,0]` | lecture statut + événement | incomplète → `Unavailable` ; complète → `Due` puis `Granted` ; drapeau monde bloque le crédit sans changer la complétion | Conforme | `on_event` | élevée | vérifié | `completed_collection_queues_reward_once_and_matches_core`, `completion_texts_follow_core_reward_availability` |
| 8 | Lien vers inventaire | `CollectionsState::{select_tab, toggle_tab}` | même state | clic onglet Inventaire puis retour | `true`/`false` de changement pour le son `sfx_ui_select` ; aucune perte | Conforme | `main.rs` clics 5089-5093 | élevée | vérifié | `tab_switch_and_inventory_link_keep_selection` |
| 9 | Popup complétion (OK / Partager / Échap) | `draw_completion`, `main.rs` | `Completion::Collection` en tête | Entrée / `T` / Échap | Textes conformes, aucune re-créditation (déjà fait par le cœur) | Non modifié par C43 (câblage `main.rs` hors périmètre, déjà opérationnel) | `main.rs` 3780-3805 | élevée | sans objet (inchangé) | tests `main.rs` existants |
| 10 | Déplacement clavier borné | `CollectionsState::move_collection` | galerie 32 entrées | `+1`, `0`, `-14`, clamp table réduite | Bouclage modulo, `clamp` sur 0 | Conforme | `main.rs` `Up`/`Down` | élevée | vérifié | `tab_switch_and_inventory_link_keep_selection` |
| 11 | Sauvegarde absente / version inconnue | `CollectionLog::from_table`/`from_plaintext` | cache sans `IceAgeCollections` | ouverture | 32/0 états, rewind si version ≠ `1.1.7` | Non modifié (cœur) | `research/74` §3.2 | élevée | sans objet (hors module) | tests `reborn-formats`/`main.rs` |
| 12 | Cache absent `21_012` | `CollectionLog::from_table(&[])` | table vide | ouverture | aucune collection affichable | Non traité par C43 (écran vide), cible non décodée | `research/74` §5.2 B10 | inconnue (cible) | inconnu | — |
| 13 | Rendu visuel 1:1 | `ui_shop::draw_collections`, `draw_completion` | aucune capture appariée fournie | comparaison | — | Aucune capture de référence dans le matériel fourni | `docs/validation/06-collections.md` | — | non vérifié | protocole `research/74` §5.4 |
| 14 | Souris / tactile / double activation | client | — | clic, relâchement hors cible, appui | — | Non testé dans ce lot (pas de session graphique) | — | — | non vérifié | — |

## Branchement à intégrer (hors périmètre C43)

Le parcours réel du client **n'utilise pas encore** le modèle de C43 :
`main.rs` et `ui_shop.rs` sont interdits d'écriture. Points à reporter par
l'intégrateur :

1. **`CollectionsState`** (`ui_completion::CollectionsState` :
   `new`, `tab`, `toggle_tab`, `select_tab`, `row_selection`, `select_row`,
   `move_collection`, `clamp_collections`) — remplacer dans `main.rs` les
   variables `coll_tab = ui_shop::StoreTab::Collections`, `inv_sel`,
   `coll_sel` et les branches `Some(Panel::Collections)` (clavier l. 3958,
   clics 5089-5104). Entrées : `count` = `sess.collections().defs().len()`,
   `delta` = ±1. Sortie booléenne pour `sfx_ui_select`. Aucune erreur
   possible (borens saturants).
2. **`collection_row` / `collection_rows`** (`ui_completion.rs`) — utilisables
   dans `ui_shop::draw_collections` pour remplacer
   `main.rs::collection_progress` (ligne 1211) et décider coche/cadenas et
   ligne de récompense (`RewardStatus::Due`). Aucune écriture d'état.
3. **`collection_completion_texts`** est déjà la source de `draw_completion`
   (popup réel) ; rien à brancher.
4. **Test de bout en bout attendu** après intégration : ouvrir `Collections`
   (HUD ou `O`), basculer d'onglet et revenir (sélection conservée), poser un
   objet complet depuis l'inventaire → popup avec récompense et compteurs du
   cœur ; famille inconnue (sauvegarde/table synthétique) → « ? » sans
   identifiant brut.

## Vérifications réellement exécutées

Depuis `agent/ui-c43` :

```bash
git status --short            # propre à la base
git rev-parse HEAD            # 7470f415b75519e25caaff3442fa25e189322b97
./dev agent conflicts --mine  # 0 shared path(s)
rustfmt --edition 2021 crates/reborn-app/src/ui_completion.rs
bash tools/agent.sh env cargo test --locked -p reborn-app ui_completion
# → 8 passed; 0 failed
bash tools/agent.sh env cargo test --locked -p reborn-app
# → 151 passed; 0 failed
```

```bash
./dev build                   # OK (avertissements préexistants hors ui_completion)
./dev smoke                   # OK : 120 frames, mode 0, commit 7470f41
./dev agent check             # exit=0 (build, tests, Clippy, garde, liens, 143 tests Python)
```

Tous les contrôles exécutés sont verts ; aucun avertissement Clippy ni de
format ne porte sur `ui_completion.rs`.

## Limites et prochaine vérification

- Le parcours réel (`main.rs`/`ui_shop.rs`) n'est pas encore rebranché sur
  le modèle C43 : « à intégrer ».
- Aucune validation visuelle 1:1 ni mesure de géométrie (aucune capture
  appariée fournie) ; P=30/P=13/P=19 restent à trancher à l'écran
  (`research/74` §1.3).
- `RewardStatus::Granted` n'est pas persistant après `take_rewards` :
  limite du cœur (non modifiable en C43).
- Prochaine vérification : lot d'intégration `main.rs`/`ui_shop.rs` décrit
  ci-dessus, puis protocole visuel `research/74` §5.4 (938×522, 1280×720,
  format large, EN/FR).
