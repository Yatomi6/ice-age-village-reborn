# GEO01 — Repères de coordonnées

Audit et correction, base `76fc0bb4116340028b8e16974102859d60fd61c1`, branche
`agent/ui-lot-src08-geo01-qst01`, worktree
`/home/yatomi/code/perso/ice-age-village-reborn-agents/ui-lot-src08-geo01-qst01`
(28 décembre 2026).

**Périmètre d'écriture** — `crates/reborn-render/src/layout.rs` (réserve
`ui-geo01`) et cette note. Aucun autre chemin modifié. Lectures
complémentaires sans écriture : `crates/reborn-app/src/ui_hud.rs` (boîtes
logiques 640 et `letterbox`), `crates/reborn-app/src/scene_ui.rs`
(`village_hit`, `pointer`), `crates/reborn-app/src/main.rs` (`screen_view`,
`hud_viewport`), `research/30-interface-1to1.md`, `research/37-reborn-render.md`,
`research/65-ui-socle.md`. Aucune session Ghidra, aucune capture, aucune
comparaison d'image.

---

## 1. Décisions et méthode

- **D1 — Deux canevas distincts.** `Viewport::new(reference, target)` (échelle
  par axe, `offset` nul) sert les canevas de scène et l'identité écran
  (`main.rs::screen_view`) ; `Viewport::hud(target)` (938×522 centré, échelle
  uniforme, `offset` central) sert le HUD logique et les hitboxes physiques.
- **D2 — L'inverse doit accepter son propre bord.** Les hitboxes du client
  sont à bornes incluses (`village_hit` compare `point >= x` et
  `point <= x + w`). `unproject` doit donc rendre un point pour tout pixel que
  `project` peut produire sur le bord du canevas. L'aller-retour est mesuré en
  pixels physiques, seuil < 1 px.
- **D3 — Les bandes de letterbox restent rejetées.** Un clic dans une bande
  n'appartient à aucun contrôle (note 65, `HudLayout::scene_rect` borne au
  canevas) : la tolérance introduite ne doit pas ouvrir les bandes.
- **D4 — Langue longue** : `layout.rs` ne compose aucun texte ; le seuil de
  largeur des libellés est traité par `ui_reborn::label_scale` /
  `hud_label_scale`, hors de ce module. Aucun test de langue n'est donc ajouté
  ici (limite §5).

---

## 2. Constat et correction

| # | Constat | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré (avant) | Confiance |
|---|---|---|---|---|---|---|---|---|
| G1 | `unproject` rejette le bord bas du canevas | clic sur le bord d'un contrôle HUD projeté | `scene_ui::pointer` l. 73, `scene_ui::village_hit` l. 156 | `Viewport::hud(w).unproject(p)` | `Viewport::hud` (938×522 centré) | point du bord accepté (bornes incluses) | à 1024×768, `project([0,522])` → `y = 668.0703`, puis `unproject` → `522.00006 > 522` → **`None`** pour toute la rangée basse (x quelconque) | élevée (recalcul f32) |
| G2 | Arrondi du bord | idem | idem | idem | idem | erreur aller-retour < 1 px physique | erreur de référence jusqu'à `6.1e-5` unité de référence, mais **rejet** au lieu d'une erreur | élevée |

**Correction (G1, G2)** — `Viewport::unproject` applique une tolérance d'un
demi-point physique par axe (`0.5 / scale[i]`) avant de borner le résultat au
canevas de référence. Les bandes de letterbox restent hors de cette tolérance
(au moins un point physique), donc toujours rejetées. Provenance : bornes
incluses du client (`scene_ui::village_hit`, `663…` cité par `research/63` et
`research/65`) et arithmétique f32 de `Viewport::hud` ; confiance élevée.

Aucune autre divergence établie n'a été trouvée : `project` reste linéaire par
axe, `unproject(project(centre))` est exact à `1e-7` près pour les quatre
résolutions, et `Viewport::new` (scène, identité écran) est l'exact inverse
l'une de l'autre sans letterbox.

---

## 3. Vérifications par résolution

`Viewport::hud` sur les quatre résolutions utiles de la fiche :

| Fenêtre | Échelle | Décalage | Bandes | Coins / centre / bord | Effet de la correction |
|---|---|---|---|---|---|
| 938×522 | 1.0 | (0, 0) | aucune | aller-retour exact (0 px) | déjà correct |
| 1168×730 | 1.2452025 | (0, 40.002136) | verticales | erreur ≤ 1.2e-6 unité de référence | déjà correct |
| 1280×720 | 1.3646055 | (0, 3.8379517) | verticales | erreur ≤ 6e-8 unité de référence | déjà correct |
| 1024×768 | 1.0916844 | (0, 99.070343) | verticales | bord bas `[0,522]`, `[937,521]` | **corrigé** : bord bas inversible |
| 1400×600 | 1.1494253 | (160.96, 0) | latérales | bandes rejetées, coin inversible | couvert par un test dédié |

