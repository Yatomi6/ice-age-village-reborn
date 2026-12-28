# COL02 — Liste des collections

Remise du 28 décembre 2026, base `e8e3698efe79e27693d889c62d75d6681e0038eb`,
branche `agent/ui-lot-hud-shop-2`, worktree `ui-lot-hud-shop-2`.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.
La galerie garde sa propre source (`CollectionLog` / `21_012`) : le dossier
P30 (nurserie/éclosion, `research/74`) n'est employé comme preuve d'aucun
élément de cette vue.

## Décisions

1. **Index actif unique pour la liste et l'en-tête du détail** — ajout de
   `active_collection(defs_len, coll_sel) -> Option<usize>` : `None` si la
   galerie est vide, sinon la sélection bornée à la dernière ligne. La branche
   Collections de `draw_collections` l'utilise pour la ligne surlignée, la
   fenêtre (`collection_window`), les zones de touche
   (`collection_content_hits`) et l'en-tête du détail (`defs.get(selected)`).
   Une sélection hors liste (sauvegarde/table réduite) retombe donc sur la
   dernière ligne, avec la même page et le même en-tête.
2. **Fenêtre dérivée de la sélection active** — `collection_window` borne
   d'abord la sélection via `active_collection`, puis applique
   `scroll_to_show(0, selected, len, page)` et `shop_page_window`. La
   dernière ligne d'une liste longue reste toujours dans la fenêtre, la
   dernière page est ancrée sur la fin, et une galerie vide ne produit ni
   ligne ni zone de touche.
3. **Source, ordre et marqueurs inchangés** — ordre de `CollectionLog::defs`
   (`21_012`), libellé `collection_label` (repli localisé
   `MessageQuestionMark`, jamais `collect_*`), marqueur coché si
   `CollectionLog::is_complete`, sinon cadenas. Aucun branchement `main.rs`.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Galerie vide | `main.rs` → `draw_collections(Collections)` | `active_collection`, `collection_window`, `collection_content_hits` | `CollectionLog::defs` | Aucune ligne active, aucune zone | `None`, `0..0`, aucune zone | Élevée (test) |
| 2 | Liste courte (3 < 5) | idem | `collection_window`, `collection_content_hits` | idem | Les 3 lignes visibles, dernière sélectionnable | `0..3`, 3 zones dont `Row(2)` | Élevée (test) |
| 3 | Liste longue (7), dernière ligne 6 | idem | `active_collection`, `collection_window` | idem | Ligne 6 active, page `2..7` | `Some(6)`, `2..7`, zones `Row(2..7)` | Élevée (test) |
| 4 | Dernière page incomplète (total 12, ligne 11) | idem | `collection_window` | idem | Page `7..12` contenant la ligne 11 | `7..12` | Élevée (test) |
| 5 | En-tête du détail | `draw_collections` | `active_collection`, `defs.get(selected)`, `collection_label` | `CollectionDef.loc_name` + `.LANG` | Même nom que la ligne active | Ligne 6 → `collect_07` → `Collection 7` ; clé absente → `?` | Élevée (test) |
| 6 | Ordre et marqueurs verrouillés | `draw_collections` | `CollectionLog::defs/is_complete` | `21_012` + sauvegarde | Ordre de la table, aucune coche sans complétion | Ordre `collect_01..07` conservé ; 7 lignes non complètes sans sauvegarde | Élevée (test) |
| 7 | Sélection hors liste (999) | sauvegarde/table réduite | `active_collection`, `collection_window` | état client | Repli dernière ligne et sa page | `Some(6)`, fenêtre contenant 6 | Élevée (test) |
| 8 | 4 tailles utiles | `draw_collections` | `CollectionsLayout`, `collection_content_hits` | constantes client | Lignes dans le panneau, hors détail | Conforme (938×522, 1168×730, 1280×720, 1024×768) | Élevée (test) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : `active_collection`,
  `collection_window` bornée sur l'index actif, branche Collections de
  `draw_collections`, test
  `collection_list_handles_empty_short_long_and_last_row_with_matching_header`.
- `docs/progress/ui-col02.md` : cette note.

## Commandes réellement exécutées

- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests::collection_list_handles`
  → `1 passed; 0 failed`.
- Vérifications de remise (`cargo test -p reborn-app`, `./dev build`,
  `./dev smoke`, `./dev agent check`, `./dev guard`) dans la note de lot.

## Limites

- Aucun rendu pixel : le dessin des marqueurs (coche/cadenas) exige
  `Ui`/`Atlas` Macroquad ; le test vérifie les données de complétion et la
  géométrie des lignes.
- La barre de récompense et les cartes d'animaux restent hors périmètre
  (`COL03`/`COL04`).
- Le rendu 1:1 définitif de P=13/P=21/P=30 reste une route ouverte
  (`research/74` §1.3, SRC06 R1/R5).

## Branchement `main.rs`

Aucun requis : `draw_collections` garde sa signature ; `active_collection`
est un helper interne réutilisé par `collection_window`. Le site d'appel
`main.rs` (`Panel::Collections`) reste inchangé.

## Prochain contrôle

COL03 (vignettes des membres) et COL04 (progression et remise) réutilisent
`active_collection`, `collection_window` et `collection_content_hits` ;
vérifier à l'écran, dans un profil isolé avec cache local, la dernière ligne
d'un tableau de 32 collections et son en-tête de détail.
