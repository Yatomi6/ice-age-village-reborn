# Prompt FreePi — R20 « Matrice de contrôle visuel captures ↔ écrans UI Reborn »

Tu es l'agent **FreePi** de la tâche R20 (worktree `agent/controle-captures-ui`,
branche `agent/controle-captures-ui`), sous la coordination de l'orchestrateur.
N'intègre pas dans `main`. Tâche **docs/tools uniquement** : pas de Rust, pas
de lancement du jeu, pas de Ghidra.

## À lire d'abord

`AGENTS.md`, `docs/orchestration.md`, `docs/prompts/worker.md`,
`docs/progress/tasks/r20-controle-captures-ui.md`, `docs/progress/board.md`,
`docs/design/ui-reborn.md` (R12), `docs/design/inventaire-captures.md` (R12),
`docs/design/ui-reborn-ecrans.md` (R14),
`docs/design/ui-reborn-libelles.md` (R18),
`docs/design/ui-reborn-audit-langues.md` (R17), `docs/joueur.md` (touches),
et les outils/tests existants `tools/ui_reborn_labels.py`,
`tools/test_infra_ui_labels.py` pour le style et les conventions.

Captures en lecture seule, hors dépôt, ne rien y copier :
`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/` (28 PNG).

Vérifie `git status -sb` et `./dev agent conflicts --mine`.

## Objectif

Produire la matrice de contrôle visuel qui servira à Codex (C17) et à la
validation V13 :

1. `tools/ui_capture_matrix.py` (Python 3 standard uniquement, pas de
   dépendance externe) :
   - accepte en argument le dossier des captures (défaut :
     `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`) ;
   - vérifie la présence et le compte des 28 PNG attendus (liste stable
     dérivée de `inventaire-captures.md`) et signale les fichiers manquants ou
     supplémentaires ;
   - produit la matrice : numéro de capture ↔ écran/famille ↔ module Reborn
     actuel (`crates/reborn-app/src/ui_reborn.rs`, `ui_shop.rs`,
     `ui_nursery.rs`, `ui_quests.rs`, `ui_minigames.rs`, `scene_ui.rs`,
     `main.rs`) ↔ raccourci(s) clavier/souris de `docs/joueur.md` ↔
     états/variantes ↔ familles de clés `.LANG` ↔ statut de couverture
     (couvert / partiel / non couvert / à confirmer) ;
   - distingue les 28 captures des écrans non couverts (options, succès,
     carte si absente, tutoriel, survol/appui) et marque « à confirmer » ce
     qui n'est pas visible ;
   - ne copie aucune image ; sortie texte/Markdown reproductible.
2. `tools/test_infra_capture_matrix.py` : tests synthétiques avec des fichiers
   factices dans un dossier temporaire privé (jamais le dossier réel) :
   compte conforme, capture manquante, capture en trop, noms inattendus,
   stabilité de sortie, absence de dépendance au cache.
3. `docs/design/ui-reborn-controle-captures.md` : tableau lisible de la
   matrice, légende, checklist de contrôle pour C17 (écran par écran, éléments
   clés à vérifier, états, captures de référence) et pour V13 (preuves
   locales attendues, 1280×720 et 938×522), limites et points à confirmer.
4. `docs/progress/controle-captures-ui.md` : résultat, commandes, tests
   exécutés, limites, prochaine vérification.

N'invente aucun élément non visible sur les captures ou non documenté. Si un
module ou un raccourci n'existe pas encore, note-le « non couvert » ou
« à confirmer » avec la source.

## Concurrence à respecter

- Ne touche à aucun fichier de `crates/**` : Codex C17, Copilot C15 et
  FreeBuff Q4 travaillent sur le code Rust en parallèle.
- Ne modifie ni `docs/progress/board.md`, ni les docs des autres tâches.

## Périmètre fichiers

Autorisés : `tools/ui_capture_matrix.py`,
`tools/test_infra_capture_matrix.py`,
`docs/design/ui-reborn-controle-captures.md`,
`docs/progress/controle-captures-ui.md`.

Interdits : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `crates/**`, `docs/progress/board.md`, autres
docs/tools, assets, captures, sauvegardes, secrets.

## Tests et remise

- `python3 -m unittest discover -s tools -p 'test_infra_capture_matrix.py'`
- `bash tools/agent.sh env ./dev agent check`
- Commits courts (outil, tests, rapport, note). Termine par
  `./dev agent finish` et rends le SHA complet, les chemins touchés, les tests
  exécutés et les limites.