---

## 4. Tests ajoutés (`crates/reborn-render/src/layout.rs`)

| Test | Contenu |
|---|---|
| `hud_coins_center_and_resize_round_trip_under_one_physical_pixel` | quatre résolutions ; coins `(0,0)`, `(938,0)`, `(0,522)`, `(938,522)`, centre `(469,261)`, bord `(937,521)` ; erreur aller-retour en pixels physiques < 1 px dans les deux sens ; centre du bouton GOALS après redimensionnement |
| `wide_window_side_bands_and_outer_box_are_rejected` | 1400×600 (bandes latérales) : bord gauche/droit hors canevas et point au-dessus → `None` ; coin haut-gauche inversible ; point intérieur recalculé |

Preuve de régression : avec l'ancien `unproject` (sans tolérance), le premier
test échoue sur `[0.0, 522.0] rejeté à [1024, 768]` ; avec la correction, les
25 tests de `reborn-render` passent.

---

## 5. Commandes réellement exécutées

| Commande | Résultat |
|---|---|
| `git status --short` | arbre propre avant modification |
| `./dev agent conflicts --mine` | `0 shared path(s)` |
| `bash tools/agent.sh env cargo test --locked -p reborn-render` | `25 passed; 0 failed` (lib), 0 doc-test |
| `bash tools/agent.sh env cargo test --locked -p reborn-render layout` | 5 tests `layout::tests::*` passés |
| `bash tools/agent.sh env cargo test --locked -p reborn-render layout` avec l'ancien `unproject` (contrôle de régression, fichier restauré ensuite) | `1 failed` : `[0.0, 522.0] rejeté à [1024, 768]` |
| `bash tools/agent.sh env rustfmt --edition 2021 crates/reborn-render/src/layout.rs` | fichier formaté (aucun autre fichier touché) |
| `bash tools/agent.sh env cargo fmt -p reborn-render -- --check` | **diff préexistant** dans `crates/reborn-render/src/lib.rs` (ordre `mod`/`pub mod scenes`), non modifié : hors périmètre |

`cargo test --locked -p reborn-app` a été relancé après la correction (la crate
app consomme `Viewport`) : voir §7.

---

## 6. Limites

- Aucun essai graphique du client avec cache local : les vérifications sont
  arithmétiques (recalcul f32) et testées en CI. Le chemin `main.rs` → `hud_hit`
  n'a pas été rejoué à l'écran ; la preuve de l'effet utilisateur repose sur le
  fait que `scene_ui::pointer` et `village_hit` appellent bien `unproject`.
- Le doublon de calcul `ui_hud::letterbox` / `HudLayout::scene_rect` (même
  formule que `Viewport::hud`, avec bornage) reste dans `ui_hud.rs`, hors
  périmètre : aucune unification n'est proposée ici.
- La langue longue n'a pas d'entrée géométrique dans `layout.rs` : elle n'est
  couverte que par `ui_reborn::label_scale` (hors périmètre).
- Les coordonnées mesurées du HUD (`Hud::rect`, note 30 §5, ±2 px) ne sont pas
  revalidées ; la fiche ne demande pas de comparaison d'image.

---

## 7. Vérification finale

| Commande | Résultat |
|---|---|
| `bash tools/agent.sh env cargo test --locked -p reborn-app` (après correction) | `265 passed; 0 failed; 1 ignored` |
| `./dev agent check` | exécuté avant remise (résultat dans le message de remise) |

Aucun branchement `main.rs` n'est nécessaire : la correction est interne à
`Viewport::unproject`, déjà appelé par `scene_ui::pointer` et
`scene_ui::village_hit`. Test attendu côté intégrateur : aucun (couvert par
`layout::tests`).

---

## 8. Prochain contrôle

1. Rejouer au clavier/souris un clic sur le bord bas du bouton GOALS à
   1024×768 dans un profil isolé pour confirmer la hitbox (non fait ici).
2. Unifier `ui_hud::letterbox`/`scene_rect` avec `Viewport::hud`/`unproject`
   dans une fiche `ui_hud.rs` dédiée, pour supprimer le second calcul.
3. Formater `crates/reborn-render/src/lib.rs` dans un lot dédié (diff rustfmt
   préexistant, hors périmètre).
