# C22 — Socle UI 1:1 et références locales

Branche `agent/socle-ui`, base `ad7cdd1669e03e79e18347db1d10de01a2c0723a`
(worktree existant, aucun `tools/agent.sh start`). Aucune session Ghidra
ouverte, aucun changement du rendu visible.

## Réalisation

- **Inventaire et conventions** : `research/65-ui-socle.md` liste les écrans,
  modules, câblages, tests et limites, avec les identifiants de panneaux connus
  de C19 (`P=0` HUD, `0x0d` boutique, `0x13` élevage, `0x1e` collection,
  `0x0c`/`0x12` menu, etc.) et le niveau de confiance. La règle « un panneau =
  un module » et les conventions de provenance, `.LANG`, tests et câblage
  `main.rs` sont dans le même fichier.
- **Module HUD** : `crates/reborn-app/src/ui_hud.rs` (nouveau) reçoit
  `HudLayout`, `draw_hud`, `draw_hud_text`, `hud_text_passes`, `hud_name`,
  `xp_bar`, `drawer_style`, `action_clip`, `action_icon`, `screen_rect`,
  `draw_localized`, `GOALS_KEY`/`STUFF_KEY` et 7 tests HUD, sans changement de
  code de dessin. `ui_reborn.rs` garde le kit commun (`Bounds` avec `pen`
  `pub(super)`, `color` `pub(super)`, panneaux, boutons, styles, `localized`)
  et ses 3 tests. Ajustements limités : `mod ui_hud;` et appels
  `ui_hud::{HudLayout, draw_hud}` dans `main.rs`, import `ui_hud::HudLayout`
  dans `scene_ui.rs`.
- **Captures locales** (hors dépôt) : `/home/yatomi/tmp/c22/`.

## Commandes et vérification

Commandes exécutées dans le worktree avec `bash tools/agent.sh env`.

- `git status -sb` : branche `agent/socle-ui` propre avant travaux.
  `./dev agent conflicts --mine` signale `main.rs` avec `agent/menu-pause`
  depuis l'ancêtre `d29b0b0` (préexistant, comme déjà noté par C20 ; le
  signalement persiste même sans modifier `main.rs`).
- `cargo test -p reborn-app --locked` : **100 réussis, 0 échec** (dont les 7
  tests HUD déplacés dans `ui_hud.rs`).
- `cargo build --release -p reborn-app --locked` : réussis (avertissements
  préexistants `dead_code` dans `ui_tutorial`/`menu`).
- `rustfmt --edition 2021 --check` sur `ui_hud.rs`, `ui_reborn.rs`,
  `scene_ui.rs` : propres ; `main.rs` garde un écart de formatage préexistant
  hors périmètre C22.
- `./dev agent check` : résultat voir section « Contrôle final ».
- Client release sur Xvnc `:121` (rendu logiciel), `~/iav-cache` en lecture
  seule, profil isolé `REBORN_SAVE=/home/yatomi/tmp/c22/profile/IceAgeMap`,
  `REBORN_NO_AUDIO=1`, journal `/home/yatomi/tmp/c22/client-hud.log` et
  `client-title.log`. Le dialogue de tutoriel C15 s'affiche par-dessus le
  village (comportement existant), sans rapport avec C22.

### Captures locales (hors Git)

- `hud-1280x720.png`, `hud-938x522.png` : HUD village (`REBORN_MODE=2`).
- `shop-1280x720.png`, `nursery-1280x720.png`, `collections-1280x720.png`,
  `achievements-1280x720.png`, `options-1280x720.png` : panneaux ouverts par
  la colonne d'actions du HUD, puis `Échap`.
- `title-1280x720.png` : écran titre (sans `REBORN_MODE`).

Ces captures documentent l'état après extraction ; l'identité des dessins et
hitboxes repose sur le déplacement sans modification du code et sur les tests
de layout/hitboxes. Aucune comparaison pixel avant/après n'a été faite avec un
build de la base (le rendu n'a pas été changé volontairement).

## Limites

- `research/64-ui-panneaux.md` (C21) n'était pas encore disponible : les
  identifiants de panneaux non cités par C19/30/63 restent « non établis ».
- Captures prises sur le profil de test niveau 1 avec le dialogue de tutoriel
  affiché au démarrage ; pas de mesure de survol/appui ni de comparaison avec
  les captures originales.
- Aucun essai visuel 1:1 avec le propriétaire dans cette tâche.

## Contrôle final

- `bash tools/agent.sh env ./dev agent check` : **vert** (exit 0) —
  `tools/check.sh`, tests workspace (100 tests app, 142 tests Python infra),
  Clippy. L'avertissement `unused import: TARGET` dans `ui_hud.rs` a été
  corrigé, puis le contrôle relancé.
- Les autres avertissements sont préexistants (manifeste, `ui_tutorial`,
  exemples `reborn-formats`).
- `./dev agent conflicts --mine` : chevauchement historique `main.rs` avec
  `agent/menu-pause` (préexistant, hors diff C22). `./dev agent finish`
  refuse la remise pour ce motif ; branche propre, prête à revue manuelle
  par le coordinateur (fusion locale avec `agent/menu-pause` à coordonner).

## Prochaine action

Lire `research/64-ui-panneaux.md` (C21), puis décoder et implémenter les
panneaux un par un en suivant `research/65-ui-socle.md` ; le câblage `main.rs`
et l'intégration restent chez l'intégrateur.
