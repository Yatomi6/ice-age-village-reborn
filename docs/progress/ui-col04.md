# COL04 — Progression et remise

Remise du 28 décembre 2026, base `bdc80975bfdcb7a7863b254fca6d4e08b3fec800`,
branche `agent/ui-lot-shop-hud-2`, worktree `ui-lot-shop-hud-2`.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.
La galerie garde sa propre source (`CollectionLog` / `21_012` +
`IceAgeCollections`) ; P30 (nurserie/éclosion) n'est jamais employé comme preuve.

## Décisions

1. **État « déjà reçue » relié au cœur (écart comblé)** — la galerie
   n'affichait ni ne dérivait l'état de remise : les montants étaient dessinés
   à l'identique avant et après le crédit (SRC06 §5, `research/74` §5.2 B7).
   `collection_reward_state` renvoie `InProgress` (collection incomplète),
   `Due` (complète, récompense encore dans `CollectionLog::rewards`) ou
   `Received` (complète, file du cœur vide : récompense créditée puis retirée
   par `take_rewards`). Provenance : `reborn-core/src/collections.rs`
   (`is_complete`, `on_event`, `take_rewards`) ; confiance élevée sur la
   donnée, moyenne sur l'ambiguïté ci-dessous.
   - Différence assumée avec `ui_completion::reward_status`, qui répond `Due`
     après `take_rewards` (le cœur ne garde aucun marqueur « déjà vue ») : la
     galerie a besoin d'un état **stable après retour**. Aucun changement de
     `ui_completion.rs`.
   - Limite : une collection complète dont le crédit est bloqué par un drapeau
     monde (`CollectionLog::on_event`) n'émet aucune récompense et apparaît
     `Received` sans avoir versé ; le cœur ne porte pas d'autre marqueur.
2. **Barre et fraction bornées** — `collection_fraction(present, total)` borne
   `present / total` à `[0, 1]` (et renvoie `0` si `total == 0`). La largeur du
   remplissage ne dépasse jamais celle de la barre, même avec une sauvegarde
   incohérente ou une table sans emplacement requis.
3. **Montants et icônes inchangés, mais reliés à l'état** — les montants
   restent `CollectionDef::reward` (pièces) et `CollectionDef::acorns`
   (`tier`, glands), affichés par `draw_currency` (icône pièce / gland). Quand
   la récompense est `Received`, les deux montants sont atténués
   (`Effect::alpha × 0,55`) et une coche du kit est posée dans la barre
   (`CollectionsLayout::reward_check`, hors des deux montants et du libellé).
   **Aucune clé `.LANG` inventée** : aucune clé « déjà reçue » n'est prouvée
   dans les catalogues relus.
4. Aucun branchement `main.rs` ; signatures conservées.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Collection à 2 membres, sauvegarde absente | `draw_collections` (Collections) | `collection_progress`, `collection_fraction`, `collection_reward_state` | `CollectionLog` (`21_012`) | 0/2, barre vide, aucune récompense due | `(0, 2, 0.0, InProgress)` | Élevée (test) |
| 2 | Événement stade 2 sur un membre | idem | idem | `IceAgeCollections` `[2, 0, 0, 0]` | Toujours 0/2 | `(0, 2, 0.0, InProgress)` | Élevée (test) |
| 3 | Un emplacement complet sur deux | idem | idem | `[4, 0, 0, 0]` | Fraction 0,5, incomplète | `(1, 2, 0.5, InProgress)` | Élevée (test) |
| 4 | Collection complète | idem | `collection_reward_state`, `CollectionLog::rewards` | `[4, 4, 0, 0]` | 2/2, barre pleine, récompense due | `(2, 2, 1.0, Due)`, montants 5 000 pièces / 1 gland | Élevée (test) |
| 5 | Retour après crédit (`take_rewards`) | idem | `collection_reward_state` | cœur | État stable « déjà reçue », barre pleine | `(2, 2, 1.0, Received)`, aucune remise en file | Élevée (test) |
| 6 | Nouvel événement sur collection complète | `CollectionLog::on_event` | — | cœur | Aucune nouvelle remise | `on_event` vide, `take_rewards` vide, états inchangés `[4, 4, 0, 0]` | Élevée (test) |
| 7 | Collection inconnue (`collect_99`) | — | `collection_reward_state` | — | Aucun état inventé | `None` | Élevée (test) |
| 8 | Fraction incohérente (`9/4`) ou sans total (`3/0`) | — | `collection_fraction` | — | Aucun dépassement | `1.0` et `0.0` ; remplissage ≤ largeur de barre | Élevée (test) |
| 9 | Langue longue et 4 tailles utiles | `draw_collections` | `CollectionsLayout`, `ui_reborn::fit_label` | `.LANG` | Coche dans la barre, libellé borné | Coche disjointe des montants et du libellé ; libellé tronqué avec ellipse au plancher C37 | Élevée (test) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : `CollectionRewardState`,
  `collection_reward_state`, `collection_fraction`,
  `CollectionsLayout::reward_check`, branche Collections de `draw_collections`,
  test `collection_progress_bar_reward_and_received_state_follow_the_core`.
- `docs/progress/ui-col04.md` : cette note.

## Commandes réellement exécutées

- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests::collection_progress_bar`
  → `1 passed; 0 failed`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests`
  → `46 passed; 0 failed`.
- Vérifications de remise (`cargo test --locked -p reborn-app`, `./dev agent check`,
  `./dev agent finish`) : voir la remise finale.

## Limites

- Aucun rendu pixel : l'atténuation et la coche sont vérifiées par leurs
  entrées (`Effect::alpha`, rectangles) et non par une capture.
- L'état `Received` ne distingue pas « récompense créditée » de « crédit bloqué
  par un drapeau monde » : le cœur n'expose pas de marqueur par collection.
- L'identité visuelle d'une récompense déjà reçue (coche ou autre sprite) n'a
  aucune source : la coche est une convention du client prise dans le kit.
- Le maintien à l'écran des montants atténués (au lieu de les masquer) est un
  choix du client, non démontré.

## Branchement `main.rs`

Aucun requis : `draw_collections` garde sa signature ; la fonction
`collection_reward_state(&CollectionLog, &str) -> Option<CollectionRewardState>`
peut être réutilisée telle quelle par `main.rs` (site d'appel actuel :
`Panel::Collections`, `main.rs` l. 5995) si l'intégrateur souhaite afficher le
même état ailleurs (par exemple une ligne de galerie).

## Prochain contrôle

Vérifier à l'écran, dans un profil isolé avec cache local, une collection
complète dont la récompense est encore en file (montants pleins) puis après
acquittement (montants atténués + coche), et une collection incomplète à un
emplacement sur quatre.
