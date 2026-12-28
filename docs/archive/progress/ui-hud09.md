# HUD09 — Volet droit et raccourcis

Remise du 28 décembre 2026, base `dd6ae2169329a679be036b5bf56aeaa4a1ae0f1a`,
branche `agent/ui-lot-hud-bout`, worktree `ui-lot-hud-bout`.
Écriture limitée à `crates/reborn-app/src/ui_hud.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Décision et correction

- **Défaut établi et corrigé — libellé 4 (4e action) coupé par la découpe
  par action.** La boucle des cinq actions poussait un clip supplémentaire sur
  la boîte de l'icône (`layout.actions[index]`, 99×88). Or le libellé 100
  (fiche `858,432` 82×19) descend jusqu'à `y = 451`, soit 4 unités sous
  l'icône 99 (`y = 359..447`). Sa dernière ligne était donc tronquée par un
  clip client absent de l'original : la fiche 57 (`849,99` 102×458) est la
  seule découpe décodée de la colonne (`research/68 §8`, élevée). Le clip par
  cellule est retiré ; le libellé reste découpé par la colonne.
- Les facteurs d'échelle `×0,88` et d'origine `/0,88` (SRC02 S03) restent
  inchangés : leur source n'est pas décodée et le test de géométrie vérifie
  seulement que les boîtes restent dans la colonne.
- Ordre des actions (Shop, Breeding, Collection, Succès, Menu), priorités de
  contrôle et touches restent inchangés et couverts par un test dédié.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Libellé 4 (Social/Succès) sous l'icône 4 | `draw_hud` §10 | `draw_localized`, `ClipStack` | Fiche 100 (432..451) vs fiche 99 (359..447) | Libellé entier dans la colonne (fiche 57 : 99..557) | Avant : 4 unités coupées par le clip 99×88 ; après : découpe unique fiche 57, libellé dans la colonne | Élevée (calcul + test) |
| 2 | Libellés longs synthétiques aux 4 tailles | `draw_hud_text` | `hud_text_layout` | Largeur 82 des fiches 90/86/84/100/98 | Échelle ≥ 0,55 puis `...`, largeur bornée | Conforme à 938×522, 1168×730, 1280×720, 1024×768 | Élevée (test) |
| 3 | Dernière entrée (Menu) et fermeture | `scene_ui::village_hit`, `HudLayout::controls` | `village_controls` | Fiches 91/98, clip 57 | Pointeur et clavier désignent Menu ; fermer retire les 5 cibles | `Action::Open(Screen::Help)` au centre de la 5e cible ; tiroir fermé → aucune action du volet ; 5 cibles distinctes | Élevée (test) |
| 4 | Boucle des 5 actions | `village_controls` | priorités `[2,1,0,4,3]` | `5e05ac` (élevée) | Dernière entrée prioritaire | Conservé et testé (Menu = dernière cible) | Élevée (code) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_hud.rs` : suppression du clip par cellule dans
  la boucle des actions ; test
  `hud_stuff_column_draws_whole_labels_and_keeps_last_targets`.
- `docs/progress/ui-hud09.md` : cette note.

## Commandes réellement exécutées

- `git status --short`, `git rev-parse HEAD`, `./dev agent conflicts --mine`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_hud::tests`
  → `25 passed; 0 failed`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app`
  → `312 passed; 0 failed; 1 ignored`.
- `bash tools/agent.sh env rustfmt --edition 2021 crates/reborn-app/src/ui_hud.rs`.
- Vérifications de remise (`./dev build`, `./dev smoke`, `./dev agent check`,
  `./dev guard`) consignées dans la note du lot.

## Limites

- Le fond du tiroir droit, le facteur 0,88 et l'identité des frames d'actions
  restent des choix client / sources ouvertes (SRC02 S03, ART01/ART04).
- Aucun rendu pixel n'est exécuté ; les assertions portent sur la géométrie,
  les clips et les cibles.

## Branchement `main.rs`

Aucun : signatures inchangées. Les cinq destinations restent portées par
`scene_ui::HUD_ACTIONS`.

## Prochain contrôle

Rejouer dans un profil isolé l'ouverture de STUFF puis le clic sur la dernière
entrée et constater que le libellé 4 n'est plus tronqué ; HUD10 reprendra les
états du HUD et des fenêtres.
