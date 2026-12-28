# COL01 — Panneau et sélecteur commun

Remise du 28 décembre 2026, base `4c901a00b9b1921ffb24130f8b9075957c7a3b72`,
branche `agent/ui-lot-fau02-bout01-col01-hud01`, worktree isolé.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.
La galerie garde sa propre source (`CollectionLog` / `21_012`) : le dossier P30
(nurserie/éclosion, `research/73`, `research/74`) n'est employé comme preuve
d'aucun élément de cette vue.

## Décisions

1. **Fermeture du conteneur partagé (défaut corrigé)** — `StoreFrame::new`
   plaçait la croix à `[89.0, 7.5, 6.5, 10.3]` % alors que le conteneur `outer`
   s'arrête à `6,0 + 86,8 = 92,8 %` de la largeur : le bouton dépassait le
   cadre partagé de 25,33 à 34,56 px selon la fenêtre, pour l'inventaire comme
   pour les collections. La croix est désormais `ui_reborn::corner(outer)`
   (helper GEO02 : coin haut-droit `TARGET` = 44 px contenu dans le parent).
   Résultat : croix 44×44 dans `outer`, à ≥ 59 px du bord droit des onglets,
   jamais superposée à une ligne de galerie ni à une carte d'inventaire.
   Provenance : `ui_reborn::corner` (GEO02), `research/72 §3.1` (cadre
   `StoreFrame` client). Confiance élevée (arithmétique + test).
2. **Zones de touche extraites et partagées** — `store_frame_hits`,
   `inventory_window`, `collection_window`, `inventory_content_hits`,
   `collection_content_hits` sont les fonctions pures qui enregistrent
   réellement les zones cliquables ; `draw_store_tabs` et `draw_collections`
   les appellent (aucune duplication). Le contenu du seul onglet actif est
   enregistré : les `Place` de l'inventaire n'existent pas quand la galerie est
   affichée, les lignes de galerie n'existent pas quand l'inventaire est
   affiché. Provenance : code courant, `Rows` (`scene_ui.rs`). Confiance
   élevée (test).
3. **Sélections par onglet** — `CollectionsState` (ui_completion.rs, lecture
   seule) porte les deux sélections ; dix bascules conservent
   `inventory_selection` et `collection_selection`, et `row_selection()` suit
   l'onglet actif. Aucune modification du modèle n'a été nécessaire.
4. **Onglets** — les deux onglets (`MessageInventory_Title` /
   `MessageCollection_Title`) restent disjoints, dans `outer`, cibles ≥ 44 px,
   et toujours visibles/actifs ; un libellé long est réduit puis tronqué par
   `ui_reborn::fit_label` (plancher C37 `MIN_LABEL_SCALE`).
5. **Aucun branchement `main.rs`** — signatures de `draw_collections`,
   `draw_store_tabs` et `StoreFrame` inchangées.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | `outer = [6.0, 3.2, 86.8, 91.0]` %, `close` d'origine `[89.0, 7.5, 6.5, 10.3]` % | `draw_store_tabs` ← `draw_collections` | `StoreFrame::new` | Constantes client en % (R14) | Croix contenue dans le conteneur partagé | Avant : bord droit 95,5 % contre 92,8 % → débord de 25,33 / 31,54 / 34,56 / 27,65 px (938×522, 1168×730, 1280×720, 1024×768). Après : `inside(close, outer)` aux quatre tailles, croix 44×44, écart aux onglets 59,18 / 84,48 / 96,80 / 68,64 px (`store_layout_fits_reference_and_window_sizes`) | Élevée (calcul + test) |
