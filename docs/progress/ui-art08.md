# ART08 — Images absentes et diagnostic (remise)

Remise du 28 décembre 2026, base `d10edf89c928475172659ac1a133a4eec64cefe1`,
branche `agent/ui-lot-art04-art06-art08-vil07`, worktree isolé. Écriture limitée
à `crates/reborn-app/src/textures.rs` et à cette note. Travail sans Ghidra, sans
comparaison ni estimation sur capture, et tests synthétiques sans cache ni GPU.

## Décision et méthode

Audit de `Skin::hud_frame`, de `frame_parts` et de `Skin::panel` par rapport aux
constats S15/S11/S12 de `docs/progress/ui-src02.md` et à `research/68 §10`
(sprite 4 = `24_004`, confiance élevée sur les bornes de frames). Les appelants
`ui_hud.rs` sont en lecture seule ; seuls les chemins de `textures.rs` sont
modifiés.

**Défauts établis et corrigés**

1. `hud_frame` retournait `true` dès qu’au moins une partie existait, même avec
   une échelle nulle, négative, `NaN` ou infinie (aucun pixel dessiné) ; et il
   ne distinguait pas atlas manquant, frame absente, frame vide, modules tous
   ignorés et rendu partiel. Désormais `frame_plan` produit un `FrameOutcome`
   explicite : `MissingAtlas`, `MissingFrame`, `EmptyFrame`, `IgnoredModules`,
   `Partial`, `Rendered`, `NoVisibleDraw`. Le retour vaut `true` uniquement
   pour `Rendered` ou `Partial` (au moins un module valide dessiné à une
   échelle strictement positive et finie).
2. Aucun diagnostic n’était émis en cache partiel. Un journal borné
   (`IssueJournal`, 8 lignes maximum, une par couple `(cause, frame)`) est
   journalisé au niveau `warn` via `diagnostics::log`. Le message ne contient
   que la cause, l’index de frame et le rapport `ignorés/total` : ni nom de
   fichier, ni pixels, ni libellé du jeu.
3. `Skin::panel` retournait `true` avec une destination vide, négative ou non
   finie. Il exige maintenant `valid_dest(dst)` (largeur et hauteur finies et
   strictement positives).

## Constats

| Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|
| Atlas `24_004` absent (`Skin::new(&[])`, cache partiel) | `ui_hud::draw_hud` (16 appels), `Skin::hud_frame` | `hud_frame` | Cache local absent | Aucun dessin, retour faux, diagnostic borné | Retour `false` sans toucher au GPU ; une ligne `atlas absent` par frame (journal borné à 8) | Élevée (test `hud_frame_reports_missing_atlas_without_drawing`) |
| Index de frame hors en-tête (ex. 9 sur 1 frame) | idem | `frame_plan` | En-tête BSPRITE synthétique (`research/05`, `research/68 §10`) | Distingué d’une frame vide, retour faux | `MissingFrame`, aucune partie, aucun dessin | Élevée (test) |
| Frame présente avec `fmodule_count = 0` | idem | `frame_plan` | En-tête synthétique | Frame vide, retour faux | `EmptyFrame` | Élevée (test) |
| Frame dont tous les modules sont `Marker`, image hors atlas ou de taille nulle ; référence `fmodules` hors bornes | idem | `frame_plan` | Modules BSPRITE (`research/05`, `research/32`) | Modules ignorés comptés, aucun dessin, pas de panique | `IgnoredModules`, `ignored = total = 3` (ou 2 pour la référence tronquée), retour faux | Élevée (test) |
| Frame avec un module image valide + modules ignorés | idem | `frame_plan`, `hud_frame` | En-tête synthétique | Rendu partiel signalé, succès car un dessin valide existe | `Partial`, `ignored = 2/total = 3`, `parts.len() = 1`, `drawn = true` | Élevée (test `hud_frame_classifies_…`) |
| Frame image + `FillRect` valides | idem | `frame_plan` | En-tête synthétique | Rendu complet, aucun module ignoré | `Rendered`, 2 parties, `ignored = 0` | Élevée (test) |
| Échelle `0`, `-1`, `NaN`, `+inf` | `ui_hud.rs` (échelle `H/640`) | `frame_plan` | Échelle client | Aucun dessin valide, retour faux | `NoVisibleDraw`, `drawn = false` | Élevée (test) |
| Destination vide/négative/NaN | `ui_completion.rs:493`, `Skin::plate` | `Skin::panel`, `valid_dest` | Rectangle client | Retour faux | `panel` faux avant toute lecture d’atlas | Élevée (test) |
| Journal : mêmes cause et frame répétées, causes multiples, limite | `report_frame_issue` | `IssueJournal::record` | Compteur de diagnostic | Une ligne par couple, plafond respecté, aucun contenu propriétaire | 2e occurrence ignorée, ligne `rendu partiel frame 12 (1/4 ignore(s))`, plafond 3 respecté, limite 0 muette | Élevée (test `issue_journal_is_bounded_and_carries_no_content`) |

