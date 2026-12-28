# GEO02 — Ancrages et dimensions utiles

Audit et correction, base `d92041646b259b4899af4d2ed879adee6eb711cc`, branche
`agent/ui-lot-geo02-soc01`, worktree `ui-lot-geo02-soc01` (28 décembre 2026).

**Périmètre d'écriture** — `crates/reborn-app/src/ui_reborn.rs` et cette note.
Aucun autre chemin modifié. Lectures sans écriture : `crates/reborn-app/src/ui_hud.rs`,
`ui_minigames.rs`, `ui_nursery.rs`, `ui_quests.rs`, `ui_shop.rs`,
`crates/reborn-render/src/layout.rs`, `research/37-reborn-render.md`,
`research/65-ui-socle.md`. Aucune session Ghidra, aucune capture, aucune
comparaison d'image.

---

## 1. Décisions et méthode

- **D1 — Une boîte enfant reste dans son parent.** Les helpers communs `corner`
  et `grid` de `ui_reborn.rs` dimensionnent des enfants de panneaux. Ils ne
  doivent jamais produire de coordonnée négative ni dépasser le parent, même
  pour un parent étroit, une fenêtre redimensionnée ou un intervalle trop
  grand.
- **D2 — Aucun changement pour les tailles nominales.** Les panneaux courants
  (largeur et hauteur ≥ 44) gardent exactement le coin haut-droit à `TARGET`
  et les grilles nominales leurs cellules inchangées.
- **D3 — Langue longue.** `ui_reborn` ne porte pas de texte : le repli et la
  troncature se mesurent avec `wrap_label` et `fit_label` sur une largeur
  synthétique (aucun cache, aucun `.LANG`).

Constats (entrée, appelant, fonction, origine, attendu, mesuré avant, confiance) :

| # | Constat | Entrée | Appelant | Fonction | Origine | Attendu | Avant | Confiance |
|---|---|---|---|---|---|---|---|---|
| G1 | Un coin de fermeture déborde d'un parent étroit ou bas | parent de largeur ou hauteur < 44 | `ui_minigames.rs:479,517`, `ui_nursery.rs:565`, `ui_quests.rs:543,581,622,686`, `ui_shop.rs:143,148` | `corner(panel)` | constante `TARGET = 44` (`ui_reborn.rs`) | coin contenu dans le parent | `x = panel.x + panel.w - 44 < panel.x` et `h = 44 > panel.h` | élevée (arithmétique) |
| G2 | Une grille à intervalle plus grand que le parent déborde | parent étroit, `gap` arbitraire | `ui_minigames.rs:55`, `ui_shop.rs:49` | `grid(bounds, columns, rows, gap)` | dimensions et intervalle passés par l'appelant | cellules non négatives et contenues | largeur/hauteur de cellule négative, positions au-delà du parent | élevée (arithmétique) |

**Corrections** — `corner` borne sa largeur et sa hauteur au parent
(`min(TARGET, parent)`), ancre le bord droit sur `panel.x + panel.w`.
`grid` borne l'intervalle par axe à la place disponible et plancher les
cellules à zéro. Provenance : arithmétique `f32` du kit et usages listés
ci-dessus, confiance élevée. Aucun autre défaut établi trouvé : `Bounds::percent`,
`pen`, `rect`, `render_rect`, `contains`, `overlaps`, `center`, `surface_metrics`
et `Clip::intersect` restent conformes aux assertions existantes.

---

## 2. Vérifications par résolution

| Fenêtre | `ScreenMap::new` | Coin / parent larges | Parent étroit / bas | Libellé long replié |
|---|---|---|---|---|
| 938×522 | identité | coin inchangé `44×44` | réduit au parent | lignes ≤ largeur du parent |
| 1168×730 | uniforme centrée | idem | idem | idem |
| 1280×720 | uniforme centrée | idem | idem | idem |
| 1024×768 | uniforme centrée | idem | idem | idem |

Aucun branchement `main.rs` n'est nécessaire : les helpers sont déjà appelés
par les modules panneaux et le kit.

---

## 3. Tests ajoutés (`crates/reborn-app/src/ui_reborn.rs`)

| Test | Contenu |
|---|---|
| `corner_stays_inside_narrow_and_short_parents` | quatre résolutions utiles, parent 260×120 : coin `44×44` au bord droit ; parents 20×20, 8×60, 60×8, 0×0 : coin réduit, jamais hors parent |
| `grid_cells_stay_inside_narrow_parent_with_large_gap` | parent en pourcentage du canevas 938×522, intervalles nominaux et 5000 px : cellules non négatives et bornées au parent |
| `long_language_labels_fit_child_width_at_useful_sizes` | libellé allemand long synthétique : `wrap_label` et `fit_label` tiennent dans la largeur du parent ; coins du parent cliquables après projection aux quatre résolutions |

---

## 4. Commandes réellement exécutées

| Commande | Résultat |
|---|---|
| `git status -sb` / `./dev agent conflicts --mine` | branche propre, `0 shared path(s)` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app ui_reborn::tests` | `23 passed; 0 failed` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | voir §5 |
| `bash tools/agent.sh env rustfmt --edition 2021 --check crates/reborn-app/src/ui_reborn.rs` | formaté |
| `./dev agent check` | voir §5 |

---

## 5. Vérification finale

| Commande | Résultat |
|---|---|
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | `268 passed; 0 failed; 1 ignored` |
| `./dev agent check` | exécuté avant remise |

---

## 6. Limites

- Les mesures sont arithmétiques et testées sans cache ; aucun essai graphique
  du client n'a été fait (aucune modification visible attendue sur les tailles
  nominales).
- Les helpers `relative` locaux d'autres modules (`ui_minigames`, `ui_nursery`,
  `ui_quests`) ne sont pas modifiés : hors périmètre de cette fiche.
- Les coordonnées mesurées du HUD ne sont pas revalidées ; aucune comparaison
  d'image.

---

## 7. Prochain contrôle

1. Rejouer une fiche de détail réduite (boutique, nurserie, quête) dans un
   profil isolé pour confirmer visuellement le coin de fermeture contenu.
2. Unifier les helpers `relative` dupliqués des modules panneaux dans
   `ui_reborn` dans une fiche dédiée (GEO03/ART04).
