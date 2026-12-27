# C25 — Modules dédiés pour les panneaux inline (Succès, Déblocages, complétion)

Branche `agent/panneaux-inline-ui`, worktree existant (aucun `tools/agent.sh
start`). Aucune session Ghidra ouverte, aucun changement de rendu visible.

## Réalisation

- **Modules créés** (nouveaux fichiers, dessin identique à `main.rs`) :
  - `crates/reborn-app/src/ui_achievements.rs` : `draw_achievements_panel`
    (`21_005`, `IceAgeNewAchievements`, panneau `Panel::Achievements`),
    helpers purs `panel_rows`/`row_line` et constantes de layout
    (`Succès`, pas de ligne 15, en-tête 60, `[R6] Echap: retour`) ;
  - `crates/reborn-app/src/ui_unlocks.rs` : `draw_unlocks_panel`
    (`21_018`, `Panel::Unlocks`) et `unlock_tier_lines` déplacé depuis
    `main.rs`, helpers `panel_rows`/`row_line`, message de repli
    `table 21_018 absente du cache` ;
  - `crates/reborn-app/src/ui_completion.rs` : `draw_completion`, `enum
    Completion` (`Collection`, `Achievement`), helper pur `reward_line` et
    clés `.LANG` inchangées (`MessageCollectionComplete_*`,
    `Achievement_Popup_Complete`, `MainHelp_Resources_Cash_Title`).
- **Câblage `main.rs`** : `mod ui_achievements;`, `mod ui_unlocks;`,
  `mod ui_completion;`, `use ui_completion::Completion;`, appels remplacés
  par `ui_achievements::draw_achievements_panel`,
  `ui_unlocks::draw_unlocks_panel` et
  `ui_completion::draw_completion`, conditions et arguments identiques.
  Visibilités minimales `pub(crate)` : `Ui` (champs `skin`, `lang`, `w`,
  `h` et méthodes `pixel_rect`, `rectangle`, `outline`, `text`, `fit`,
  `panel`), `label`, `with_alpha`, `ProgressionTables` et son champ
  `tiers`. `check_unlock_tier` retiré des imports de `main.rs` (importé
  par `ui_unlocks.rs`). Test `unlock_tiers_report_conditions_by_level`
  déplacé dans `ui_unlocks.rs`.
- **Tests ajoutés** : `achievement_rows_and_lines_match_original_layout`,
  `unlock_tiers_report_conditions_by_level` (déplacé),
  `unlock_rows_and_lines_match_original_layout`,
  `completion_reward_line_keeps_original_format`,
  `completion_variants_identify_popup_kind`.

## Commandes et vérification

Commandes exécutées dans le worktree avec `bash tools/agent.sh env`.

- `cargo test -p reborn-app --locked` : **104 réussis, 0 échec** (les 100
  tests existants, dont 1 déplacé dans `ui_unlocks.rs`, plus 4 nouveaux
  tests).
- `rustfmt --edition 2021 --check` sur les trois nouveaux modules : propre.
- `cargo build --release -p reborn-app --locked` : réussi (avertissements
  préexistants `dead_code` dans `ui_tutorial`).
- `./dev agent check` : **vert** (exit 0) — `tools/check.sh`, build, tests
  Rust verrouillés, Clippy (avertissements préexistants uniquement) et
  tests Python infra (142 OK).
- `./dev agent conflicts --mine` : chevauchement historique `main.rs` avec
  `agent/menu-pause` (préexistant, hors diff C25).

### Captures locales (hors dépôt)

- Dossier `/home/yatomi/tmp/c25/` : `achievements-1280x720.png`,
  `unlocks-1280x720.png`, `village.png`, journaux client (`client*.log`).
- Client release sur Xvnc `:125` (rendu logiciel), `~/iav-cache` en lecture
  seule, profil isolé `REBORN_SAVE=/home/yatomi/tmp/c25/profile/IceAgeMap`,
  `REBORN_MODE=2`, `REBORN_NO_AUDIO=1` ; dialogue de tutoriel fermé avec
  `Entrée` avant d'ouvrir Succès (`k`) et Déblocages (`l` via `Échap`).
- Les captures montrent les panneaux rendus après extraction (titres,
  lignes `[ ]`, niveaux, boutons). Aucune capture « avant » depuis la base
  n'a été prise et aucune comparaison pixel n'a été faite : l'identité
  repose sur le déplacement sans modification du dessin et sur les tests.

## Limites

- Pas de capture de comparaison avant/après ni de comparaison aux captures
  originales ; le panneau complétion (`draw_completion`) n'a pas été
  déclenché à l'écran (aucune collection complète sur le profil de test).
- `research/64-ui-panneaux.md` (C21) reste la référence attendue pour les
  identifiants de panneaux ; aucun identifiant n'a été inventé ici.
- `./dev agent finish` peut refuser la remise à cause du chevauchement
  historique `main.rs` avec `agent/menu-pause` (comme en C22).

## Prochaine action

Revue de l'intégrateur, puis fusion locale de la branche ; vérification par
le propriétaire des écrans Succès, Déblocages et complétion sur profil de
test avec au moins une collection complète.