Point ouvert : le niveau `warn` et la limite de 8 lignes sont des choix client
(confiance basse) ; le journal ne remplace pas un écran de diagnostic en cache
partiel (écran `Screen` hors périmètre). Aucun branchement `main.rs` n’est
nécessaire : les appelants `ui_hud.rs` reçoivent déjà le retour booléen de
`hud_frame` (ignoré aujourd’hui ; branchement éventuel hors périmètre :
consommer ce retour pour afficher un repli ou un diagnostic).

## Fichiers modifiés

- `crates/reborn-app/src/textures.rs` : `FrameOutcome`, `FramePlan`,
  `frame_plan` (remplace `frame_parts`), `FRAME_ISSUE_LIMIT`, `IssueJournal`,
  `report_frame_issue`, `valid_dest`, `hud_frame` et `panel` ; test existant
  `hud_frame_parts_use_packed_module_index_and_bounds` adapté ; nouveaux tests
  `hud_frame_classifies_missing_empty_ignored_partial_and_rendered`,
  `issue_journal_is_bounded_and_carries_no_content`,
  `hud_frame_reports_missing_atlas_without_drawing`.
- `docs/progress/ui-art08.md` : cette note.

## Commandes réellement exécutées

- `git status --short`, `git rev-parse HEAD` → base
  `d10edf89c928475172659ac1a133a4eec64cefe1`.
- `./dev agent conflicts --mine` → `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app textures::tests`
  → 19 passed, 0 failed.

## Limites

- Pas de Ghidra ni de capture : les causes de frame (vide, ignorée, partielle)
  sont établies sur en-tête synthétique ; aucune frame réelle du cache n’est
  lue.
- Le rendu GPU d’une frame partielle n’est pas visualisé ; les tests portent
  sur la classification et les rectangles de parties.
- Les appelants `ui_hud.rs` restent en lecture seule ; aucun repli visuel de
  cache partiel n’est ajouté dans le HUD.

## Prochain contrôle

Intégrateur : relancer `cargo test --locked -p reborn-app`, `./dev build` et
`./dev smoke` ; HUD01–HUD10 et EXT01 réutilisent `hud_frame` et peuvent
consommer le retour booléen et le journal borné.

## Vérification finale du lot (après les quatre fiches)

- `bash tools/agent.sh env cargo test --locked -p reborn-app` →
  **304 passed, 0 failed, 1 ignored**.
- `bash tools/agent.sh env cargo clippy --locked -p reborn-app --all-targets`
  → aucune erreur ; seul l’avertissement préexistant `plate` (`textures.rs:413`)
  subsiste.
- `./dev build` → OK (avertissements préexistants).
- `./dev smoke` → 120 images, mode 0, sortie nulle.
- `./dev agent check` → OK (build, tests workspace, Clippy, 143 tests Python).
- `python3 tools/infra/links.py` et `./dev guard` → OK.
