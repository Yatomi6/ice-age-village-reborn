# FAU02 — Ressource de la carte animale

Remise du 28 décembre 2026, base `4c901a00b9b1921ffb24130f8b9075957c7a3b72`,
branche `agent/ui-lot-fau02-bout01-col01-hud01`, worktree isolé.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Décisions

1. **Élément sans animation** — `preview` ne construisait que
   `Content::Animation { index: elem.anim }`. Quand la feuille BSPRITE n'a
   aucune animation (`header.anims` vide), `Timeline::new` refuse l'animation,
   `compose` ne produit aucun dessin et `card_preview` retombe sur le
   pictogramme « aperçu manquant », alors que la visionneuse du client
   (`main.rs`, `Content::Frame` si `n_anims == 0`) affiche la frame 0.
   Nouveau choix pur `preview_content(anim, animations, frames)` →
   `PreviewContent::Animation(index)` quand la feuille a des animations et que
   l'index est valide, `PreviewContent::Frame(0)` quand la feuille n'a aucune
   animation, `None` sinon (feuille sans frame ou variante hors bornes :
   repli conservé, SRC03 F4). `preview` construit `Content::Frame` ou
   `Content::Animation` à partir de ce choix. Provenance : en-tête BSPRITE
   (`research/05-bsprite-v5.md`), visionneuse `main.rs` l. 6317-6327,
   `research/37-reborn-render.md` (`Content::Frame`). Confiance élevée sur le
   mécanisme client ; moyenne sur le rendu natif attendu d'un élément non
   animé (aucune source ne le montre).
2. **Animal, habitat et décor** — `preview`/`card_preview` résolvent l'élément
   par son **nom** via `World::resolve` (`elems` complet de `21_001`, tous
   types) : la décision d'aperçu ne lit jamais `ElementDef.type_`. Le type
   d'élément n'intervient que dans la liste (`shop_category`, `main.rs`, hors
   périmètre) et dans l'inventaire. Trois éléments synthétiques `type_` 0
   (animal), 4 (habitat) et 2 (décor) gardent donc chacun leur archive et leur
   variante : c'est le test de distinction demandé. Provenance : `World::
   resolve`/`load_sprite` (`main.rs` l. 373-412), `sprite_archive`
   (`reborn-formats::tables`), `research/19`, `research/33`, SRC03.
3. **Même identité carte ↔ détail** — la carte lit `items.get(index)` et la
   fiche de détail `items.get(shop_idx)` dans la même liste filtrée
   `category_items(shop, shop_cat)`. Extraction de `detail_art(detail)` pour
   la zone d'accueil du détail (mêmes fractions qu'avant : `0,12 0,21 0,76
   0,31`) et de `fit_preview(draws, dst)` pour l'ajustement (union des boîtes,
   ratio conservé, pose centrée). La carte et le détail gardent donc le même
   élément, la même variante d'animation, la même texture et les mêmes drapeaux ;
   seule l'échelle change. Provenance : code courant, `preview_transform`
   existant, `research/37`.
4. **Aucun branchement `main.rs`** — `draw_shop` et `draw_collections` gardent
   leur signature ; `preview`/`card_preview` restent privés au module.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Feuille BSPRITE à frames seules (`anims` vide, `frames` non vide), élément `anim = 0` | `draw_shop` carte et détail, `card_preview` | `preview` → `preview_content` | En-tête BSPRITE (`anims`, `frames`) + `ElementDef.anim` | Frame 0 statique rendue (`Content::Frame`), pas de pictogramme | Avant : `Timeline::new` refuse → `draws` vide → `preview` renvoie `false` → pictogramme « aperçu manquant ». Après : `preview_content(0, 0, 3) == Some(PreviewContent::Frame(0))` ; test `preview_content_distinguishes_three_species_and_a_still_element` | Élevée (code + test) |
| 2 | Trois éléments synthétiques animal (`type_` 0, archive A anim 2), habitat (`type_` 4, archive B anim 5), décor (`type_` 2, archive C anim 0) | `preview_content` | `sprite_archive` + `preview_content` | `ElementDef.sprite_id`, `ElementDef.anim`, en-tête (6 anims, 8 frames) | Trois archives et trois variantes distinctes, indépendantes du type | Archives `46_001.bin` / `48_002.bin` / `50_003.bin`, contenus `Animation(2)` / `Animation(5)` / `Animation(0)` ; test `preview_content_distinguishes_three_species_and_a_still_element` | Élevée (code + test) |
| 3 | Variante hors bornes (`anim = 6`, 6 animations) ou feuille sans frame | `preview` | `preview_content` | En-tête BSPRITE | Repli explicite : `None` → pictogramme client, comportement SRC03 F4 conservé | `preview_content(6, 6, 8) == None`, `preview_content(0, 0, 0) == None` | Élevée (test) |
| 4 | Quatre articles d'un même onglet (`ani_alpha`, `ani_beta`, `ani_gamma`, `ani_still`), 1168×730 | `draw_shop` carte et détail | `category_items`, `shop_page_window`, `ShopCardLayout::from_cell`, `detail_art`, `fit_preview` | Liste `shop` + `21_001` | Même nom, même texture, mêmes drapeaux, ratio conservé, pose centrée dans les deux zones ; seule l'échelle diffère | Pour chaque index de la page : `items.get(index)` identique carte/détail ; textures et drapeaux identiques ; centre des boîtes = centre de la zone à 0,01 px ; boîte contenue dans `card.art` et `detail_art` ; test `card_and_detail_keep_the_same_preview_identity` | Élevée (test) |
| 5 | Liste vide | `fit_preview` | `fit_preview` | Aucune commande | Aucun aperçu, aucune identité inventée | `fit_preview(&mut [], zone) == None` | Élevée (test) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : `PreviewContent`, `preview_content`,
  `fit_preview`, `detail_art`, branche `Content::Frame` dans `preview`,
  2 tests neufs (`preview_content_distinguishes_three_species_and_a_still_element`,
  `card_and_detail_keep_the_same_preview_identity`).
- `docs/progress/ui-fau02.md` : cette note.

## Commandes réellement exécutées

- `git status -sb` → branche `agent/ui-lot-fau02-bout01-col01-hud01` propre sur
  la base `4c901a00b9b1921ffb24130f8b9075957c7a3b72`.
- `./dev agent conflicts --mine` → `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests`
  → `31 passed; 0 failed` (29 avant le lot).
- `bash tools/agent.sh env rustfmt --edition 2021 crates/reborn-app/src/ui_shop.rs`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app` →
  `271 passed; 0 failed; 1 ignored` (269 avant le lot).