| 2 | Dix bascules `toggle_tab` avec sélections 5 (inventaire) et 2 (galerie) | clavier `Tab` / clics d'onglet (`main.rs`) | `CollectionsState::toggle_tab`, `row_selection` | Modèle `ui_completion` | Chaque onglet garde sa sélection | Après chaque bascule : `inventory_selection == 5`, `collection_selection == 2`, `row_selection` = sélection de l'onglet actif (`store_tabs_keep_selection_through_ten_switches_and_ignore_hidden_tab`) | Élevée (test) |
| 3 | Onglet Collections affiché, clic sur le centre d'un bouton `Place` de l'inventaire | `Rows::hit` (`Panel::Collections`) | `store_frame_hits`, `collection_content_hits`, `inventory_content_hits` | Layout client + `Viewport::hud` (1280×720) | Aucun clic attribué au contenu masqué | Les zones enregistrées sont cadre + lignes de galerie seulement ; le clic ne rend jamais `Place`, et une ligne de galerie ne modifie que `collection_selection` (5 → 1) | Élevée (test) |
| 4 | Onglet Inventaire affiché, clic sur une ligne de galerie hors grille | `Rows::hit` | `inventory_content_hits` | idem | Aucune ligne de galerie masquée ne répond | Aucun `Row(index)` hors des 8 cartes ; onglets et fermeture restent cliquables | Élevée (test) |
| 5 | Libellé long synthétique (3×40 caractères) dans les deux onglets, quatre tailles | `text_in` → `fit_label` | `ui_reborn::fit_label` | Largeurs du cadre partagé | Échelle ≥ 0,55 puis troncature `...`, texte contenu | Conforme aux quatre tailles (`store_tab_labels_fit_long_language_widths`) | Élevée (test) |
| 6 | `CollectionsState::select_tab` | clics `InventoryTab`/`CollectionsTab` (`main.rs`) | `CollectionsState::select_tab` | Modèle | Sélection de l'onglet déjà actif acceptable (aucun changement) | Retourne `changed` ; le son de clic est géré par `main.rs` (hors périmètre) | Élevée (code) |

## Écarts constatés hors périmètre (propriétaires)

- **Clamp permanent de la sélection inventaire** : `main.rs` l. 4457-4460
  réexécute `select_row(min(n-1))` à chaque image où l'onglet Inventaire est
  actif ; si la liste rétrécit puis grandit, l'index perdu n'est pas restauré
  (le modèle `CollectionsState` ne fait que suivre). Propriétaire `main.rs` /
  `INV01`.
- **Vide de l'inventaire** : libellé `Titre (0)` au lieu de
  `empty_list_label` (SRC06 C6), propriétaire `INV01`.
- **Modèle de vente/inventaire complet** (`InventorySelection`, `SaleState`)
  non branché dans `draw_collections` (C42), propriétaire `INV01`.
- **Route P=21/P=30** : l'onglet Collections ne quitte pas le panneau vers
  P=21 (SRC06 R5), propriétaire intégrateur.

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : `StoreFrame::close` via
  `ui_reborn::corner(outer)`, `store_frame_hits`, `inventory_window`,
  `collection_window`, `inventory_content_hits`, `collection_content_hits`,
  appels depuis `draw_store_tabs` et `draw_collections` ; tests
  `store_layout_fits_reference_and_window_sizes` (étendu),
  `store_tabs_keep_selection_through_ten_switches_and_ignore_hidden_tab`,
  `store_tab_labels_fit_long_language_widths`.
- `docs/progress/ui-col01.md` : cette note.

## Commandes réellement exécutées

- `git status -sb`, `./dev agent conflicts --mine` → `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests`
  → `35 passed; 0 failed`.
- `bash tools/agent.sh env rustfmt --edition 2021 crates/reborn-app/src/ui_shop.rs`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app` →
  `275 passed; 0 failed; 1 ignored`.
- `./dev agent check` : exécuté avant la remise.

## Limites

- Tests de géométrie et de zones de touche uniquement ; aucun rendu pixel
  (`Ui`/`Atlas` demandent un contexte Macroquad).
- Les constantes restent les pourcentages client (R14) : aucune fiche P=21/P=30
  décodée n'est utilisée, et la source de la galerie reste `21_012`
  (`CollectionLog`), pas P=30.
- Les libellés sont synthétiques (aucun `.LANG` local, aucun cache).
- Aucun `./dev build` / `./dev smoke` : signatures et branchements inchangés,
  seul le coin de fermeture du cadre partagé se déplace (visible).

## Prochain contrôle

`COL02` (liste des collections) et `INV01` (stock, quantités, état vide)
peuvent réutiliser `inventory_window`, `collection_window` et les helpers de
zones de touche. Vérifier à l'écran, dans un profil isolé avec cache local, que
la croix du cadre Inventaire/Collections est bien à l'intérieur du panneau aux
quatre résolutions utiles.
