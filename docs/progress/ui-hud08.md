# HUD08 — Objectifs et volet gauche

Remise du 28 décembre 2026, base `dd6ae2169329a679be036b5bf56aeaa4a1ae0f1a`,
branche `agent/ui-lot-hud-bout`, worktree `ui-lot-hud-bout`.
Écriture limitée à `crates/reborn-app/src/ui_hud.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Réserves SRC04 et décisions

- Le tiroir gauche décodé (fiches 40…50, hors écran) reste inconnu ; le
  raccourci journal du client est conservé (SRC04, SRC02 S04). Aucune entrée
  factice n'est créée : le raccourci n'affiche que le libellé `MessageHUD_Quest`
  et le titre de la quête active quand ils existent.
- **Corrections locales** :
  1. `journal_entries` sépare les lignes affichées : libellé vide/sans clé
     omis, titre absent omis, titre identique au libellé non répété (aucun
     doublon factice). Le tiroir suit le changement de quête à chaque passe.
  2. `goals_badge_label` centralise la règle du badge : 0 masque l'icône et le
     nombre (fiches 55/56, research/68 §6), un entier positif affiche sa
     valeur décimale.
- Destination du raccourci : `Screen::Quests` (établie par QST01/SRC01), clic
  et focus cohérents ; aucun nouveau branchement `main.rs`.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Aucune quête active / titre vide | `draw_hud` (`goals_open`) | `journal_entries` | `quest_title` (`active_def`) | Aucune ligne inventée | Liste vide si titre et libellé absents ou blancs ; libellé seul sinon | Élevée (test) |
| 2 | Quête active changée | `draw_hud` | `journal_entries` | Titre localisé de la quête active | Seule la quête courante est dessinée | Deuxième ligne remplacée ; aucun reste de l'ancienne | Élevée (test) |
| 3 | Titre égal au libellé | `draw_hud` | `journal_entries` | `.LANG` | Pas de doublon | Une seule ligne conservée | Élevée (test) |
| 4 | Badge 0 / 1 / 3 | `draw_hud` fiche 55/56 | `goals_badge_label` | `goals_count` (QST01) | 0 masqué, nombre décimal sinon | `None`, `"1"`, `"3"` | Élevée (test) |
| 5 | Géométrie du volet, 4 tailles | `HudLayout::journal` | `journal` | Adaptation client (GOALS `y − 115`, 265×78) | Volet dans le cadre, sans recouvrir GOALS/badge/libellé | Conforme à 938×522, 1168×730, 1280×720, 1024×768 | Élevée (test) |
| 6 | Ordre et retour | `HudLayout::controls`, `HudState::toggle_goals` | `controls` | Ordre de dessin décodé | Journal avant les actions du volet droit, retire au retour | 13 contrôles tiroirs ouverts, journal en position 7, retiré après double bascule | Élevée (test) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_hud.rs` : helpers `journal_entries`,
  `goals_badge_label` ; usage dans `draw_hud` ; test
  `hud_goals_journal_lists_no_fake_duplicates_and_tracks_quest_changes`.
- `docs/progress/ui-hud08.md` : cette note.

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

- Le tiroir gauche d'origine et ses entrées restent non décodés ; le journal
  reste un raccourci client (une seule quête active, deux lignes au plus).
- Le titre de quête est fourni par `main.rs` ; aucun compteur de lignes
  multiples n'est ajouté sans source.

## Branchement `main.rs`

Aucun : `draw_hud` et `HudState::toggle_goals` gardent leur signature. Le
titre courant reste transmis par `main.rs` (`quests.active_def()`).

## Prochain contrôle

Rejouer dans un profil isolé ouvrir/fermer GOALS, changer de quête active et
vérifier que le badge et le journal restent cohérents ; puis QST02 pour la
liste complète des objectifs dans le journal.