- `./dev agent check` : exécuté avant la remise (voir la note de lot).

## Limites

- `preview` et `card_preview` ne sont pas exécutés en test : ils exigent un
  `Ui`/`Atlas` Macroquad (contexte GL). Les tests couvrent le choix de contenu
  et l'ajustement géométrique purs, pas le rendu pixel.
- `World::resolve` mémorise aussi les échecs (`None`) jusqu'au redémarrage
  (`main.rs`) : un aperçu en échec reste en échec pour la carte, le détail et le
  village (comportement inchangé, déjà noté SRC03 F4, propriétaire `main.rs`).
- Deux fiches qui partagent `(sprite_id, anim)` (bébé/adulte, SRC03 F3) gardent
  le même aperçu : aucune variante n'est inventée, `ElementIdentity` (FAU01)
  n'est pas branchée sur l'aperçu.
- Aucune preuve sur la pose ou la frame d'origine d'un élément non animé
  (rendu natif non établi) ; le choix `Frame(0)` suit la visionneuse du client.
- Aucun essai visuel : `./dev build` et `./dev smoke` non exécutés pour ce lot
  (aucun changement d'API ni de branchement).

## Prochain contrôle

`FAU03` (cadrage et échelle des animaux en vente) doit réutiliser
`preview_content`, `fit_preview` et `detail_art` pour ses mesures de cadrage ;
`FAU05` (animaux verrouillés et famille complète) peut tester le repli
`preview_content == None` sur des entrées invalides. Vérifier à l'écran, avec un
cache local et un profil isolé, qu'un décor sans animation affiche bien sa frame
dans la grille et dans la fiche de détail.
